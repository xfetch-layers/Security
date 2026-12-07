use super::Signer;
use super::compare;
use super::json_output;
use super::openssh::{absolute, execute, ssh_keygen};
use super::report::{Inventory, load_report, read_bounded};
use serde_json::json;
use std::io::Write;
use std::path::Path;
use tempfile::{NamedTempFile, TempPath};

const MAX_SIGNATURE_BYTES: u64 = 16 * 1024;
const MAX_TRUST_BYTES: u64 = 256 * 1024;

pub(super) fn sign(report: &Path, key: &Path) -> Result<String, String> {
    let (bytes, _) = load_report(report)?;
    let key = absolute(key)?;
    if !key.is_file() {
        return Err(format!("expected a signing key file at {}", key.display()));
    }
    let mut command = ssh_keygen("sign")?;
    command.arg("-f").arg(key);
    String::from_utf8(execute(command, &bytes)?)
        .map_err(|error| format!("invalid OpenSSH signature encoding: {error}"))
}

pub(super) fn verify(report: &Path, signature: &Path, signer: &Signer) -> Result<String, String> {
    let trusted = TrustedSigner::load(signer)?;
    let inventory = trusted.verify(report, signature)?;
    json_output(&json!({
        "verified": true,
        "identity": signer.identity,
        "schema_version": inventory.schema_version,
    }))
}

pub(super) fn compare(
    before: &Path,
    after: &Path,
    before_signature: &Path,
    after_signature: &Path,
    signer: &Signer,
) -> Result<String, String> {
    let trusted = TrustedSigner::load(signer)?;
    let before = trusted.verify(before, before_signature)?;
    let after = trusted.verify(after, after_signature)?;
    json_output(&compare::compare(&before, &after, &signer.identity))
}

struct TrustedSigner<'a> {
    allowed_signers: TempPath,
    identity: &'a str,
}

impl<'a> TrustedSigner<'a> {
    fn load(signer: &'a Signer) -> Result<Self, String> {
        if signer.identity.trim().is_empty() || signer.identity.chars().any(char::is_control) {
            return Err(
                "signer identity must be nonempty and contain no control characters".into(),
            );
        }
        // Both sides of a comparison must use the same trust list.
        let allowed_signers = snapshot(&signer.allowed_signers, MAX_TRUST_BYTES)?;
        Ok(Self {
            allowed_signers,
            identity: &signer.identity,
        })
    }

    fn verify(&self, report: &Path, signature: &Path) -> Result<Inventory, String> {
        let (bytes, inventory) = load_report(report)?;
        let signature = snapshot(signature, MAX_SIGNATURE_BYTES)?;
        let mut command = ssh_keygen("verify")?;
        command
            .arg("-f")
            .arg(&self.allowed_signers)
            .arg("-I")
            .arg(self.identity)
            .arg("-s")
            .arg(&signature);
        execute(command, &bytes)?;
        Ok(inventory)
    }
}

fn snapshot(path: &Path, limit: u64) -> Result<TempPath, String> {
    let bytes = read_bounded(path, limit)?;
    let mut file = NamedTempFile::new()
        .map_err(|error| format!("cannot create a temporary verification file: {error}"))?;
    file.write_all(&bytes)
        .map_err(|error| format!("cannot write a temporary verification file: {error}"))?;
    // Close the handle before OpenSSH opens the file on Windows.
    Ok(file.into_temp_path())
}
