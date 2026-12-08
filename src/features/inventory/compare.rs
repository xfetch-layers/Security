use super::report::{Inventory, JSON_SCHEMA_VERSION};
use serde_json::{Value, json};

pub(super) fn compare(before: &Inventory, after: &Inventory, identity: &str) -> Value {
    let fields = [
        ("os", json!(before.os), json!(after.os)),
        (
            "xfetch_version",
            json!(before.xfetch_version),
            json!(after.xfetch_version),
        ),
        (
            "distribution_id",
            json!(before.distribution_id),
            json!(after.distribution_id),
        ),
        (
            "kernel_release",
            json!(before.kernel_release),
            json!(after.kernel_release),
        ),
        (
            "process_architecture",
            json!(before.process_architecture),
            json!(after.process_architecture),
        ),
        (
            "memory_total_bytes",
            json!(before.memory_total_bytes),
            json!(after.memory_total_bytes),
        ),
    ];
    let differences: Vec<_> = fields
        .into_iter()
        .filter_map(|(field, before, after)| {
            let status = if before.is_null() || after.is_null() {
                "unavailable"
            } else if before != after {
                "changed"
            } else {
                return None;
            };
            Some(json!({ "field": field, "status": status, "before": before, "after": after }))
        })
        .collect();
    json!({ "schema_version": JSON_SCHEMA_VERSION, "identity": identity, "differences": differences })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::inventory::report::tests::fixture;

    #[test]
    fn separates_changes_from_unavailable_values() {
        let before: Inventory = serde_json::from_value(fixture()).unwrap();
        let mut after_value = fixture();
        after_value["kernel_release"] = Value::Null;
        after_value["memory_total_bytes"] = json!(8192);
        let after: Inventory = serde_json::from_value(after_value).unwrap();
        assert_eq!(compare(&before, &before, "demo")["differences"], json!([]));
        assert_eq!(
            compare(&before, &after, "demo")["differences"],
            json!([
                { "field": "kernel_release", "status": "unavailable", "before": "6.1.0", "after": null },
                { "field": "memory_total_bytes", "status": "changed", "before": 4096, "after": 8192 },
            ])
        );
    }
}
