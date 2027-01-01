//! Shared downloader capability with explicit protocol adapters. Native clients
//! keep their wire formats and existing action semantics; the common verbs
//! do not manufacture unsupported behavior or infer a protocol from credentials.

mod metube;
pub mod qbit;
pub mod sab;

use anyhow::{Result, bail};
use serde_json::Value;

use crate::app::YarrService;
use crate::capability::{Capability, DownloadAdapter};
use crate::config::ServiceConfig;

impl YarrService {
    /// Resolve a DownloadClient service and verify its capability. Central helper
    /// so every download method shares one capability-checked resolution path; a
    /// non-download kind (e.g. plex) is rejected here before any request is built.
    fn download_context<'a>(&'a self, service: &str) -> Result<&'a ServiceConfig> {
        self.service_of_capability(service, Capability::DownloadClient)
    }

    /// List the active downloads, slimmed. READ.
    ///
    /// Each protocol returns its existing native-compatible queue shape.
    pub async fn download_queue(&self, service: &str) -> Result<Value> {
        let config = self.download_context(service)?;
        match adapter(config)? {
            DownloadAdapter::Sabnzbd => sab::queue(self, config).await,
            DownloadAdapter::Qbittorrent => qbit::queue(self, config).await,
            DownloadAdapter::Metube => metube::queue(self, config).await,
        }
    }

    /// Read completion and failure history (SABnzbd only).
    pub async fn download_history(
        &self,
        service: &str,
        start: i64,
        limit: i64,
        failed_only: bool,
    ) -> Result<Value> {
        let config = self.download_context(service)?;
        anyhow::ensure!(
            adapter(config)? == DownloadAdapter::Sabnzbd,
            "download history requires SABnzbd"
        );
        anyhow::ensure!(
            start >= 0 && (1..=500).contains(&limit),
            "start must be nonnegative and limit must be 1..=500"
        );
        sab::history(self, config, start, limit, failed_only).await
    }

    /// Add a download by URL/magnet. Mutating but not destructive — runs
    /// immediately, no confirm gate.
    pub async fn download_add(&self, service: &str, url: &str) -> Result<Value> {
        let config = self.download_context(service)?;
        match adapter(config)? {
            DownloadAdapter::Sabnzbd => sab::add(self, config, url).await,
            DownloadAdapter::Qbittorrent => qbit::add(self, config, url).await,
            DownloadAdapter::Metube => metube::add(self, config, url).await,
        }
    }

    /// Pause downloads (all, or a specific id/hash). Mutating but not
    /// destructive — runs immediately, no confirm gate.
    pub async fn download_pause(&self, service: &str, id: Option<&str>) -> Result<Value> {
        let config = self.download_context(service)?;
        match adapter(config)? {
            DownloadAdapter::Sabnzbd => sab::pause(self, config, id).await,
            DownloadAdapter::Qbittorrent => qbit::pause(self, config, id).await,
            DownloadAdapter::Metube => bail!("MeTube does not support pausing; no action taken"),
        }
    }

    /// Resume downloads (all, or a specific id/hash). Mutating but not
    /// destructive — runs immediately, no confirm gate.
    pub async fn download_resume(&self, service: &str, id: Option<&str>) -> Result<Value> {
        let config = self.download_context(service)?;
        match adapter(config)? {
            DownloadAdapter::Sabnzbd => sab::resume(self, config, id).await,
            DownloadAdapter::Qbittorrent => qbit::resume(self, config, id).await,
            DownloadAdapter::Metube => metube::resume(self, config, id).await,
        }
    }

    /// Remove a download. For SAB and qBit, `delete_files` (default false) also
    /// deletes downloaded data. MeTube supports cancellation only. DESTRUCTIVE — by default on MCP the connected client is elicited
    /// for confirmation before dispatch reaches here.
    pub async fn download_remove(
        &self,
        service: &str,
        id: &str,
        delete_files: bool,
    ) -> Result<Value> {
        let config = self.download_context(service)?;
        match adapter(config)? {
            DownloadAdapter::Sabnzbd => sab::remove(self, config, id, delete_files).await,
            DownloadAdapter::Qbittorrent => qbit::remove(self, config, id, delete_files).await,
            DownloadAdapter::Metube => metube::remove(self, config, id, delete_files).await,
        }
    }
}

fn adapter(config: &ServiceConfig) -> Result<DownloadAdapter> {
    config
        .kind
        .download_adapter()
        .ok_or_else(|| anyhow::anyhow!("service has no downloader adapter"))
}

#[cfg(test)]
#[path = "download_tests.rs"]
mod tests;
