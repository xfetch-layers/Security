use super::InventoryFacts;
use serde::{Deserialize, Deserializer, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) const JSON_SCHEMA_VERSION: u32 = 1;
pub(super) const ASSET_SCHEMA_VERSION: u32 = 2;
const SUPPORTED_SYSTEMS: [&str; 3] = ["linux", "macos", "windows"];
const MAX_REPORT_BYTES: u64 = 16 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Inventory {
    pub(super) schema_version: u32,
    pub(super) xfetch_version: String,
    pub(super) os: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub(super) distribution_id: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub(super) kernel_release: Option<String>,
    pub(super) process_architecture: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub(super) memory_total_bytes: Option<u64>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub(super) asset_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub(super) collected_at_unix_secs: Option<u64>,
}

fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    input: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(input).map(Some)
}

pub(super) fn unix_time() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .map_err(|error| format!("system clock precedes the Unix epoch: {error}"))
}

pub(super) fn valid_asset_id(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

impl Inventory {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    pub(super) fn from_facts(facts: InventoryFacts, xfetch_version: String) -> Self {
        Self {
            schema_version: JSON_SCHEMA_VERSION,
            xfetch_version,
            os: std::env::consts::OS.to_owned(),
            distribution_id: facts.distribution_id,
            kernel_release: facts.kernel_release,
            process_architecture: std::env::consts::ARCH.to_owned(),
            memory_total_bytes: facts.memory_total_bytes,
            asset_id: None,
            collected_at_unix_secs: None,
        }
    }
}

pub(super) fn load_report(path: &Path) -> Result<(Vec<u8>, Inventory), String> {
    let bytes = read_bounded(path, MAX_REPORT_BYTES)?;
    let report = parse_report(&bytes)?;
    Ok((bytes, report))
}

pub(super) fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let read = || -> std::io::Result<Vec<u8>> {
        if !path.metadata()?.is_file() {
            return Err(std::io::Error::other("expected a regular file"));
        }
        let mut bytes = Vec::new();
        File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Err(std::io::Error::other(format!("file exceeds {limit} bytes")));
        }
        Ok(bytes)
    };
    read().map_err(|error| format!("cannot read {}: {error}", path.display()))
}

pub(super) fn parse_report(bytes: &[u8]) -> Result<Inventory, String> {
    let report: Inventory = serde_json::from_slice(bytes)
        .map_err(|error| format!("invalid inventory report: {error}"))?;
    let valid_version = match report.schema_version {
        JSON_SCHEMA_VERSION => report.asset_id.is_none() && report.collected_at_unix_secs.is_none(),
        ASSET_SCHEMA_VERSION => {
            report.asset_id.as_deref().is_some_and(valid_asset_id)
                && report.collected_at_unix_secs.is_some_and(|time| time > 0)
        }
        _ => false,
    };
    if !valid_version
        || !SUPPORTED_SYSTEMS.contains(&report.os.as_str())
        || (report.os != "linux" && report.distribution_id.is_some())
        || report.xfetch_version.is_empty()
        || report.process_architecture.is_empty()
        || report.memory_total_bytes == Some(0)
        || report.distribution_id.as_deref().is_some_and(|value| {
            value.is_empty()
                || !value.bytes().all(|byte| {
                    byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
                })
        })
        || report
            .kernel_release
            .as_deref()
            .is_some_and(|value| !valid_kernel_release(value))
    {
        return Err("inventory report does not match a supported schema".to_string());
    }
    Ok(report)
}

pub(super) fn valid_kernel_release(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::{Value, json};

    pub(in crate::features::inventory) fn fixture() -> Value {
        json!({
            "schema_version": JSON_SCHEMA_VERSION, "xfetch_version": "1.0.5",
            "os": "linux", "distribution_id": "debian", "kernel_release": "6.1.0",
            "process_architecture": "x86_64", "memory_total_bytes": 4096,
        })
    }

    #[test]
    fn validates_fields_and_requires_explicit_nulls() {
        let mut value = fixture();
        let parse = |value: &Value| parse_report(&serde_json::to_vec(value).unwrap());
        assert!(parse(&value).is_ok());
        value["kernel_release"] = Value::Null;
        assert!(parse(&value).is_ok());
        value.as_object_mut().unwrap().remove("kernel_release");
        assert!(parse(&value).is_err());
        for (key, invalid) in [
            ("schema_version", json!(JSON_SCHEMA_VERSION + 1)),
            ("hostname", json!("private")),
            ("memory_total_bytes", json!(0)),
            ("distribution_id", json!("invalid id")),
            ("kernel_release", json!("two words")),
            ("os", json!("windows")),
        ] {
            let mut value = fixture();
            value[key] = invalid;
            assert!(parse(&value).is_err(), "{key}");
        }
    }
}
