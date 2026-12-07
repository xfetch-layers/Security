use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use xfetch_layer_api::{LayerDescription, LayerRequest, LayerResponse};

fn call(request: &LayerRequest) -> Vec<u8> {
    let output = Command::new(env!("CARGO_BIN_EXE_xfetch-layer-security"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child
                .stdin
                .take()
                .unwrap()
                .write_all(&serde_json::to_vec(request).unwrap())?;
            child.wait_with_output()
        })
        .unwrap();
    assert!(output.status.success());
    output.stdout
}

fn inventory(args: &[&str]) -> LayerResponse {
    let argv = std::iter::once("inventory")
        .chain(args.iter().copied())
        .map(str::to_owned)
        .collect();
    let mut request = LayerRequest::command("security", "security", argv);
    request
        .env
        .insert("XFETCH_VERSION".to_string(), "1.0.5".to_string());
    serde_json::from_slice(&call(&request)).unwrap()
}

fn successful(response: LayerResponse) -> String {
    assert_eq!(response.exit_code, 0, "{}", response.stderr);
    assert!(response.stderr.is_empty());
    response.stdout
}

#[test]
fn describes_one_layer_and_accepts_help() {
    let request = LayerRequest::describe("security", None);
    let description: LayerDescription = serde_json::from_slice(&call(&request)).unwrap();
    assert_eq!(description.name, "security");
    assert_eq!(description.commands[0].name, "security inventory");
    assert!(description.hooks.is_empty());
    assert!(successful(inventory(&["--help"])).contains("verify"));
    assert_eq!(inventory(&["verify"]).exit_code, 2);
}

#[test]
fn collects_only_versioned_inventory_fields() {
    let report: Value = serde_json::from_str(&successful(inventory(&[]))).unwrap();
    let schema: Value = serde_json::from_str(&successful(inventory(&["schema"]))).unwrap();
    assert_eq!(report["os"], std::env::consts::OS);
    assert_eq!(report["process_architecture"], std::env::consts::ARCH);
    assert_eq!(report["xfetch_version"], "1.0.5");
    assert_eq!(report["schema_version"], 1);
    assert!(report["memory_total_bytes"].as_u64().unwrap() > 0);
    assert!(
        report["kernel_release"]
            .as_str()
            .is_some_and(|release| !release.is_empty())
    );
    assert!(
        report
            .as_object()
            .unwrap()
            .keys()
            .eq(schema["properties"].as_object().unwrap().keys())
    );
}

#[test]
fn catalog_matches_the_manifest_and_package() {
    let manifest: Value = serde_json::from_str(include_str!("../xfetch-layer.json")).unwrap();
    let catalog: Value = serde_json::from_str(include_str!("../index.json")).unwrap();
    assert_eq!(catalog["schema_version"], 1);
    assert_eq!(catalog["catalog_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["description"], env!("CARGO_PKG_DESCRIPTION"));
    let entries = catalog["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["path"], ".");
    assert_eq!(entries[0]["install"], "security");
    for key in [
        "name",
        "version",
        "description",
        "kind",
        "runtime",
        "sdk_version",
        "min_xfetch_version",
    ] {
        assert_eq!(manifest[key], entries[0][key], "{key}");
    }
}

#[test]
fn signs_verifies_and_compares_exact_report_bytes() {
    let directory = tempfile::tempdir().unwrap();
    let at = |name| directory.path().join(name);
    let key = at("test key");
    let output = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(&key)
        .output()
        .expect("install OpenSSH client to run the signature tests");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let trust = at("allowed signers");
    let public_key = std::fs::read_to_string(at("test key.pub")).unwrap();
    std::fs::write(&trust, format!("ci@example.org {public_key}")).unwrap();
    let before = at("before.json");
    let after = at("after.json");
    let before_sig = at("before.sig");
    let after_sig = at("after.sig");
    let mut report: Value = json!({
        "schema_version": 1, "xfetch_version": "1.0.5", "os": "linux",
        "distribution_id": "debian", "kernel_release": "6.1.0",
        "process_architecture": "x86_64", "memory_total_bytes": 4096
    });
    write_report(&before, &report);
    report["memory_total_bytes"] = json!(8192);
    write_report(&after, &report);

    for (report, sig) in [(&before, &before_sig), (&after, &after_sig)] {
        let signature = successful(inventory(&["sign", path(report), "--key", path(&key)]));
        assert!(signature.starts_with("-----BEGIN SSH SIGNATURE-----"));
        std::fs::write(sig, signature).unwrap();
    }

    let verify = |identity| {
        inventory(&[
            "verify",
            path(&before),
            "--signature",
            path(&before_sig),
            "--allowed-signers",
            path(&trust),
            "--identity",
            identity,
        ])
    };
    let comparison = || {
        inventory(&[
            "compare",
            path(&before),
            path(&after),
            "--before-signature",
            path(&before_sig),
            "--after-signature",
            path(&after_sig),
            "--allowed-signers",
            path(&trust),
            "--identity",
            "ci@example.org",
        ])
    };
    let verified: Value = serde_json::from_str(&successful(verify("ci@example.org"))).unwrap();
    assert_eq!(verified["verified"], true);
    assert_eq!(verify("someone-else@example.org").exit_code, 1);

    let changes: Value = serde_json::from_str(&successful(comparison())).unwrap();
    assert_eq!(
        changes["differences"],
        json!([
            {"field": "memory_total_bytes", "status": "changed", "before": 4096, "after": 8192}
        ])
    );

    // Reformatting leaves the JSON values unchanged, but changes the signed bytes.
    std::fs::write(&after, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    let rejected = comparison();
    assert_eq!(rejected.exit_code, 1);
    assert!(rejected.stdout.is_empty());

    std::fs::write(&before, vec![b' '; 16 * 1024 + 1]).unwrap();
    let oversized = verify("ci@example.org");
    assert_eq!(oversized.exit_code, 1);
    assert!(oversized.stderr.contains("exceeds 16384 bytes"));
}

fn write_report(path: &Path, report: &Value) {
    std::fs::write(path, serde_json::to_vec(report).unwrap()).unwrap();
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}
