//! Edits an existing `.env` file without touching lines that setup doesn't manage.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Result, bail};

use crate::config::{migrated_env_key, parse_dotenv};

/// Save `settings` to `<data_dir>/.env`. Comments, unmanaged settings and lines
/// that already hold the right value stay exactly as they were.
pub(super) fn save(data_dir: &Path, settings: &[(String, String)]) -> Result<()> {
    let path = data_dir.join(".env");
    if std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        bail!("refusing to replace {}: it is a symlink", path.display());
    }
    let existing = match std::fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    let merged = merge(&path, &existing, settings)?;
    if merged != existing || !path.exists() {
        replace_file(data_dir, &path, &merged)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub(super) fn merge(path: &Path, existing: &str, settings: &[(String, String)]) -> Result<String> {
    let before = parse_dotenv(path, existing)?;
    // `bearer` only replaces a mode that is already there. It is the default, and a new
    // line would hide the mode in `config.toml`.
    let settings: Vec<_> = settings
        .iter()
        .filter(|(key, value)| {
            key != "YARR_MCP_AUTH_MODE" || value != "bearer" || before.contains_key(key)
        })
        .cloned()
        .collect();
    let mut lines: Vec<String> = existing.lines().map(String::from).collect();
    for (key, value) in &settings {
        if before.get(key) == Some(value) {
            continue;
        }
        let line = dotenv_assignment(key, value)?;
        // An older RUSTARR_ name counts as the same setting.
        match lines
            .iter()
            .position(|line| line_key(line).as_ref() == Some(key))
        {
            Some(first) => {
                lines[first] = line;
                let mut index = 0;
                lines.retain(|line| {
                    index += 1;
                    index - 1 <= first || line_key(line).as_ref() != Some(key)
                });
            }
            None => lines.push(line),
        }
    }

    let mut merged = lines.join("\n");
    if !merged.is_empty() {
        merged.push('\n');
    }

    // Read the result back, so a file that can't be edited safely is left alone.
    let mut expected = before;
    expected.extend(settings.iter().cloned());
    if !parse_dotenv(path, &merged).is_ok_and(|actual| actual == expected) {
        bail!(
            "could not update {} without changing other settings in it",
            path.display()
        );
    }
    Ok(merged)
}

fn line_key(line: &str) -> Option<String> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    let (key, _) = line.split_once('=')?;
    Some(migrated_env_key(key.trim()))
}

fn replace_file(data_dir: &Path, path: &Path, contents: &str) -> Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let temp_path = data_dir.join(format!(
        ".env.tmp.{}.{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;

        // A new file gets mode 0o600 right away. An existing one would keep its own
        // permissions while the secrets are written, so create_new refuses it.
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&temp_path)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
    }
    #[cfg(not(unix))]
    std::fs::write(&temp_path, contents)?;
    std::fs::rename(&temp_path, path).inspect_err(|_| {
        // Don't leave a file with secrets behind.
        let _ = std::fs::remove_file(&temp_path);
    })?;
    Ok(())
}

pub(crate) fn dotenv_assignment(key: &str, value: &str) -> Result<String> {
    Ok(format!("{key}={}", dotenv_value(value)?))
}

fn dotenv_value(value: &str) -> Result<String> {
    if value.chars().any(|c| matches!(c, '\n' | '\r' | '\0')) {
        bail!("dotenv values cannot contain newlines or NUL bytes");
    }

    if value.chars().all(|c| {
        c.is_ascii_alphanumeric()
            || matches!(c, '_' | '-' | '.' | '/' | ':' | '@' | '%' | '+' | '=' | ',')
    }) {
        return Ok(value.to_string());
    }

    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    Ok(format!("\"{escaped}\""))
}

#[cfg(test)]
#[path = "env_file_tests.rs"]
mod tests;
