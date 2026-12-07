mod compare;
#[cfg(target_os = "linux")]
mod linux;
mod openssh;
mod report;
mod schema;
mod signed;

use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum Action {
    /// Print the JSON Schema for reports.
    Schema,
    /// Sign a report and print its detached OpenSSH signature.
    Sign {
        report: PathBuf,
        #[arg(long)]
        key: PathBuf,
    },
    /// Verify a report using an explicitly trusted signer.
    Verify {
        report: PathBuf,
        #[arg(long)]
        signature: PathBuf,
        #[command(flatten)]
        signer: Signer,
    },
    /// Compare reports after verifying both signatures.
    Compare {
        before: PathBuf,
        after: PathBuf,
        #[arg(long)]
        before_signature: PathBuf,
        #[arg(long)]
        after_signature: PathBuf,
        #[command(flatten)]
        signer: Signer,
    },
}

#[derive(clap::Args)]
pub(crate) struct Signer {
    #[arg(long)]
    allowed_signers: PathBuf,
    #[arg(long)]
    identity: String,
}

struct InventoryFacts {
    distribution_id: Option<String>,
    kernel_release: Option<String>,
    memory_total_bytes: Option<u64>,
}

pub(crate) fn run(action: Option<Action>, host_version: Option<&str>) -> Result<String, String> {
    match action {
        None => collect(host_version),
        Some(Action::Schema) => json_output(&schema::schema()),
        Some(Action::Sign { report, key }) => signed::sign(&report, &key),
        Some(Action::Verify {
            report,
            signature,
            signer,
        }) => signed::verify(&report, &signature, &signer),
        Some(Action::Compare {
            before,
            after,
            before_signature,
            after_signature,
            signer,
        }) => signed::compare(
            &before,
            &after,
            &before_signature,
            &after_signature,
            &signer,
        ),
    }
}

fn json_output(value: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value)
        .map(|json| format!("{json}\n"))
        .map_err(|error| format!("cannot serialize inventory: {error}"))
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn collect(host_version: Option<&str>) -> Result<String, String> {
    let version = host_version
        .filter(|version| !version.is_empty())
        .ok_or("missing XFETCH_VERSION in the layer request")?;
    let output = json_output(&report::Inventory::from_facts(
        collect_facts(),
        version.to_owned(),
    ))?;
    report::parse_report(output.as_bytes())?;
    Ok(output)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn collect(_host_version: Option<&str>) -> Result<String, String> {
    Err("inventory collection is supported on Linux, macOS, and Windows".to_string())
}

#[cfg(target_os = "linux")]
use linux::collect_inventory as collect_facts;

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn collect_facts() -> InventoryFacts {
    use sysinfo::{MemoryRefreshKind, RefreshKind, System};

    let refresh = RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram());
    InventoryFacts {
        distribution_id: None,
        kernel_release: System::kernel_version()
            .ok()
            .filter(|release| report::valid_kernel_release(release)),
        memory_total_bytes: System::new_with_specifics(refresh)
            .ok()
            .map(|system| system.total_memory())
            .filter(|&total| total > 0),
    }
}
