use super::{Args, execute};

#[test]
fn reports_file_metadata_as_json() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("sample.txt");
    std::fs::write(&path, b"hello").unwrap();

    let json: serde_json::Value = serde_json::from_str(
        &execute(
            Args { path, json: true },
            Some(directory.path().to_str().unwrap()),
        )
        .unwrap(),
    )
    .unwrap();

    assert_eq!(json["kind"], "file");
    assert_eq!(json["name"], "sample.txt");
    assert_eq!(json["extension"], "txt");
    assert_eq!(json["size_bytes"], 5);
    assert_eq!(json["symlink"], false);
}

#[test]
fn reports_human_readable_metadata() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("sample.txt");
    std::fs::write(&path, b"hello").unwrap();

    let output = execute(
        Args { path, json: false },
        Some(directory.path().to_str().unwrap()),
    )
    .unwrap();

    assert!(output.contains("Kind: file"));
    assert!(output.contains("Size: 5 bytes"));
}

#[test]
fn rejects_missing_paths() {
    let directory = tempfile::tempdir().unwrap();
    let error = execute(
        Args {
            path: directory.path().join("missing"),
            json: false,
        },
        None,
    )
    .unwrap_err();
    assert!(error.contains("cannot read metadata"));
}
