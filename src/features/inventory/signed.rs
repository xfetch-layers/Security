use super::Signer;
use super::compare;
use super::json_output;
use super::openssh::{absolute, execute, ssh_keygen};
use super::report::{Inventory, load_report, read_bounded, unix_time, valid_asset_id};
use serde_json::json;
use std::io::Write;
use std::path::Path;
use tempfile::{NamedTempFile, TempPath};

const MAX_SIGNATURE_BYTES: u64 = 16 * 1024;
const MAX_TRUST_BYTES: u64 = 256 * 1024;
const MAX_REVOCATION_BYTES: u64 = 1024 * 1024;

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
    let mut result = json!({
        "verified": true,
        "identity": signer.identity,
        "schema_version": inventory.schema_version,
    });
    if let Some(asset_id) = inventory.asset_id {
        result["asset_id"] = json!(asset_id);
        result["collected_at_unix_secs"] = json!(inventory.collected_at_unix_secs);
    }
    json_output(&result)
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
    if before.asset_id != after.asset_id {
        return Err("inventory reports must describe the same asset".into());
    }
    if before.collected_at_unix_secs > after.collected_at_unix_secs {
        return Err("baseline inventory is newer than the comparison report".into());
    }
    let mut result = compare::compare(&before, &after, &signer.identity);
    if let Some(asset_id) = after.asset_id {
        result["asset_id"] = json!(asset_id);
        result["before_collected_at_unix_secs"] = json!(before.collected_at_unix_secs);
        result["after_collected_at_unix_secs"] = json!(after.collected_at_unix_secs);
    }
    json_output(&result)
}

struct TrustedSigner<'a> {
    allowed_signers: TempPath,
    revoked_keys: Option<TempPath>,
    signer: &'a Signer,
    now: Option<u64>,
}

impl<'a> TrustedSigner<'a> {
    fn load(signer: &'a Signer) -> Result<Self, String> {
        if signer.identity.trim().is_empty() || signer.identity.chars().any(char::is_control) {
            return Err(
                "signer identity must be nonempty and contain no control characters".into(),
            );
        }
        if signer
            .asset_id
            .as_deref()
            .is_some_and(|id| !valid_asset_id(id))
        {
            return Err("invalid expected asset ID".into());
        }
        // Both signatures in a comparison use the same trust and time policy.
        let now = signer.max_age_secs.map(|_| unix_time()).transpose()?;
        let allowed_signers = snapshot(&signer.allowed_signers, MAX_TRUST_BYTES)?;
        let revoked_keys = signer
            .revoked_keys
            .as_deref()
            .map(|path| snapshot(path, MAX_REVOCATION_BYTES))
            .transpose()?;
        Ok(Self {
            allowed_signers,
            revoked_keys,
            signer,
            now,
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
            .arg(&self.signer.identity)
            .arg("-s")
            .arg(&signature);
        if let Some(revoked_keys) = &self.revoked_keys {
            command.arg("-r").arg(revoked_keys);
        }
        execute(command, &bytes)?;
        self.verify_asset(&inventory)?;
        Ok(inventory)
    }

    fn verify_asset(&self, inventory: &Inventory) -> Result<(), String> {
        if let Some(expected) = &self.signer.asset_id
            && inventory.asset_id.as_ref() != Some(expected)
        {
            return Err("signed inventory does not match the expected asset".into());
        }
        if let Some((now, max_age)) = self.now.zip(self.signer.max_age_secs) {
            let time = inventory
                .collected_at_unix_secs
                .ok_or("inventory has no signed collection time")?;
            let age = now
                .checked_sub(time)
                .ok_or("inventory collection time is in the future")?;
            if age > max_age {
                return Err("inventory report exceeds the maximum age".into());
            }
        }
        Ok(())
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
