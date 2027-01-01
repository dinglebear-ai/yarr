//! Lossless identity and honest optional fields for the portable player layer.
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};

pub(super) fn rows<'a>(value: &'a Value, name: &str) -> Result<&'a [Value]> {
    value
        .get(name)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| anyhow!("unexpected player response: missing {name} list"))
}
fn scalar_id(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}
fn field<'a>(value: &'a Value, names: &[&str]) -> &'a Value {
    names
        .iter()
        .find_map(|name| value.get(*name))
        .unwrap_or(&Value::Null)
}
fn number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|s| s.parse::<f64>().ok()))
        .filter(|n| n.is_finite() && *n >= 0.0)
}
fn unit(value: &Value, divisor: f64) -> Option<f64> {
    number(value).map(|n| n / divisor)
}
fn identity(value: &Value) -> Result<String> {
    scalar_id(value).ok_or_else(|| anyhow!("player response lacks stable resource ID"))
}
pub(super) fn library(kind: &str, row: &Value) -> Result<Value> {
    let (id, title, media_type) = match kind {
        "plex" => (&row["key"], &row["title"], &row["type"]),
        "audiobookshelf" => (&row["id"], &row["name"], &row["mediaType"]),
        _ => (
            field(row, &["Id", "id"]),
            field(row, &["Name", "name"]),
            field(row, &["CollectionType", "collectionType", "Type", "type"]),
        ),
    };
    Ok(json!({"id":identity(id)?,"title":title,"type":media_type}))
}
pub(super) fn item(kind: &str, row: &Value) -> Result<Value> {
    let (id, title, media_type, description, year, duration) = match kind {
        "plex" => (
            &row["ratingKey"],
            &row["title"],
            &row["type"],
            &row["summary"],
            &row["year"],
            unit(&row["duration"], 1000.0),
        ),
        "audiobookshelf" => (
            &row["id"],
            &row["media"]["metadata"]["title"],
            &row["mediaType"],
            &row["media"]["metadata"]["description"],
            &row["media"]["metadata"]["publishedYear"],
            number(&row["media"]["duration"]),
        ),
        _ => (
            field(row, &["Id", "id"]),
            field(row, &["Name", "name"]),
            field(row, &["Type", "type"]),
            field(row, &["Overview", "overview"]),
            field(row, &["ProductionYear", "productionYear"]),
            jellyfin_duration(row),
        ),
    };
    Ok(
        json!({"id":identity(id)?,"title":title,"type":media_type,"description":description,"year":year,"duration_seconds":duration}),
    )
}
pub(super) fn jellyfin_duration(item: &Value) -> Option<f64> {
    unit(field(item, &["RunTimeTicks", "runTimeTicks"]), 10_000_000.0)
}
pub(super) fn plex_metadata(data: &Value, id: &str) -> Result<Value> {
    let entries = rows(&data["MediaContainer"], "Metadata")?;
    entries
        .iter()
        .find(|row| scalar_id(&row["ratingKey"]).as_deref() == Some(id))
        .cloned()
        .ok_or_else(|| anyhow!("Plex response did not contain the requested rating key"))
}
pub(super) fn plex_search(data: &Value, library_id: &str) -> Result<Vec<Value>> {
    let container = data
        .get("MediaContainer")
        .ok_or_else(|| anyhow!("missing Plex MediaContainer"))?;
    let Some(hubs) = container.get("Hub") else {
        if container.get("size").and_then(Value::as_u64) == Some(0) {
            return Ok(vec![]);
        }
        bail!("missing Plex search hubs");
    };
    let mut result = vec![];
    for hub in hubs
        .as_array()
        .ok_or_else(|| anyhow!("invalid Plex search hubs"))?
    {
        if let Some(metadata) = hub.get("Metadata") {
            for row in metadata
                .as_array()
                .ok_or_else(|| anyhow!("invalid Plex hub metadata"))?
            {
                if scalar_id(&row["ratingKey"]).is_some()
                    && scalar_id(&row["librarySectionID"]).as_deref() == Some(library_id)
                {
                    result.push(row.clone());
                }
            }
        }
    }
    Ok(result)
}
pub(super) fn progress_from_item(kind: &str, row: &Value) -> Value {
    if kind == "plex" {
        return json!({"position_seconds":unit(&row["viewOffset"],1000.0),"duration_seconds":unit(&row["duration"],1000.0),"finished":number(&row["viewCount"]).map(|n|n>0.0)});
    }
    jellyfin_progress(row, field(row, &["UserData", "userData"]))
}
pub(super) fn jellyfin_progress(item: &Value, user: &Value) -> Value {
    json!({"position_seconds":unit(field(user,&["PlaybackPositionTicks","playbackPositionTicks"]),10_000_000.0),"duration_seconds":jellyfin_duration(item),"finished":field(user,&["Played","played"]).as_bool()})
}
pub(super) fn abs_progress(row: &Value) -> Value {
    json!({"position_seconds":number(&row["currentTime"]),"duration_seconds":number(&row["duration"]),"finished":row["isFinished"].as_bool()})
}

#[cfg(test)]
#[path = "player_normalize_tests.rs"]
mod tests;
