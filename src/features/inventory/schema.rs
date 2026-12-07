use super::report::JSON_SCHEMA_VERSION;
use serde_json::{Value, json};

pub(super) fn schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "xfetch inventory report",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "schema_version": { "const": JSON_SCHEMA_VERSION },
            "xfetch_version": { "type": "string", "minLength": 1 },
            "os": { "enum": ["linux", "macos", "windows"] },
            "distribution_id": { "type": ["string", "null"], "pattern": "^[a-z0-9._-]+$" },
            "kernel_release": { "type": ["string", "null"], "pattern": "^[A-Za-z0-9._+-]+$" },
            "process_architecture": { "type": "string", "minLength": 1 },
            "memory_total_bytes": { "type": ["integer", "null"], "minimum": 1, "maximum": u64::MAX }
        },
        "required": [
            "schema_version", "xfetch_version", "os", "distribution_id",
            "kernel_release", "process_architecture", "memory_total_bytes"
        ],
        "if": { "properties": { "os": { "enum": ["macos", "windows"] } } },
        "then": { "properties": { "distribution_id": { "type": "null" } } }
    })
}
