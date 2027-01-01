//! Shared, typed media-player reads and safe user-scoped progress writes.
//! Native service actions remain available for provider-specific operations.
use crate::{
    app::YarrService,
    config::{ServiceConfig, ServiceKind},
    yarr::helpers::build_operation_url,
};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};

#[path = "player_normalize.rs"]
mod normalize;
use normalize::{
    abs_progress, item, library, plex_metadata, plex_search, progress_from_item, rows,
};

/// Only advertise operations supported by the configured provider.
pub(crate) fn supports_player(kind: ServiceKind) -> bool {
    matches!(
        kind,
        ServiceKind::Plex | ServiceKind::Jellyfin | ServiceKind::Audiobookshelf | ServiceKind::Silo
    )
}
pub(crate) fn supports_player_action(kind: ServiceKind, action: &str) -> bool {
    supports_player(kind)
        && match action {
            "player_set_progress" => {
                matches!(kind, ServiceKind::Jellyfin | ServiceKind::Audiobookshelf)
            }
            "player_capabilities"
            | "player_libraries"
            | "player_search"
            | "player_item"
            | "player_progress" => true,
            _ => false,
        }
}

impl YarrService {
    fn player_config(&self, service: &str) -> Result<&ServiceConfig> {
        let cfg = self.service(service)?;
        if !supports_player(cfg.kind) {
            bail!("service does not support player operations");
        }
        Ok(cfg)
    }
    pub async fn player_capabilities(&self, service: &str) -> Result<Value> {
        let kind = self.player_config(service)?.kind;
        Ok(
            json!({"kind":kind.as_str(),"libraries":true,"search":true,"item":true,"progress":true,"set_progress":supports_player_action(kind,"player_set_progress"),"episode_id":kind==ServiceKind::Audiobookshelf,"requires_user_token":kind==ServiceKind::Jellyfin,"progress_unit":"seconds"}),
        )
    }
    async fn player_get(
        &self,
        cfg: &ServiceConfig,
        path: &str,
        ids: &[(&str, String)],
        query: &[(&str, String)],
    ) -> Result<Value> {
        let url = build_operation_url(cfg, path, ids, query)?;
        self.client_ref()
            .send_get(cfg, url, Some("application/json"))
            .await
    }
    async fn jellyfin_user(&self, cfg: &ServiceConfig) -> Result<String> {
        let current = self.player_get(cfg, "/Users/Me", &[], &[]).await?;
        let id = current
            .get("Id")
            .or_else(|| current.get("id"))
            .and_then(Value::as_str)
            .ok_or_else(|| {
                anyhow!(
                    "Jellyfin requires an authenticated user token; no current user ID returned"
                )
            })?;
        validate_id(id)?;
        Ok(id.to_owned())
    }
    async fn player_user_query(&self, cfg: &ServiceConfig) -> Result<Vec<(&'static str, String)>> {
        if cfg.kind == ServiceKind::Jellyfin {
            Ok(vec![("userId", self.jellyfin_user(cfg).await?)])
        } else {
            Ok(vec![])
        }
    }
    pub async fn player_libraries(&self, service: &str) -> Result<Value> {
        let cfg = self.player_config(service)?;
        let kind = cfg.kind.as_str();
        let native = match kind {
            "plex" => {
                self.player_get(cfg, "/library/sections/all", &[], &[])
                    .await?
            }
            "audiobookshelf" => self.abs_libraries(service).await?,
            _ => {
                self.player_get(cfg, "/UserViews", &[], &self.player_user_query(cfg).await?)
                    .await?
            }
        };
        let raw = match kind {
            "plex" => rows(&native["MediaContainer"], "Directory")?,
            "audiobookshelf" => rows(&native, "libraries")?,
            _ => rows(&native, "Items")?,
        };
        Ok(
            json!({"service":cfg.name,"kind":kind,"libraries":raw.iter().map(|row|library(kind,row)).collect::<Result<Vec<_>>>()?}),
        )
    }
    pub async fn player_search(
        &self,
        service: &str,
        library_id: &str,
        query: &str,
        limit: Option<i64>,
    ) -> Result<Value> {
        let cfg = self.player_config(service)?;
        let kind = cfg.kind.as_str();
        validate_id(library_id)?;
        if query.trim().is_empty() || query.len() > 1000 || query.chars().any(char::is_control) {
            bail!("search query must be nonempty, up to 1000 bytes");
        }
        let limit = limit.unwrap_or(20);
        if !(1..=100).contains(&limit) {
            bail!("limit must be between 1 and 100");
        }
        let rows = match kind {
            "plex" => {
                validate_plex_id(library_id)?;
                let data = self
                    .player_get(
                        cfg,
                        "/hubs/search",
                        &[],
                        &[
                            ("query", query.into()),
                            ("sectionId", library_id.into()),
                            ("limit", "100".into()),
                        ],
                    )
                    .await?;
                plex_search(&data, library_id)?
            }
            "audiobookshelf" => {
                let data = self
                    .abs_search(service, library_id, query, Some(limit))
                    .await?;
                let mut results = vec![];
                for key in ["book", "podcast"] {
                    if let Some(matches) = data.get(key) {
                        for row in matches.as_array().ok_or_else(|| {
                            anyhow!("Audiobookshelf search returned invalid result list")
                        })? {
                            results.push(row.get("libraryItem").cloned().ok_or_else(|| {
                                anyhow!("Audiobookshelf search row lacks libraryItem")
                            })?);
                        }
                    }
                }
                results
            }
            _ => {
                let mut q = self.player_user_query(cfg).await?;
                q.extend([
                    ("parentId", library_id.into()),
                    ("searchTerm", query.into()),
                    ("recursive", "true".into()),
                    ("limit", limit.to_string()),
                ]);
                let data = self.player_get(cfg, "/Items", &[], &q).await?;
                rows(&data, "Items")?.to_vec()
            }
        };
        let mut seen = std::collections::HashSet::new();
        let mut result = vec![];
        for row in &rows {
            let item = item(kind, row)?;
            let id = item["id"]
                .as_str()
                .ok_or_else(|| anyhow!("missing normalized item ID"))?;
            if seen.insert(id.to_owned()) {
                result.push(item);
                if result.len() == limit as usize {
                    break;
                }
            }
        }
        Ok(json!({"service":cfg.name,"kind":kind,"items":result}))
    }
    async fn player_item_raw(
        &self,
        cfg: &ServiceConfig,
        id: &str,
        episode: Option<&str>,
    ) -> Result<Value> {
        validate_id(id)?;
        let kind = cfg.kind.as_str();
        if episode.is_some() && cfg.kind != ServiceKind::Audiobookshelf {
            bail!("episode_id is only supported by Audiobookshelf");
        }
        match kind {
            "plex" => {
                validate_plex_id(id)?;
                let data = self
                    .player_get(cfg, "/library/metadata/{id}", &[("id", id.into())], &[])
                    .await?;
                plex_metadata(&data, id)
            }
            "audiobookshelf" => self.abs_item(&cfg.name, id, episode).await,
            _ => {
                self.player_get(
                    cfg,
                    "/Items/{id}",
                    &[("id", id.into())],
                    &self.player_user_query(cfg).await?,
                )
                .await
            }
        }
    }
    pub async fn player_item(
        &self,
        service: &str,
        id: &str,
        episode: Option<&str>,
    ) -> Result<Value> {
        let cfg = self.player_config(service)?;
        if episode.is_some() {
            bail!(
                "player_item describes the parent item; use player_progress for an episode or the native Audiobookshelf item command"
            );
        }
        let raw = self.player_item_raw(cfg, id, None).await?;
        Ok(
            json!({"service":cfg.name,"kind":cfg.kind.as_str(),"item":item(cfg.kind.as_str(),&raw)?}),
        )
    }
    pub async fn player_progress(
        &self,
        service: &str,
        id: &str,
        episode: Option<&str>,
    ) -> Result<Value> {
        let cfg = self.player_config(service)?;
        let kind = cfg.kind.as_str();
        validate_id(id)?;
        if episode.is_some() && cfg.kind != ServiceKind::Audiobookshelf {
            bail!("episode_id is only supported by Audiobookshelf");
        }
        let progress = match kind {
            "audiobookshelf" => abs_progress(&self.abs_progress(service, id, episode).await?),
            _ => {
                let data = self.player_item_raw(cfg, id, episode).await?;
                progress_from_item(kind, &data)
            }
        };
        Ok(json!({"service":cfg.name,"kind":kind,"id":id,"episode_id":episode,"progress":progress}))
    }
    pub async fn player_set_progress(
        &self,
        service: &str,
        id: &str,
        episode: Option<&str>,
        position: i64,
        duration: i64,
    ) -> Result<Value> {
        let cfg = self.player_config(service)?;
        if !supports_player_action(cfg.kind, "player_set_progress") {
            bail!(
                "provider does not support common progress writes; use a native playback session if appropriate"
            );
        }
        validate_id(id)?;
        if duration <= 0 || position < 0 || position > duration || duration > 315576000 {
            bail!("duration must be positive, position must be between 0 and duration (seconds)");
        }
        if cfg.kind == ServiceKind::Audiobookshelf {
            return self
                .abs_set_progress(service, id, episode, position, duration)
                .await;
        }
        if episode.is_some() {
            bail!("episode_id is only supported by Audiobookshelf");
        }
        // Jellyfin's account-scoped UserData endpoint, not a fabricated active playback
        // session. Bind the user from the credential and never accept caller user IDs.
        let user = self.jellyfin_user(cfg).await?;
        let raw = self
            .player_get(
                cfg,
                "/Items/{id}",
                &[("id", id.into())],
                &[("userId", user.clone())],
            )
            .await?;
        let observed = normalize::jellyfin_duration(&raw)
            .ok_or_else(|| anyhow!("Jellyfin item lacks a verified duration"))?;
        if (observed - duration as f64).abs() > 2.0 {
            bail!("provided duration differs from the server's item duration");
        }
        let mut body = json!({"PlaybackPositionTicks":position*10_000_000,"PlayedPercentage":position as f64/duration as f64*100.0});
        if position == duration {
            body["Played"] = json!(true);
        }
        let url = build_operation_url(
            cfg,
            "/UserItems/{id}/UserData",
            &[("id", id.into())],
            &[("userId", user)],
        )?;
        let updated = self
            .client_ref()
            .request_url(
                reqwest::Method::POST,
                cfg,
                url,
                Some(body),
                Some("application/json"),
            )
            .await?;
        let progress = normalize::jellyfin_progress(&raw, &updated);
        let acknowledged = if position == duration {
            progress["finished"].as_bool() == Some(true)
        } else {
            progress["position_seconds"]
                .as_f64()
                .is_some_and(|actual| (actual - position as f64).abs() < 0.01)
        };
        if !acknowledged {
            bail!("Jellyfin did not confirm requested progress; inspect item before retrying");
        }
        Ok(json!({"service":cfg.name,"kind":"jellyfin","id":id,"progress":progress}))
    }
}
fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        bail!("invalid player resource ID");
    }
    Ok(())
}
fn validate_plex_id(id: &str) -> Result<()> {
    if !id.bytes().all(|b| b.is_ascii_digit()) {
        bail!("Plex resource IDs must be numeric rating keys or section IDs");
    }
    Ok(())
}
#[cfg(test)]
#[path = "player_tests.rs"]
mod tests;
