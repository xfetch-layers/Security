mod compare;
#[cfg(target_os = "linux")]
mod linux;
mod openssh;
mod report;
mod schema;
mod signed;

use std::path::PathBuf;

use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use xfetch_layer_api::{LayerCommand, LayerRequest};

use super::feature::Feature;

#[derive(Subcommand)]
pub(crate) enum Action {
    /// Collect a report tied to an operator-assigned asset ID.
    Collect {
        /// Opaque identifier assigned by the inventory operator.
        #[arg(long)]
        asset_id: String,
    },
    /// Print the JSON Schema for reports.
    Schema {
        #[arg(long, value_enum, default_value = "1")]
        version: SchemaVersion,
    },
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

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum SchemaVersion {
    #[value(name = "1")]
    V1,
    #[value(name = "2")]
    V2,
}

#[derive(clap::Args)]
pub(crate) struct Signer {
    #[arg(long)]
    allowed_signers: PathBuf,
    #[arg(long)]
    identity: String,
    /// Optional OpenSSH key revocation list or list of revoked public keys.
    #[arg(long, value_name = "FILE")]
    revoked_keys: Option<PathBuf>,
    /// Require a signed report for the expected asset.
    #[arg(long)]
    asset_id: Option<String>,
    /// Require a signed collection time no older than this many seconds.
    #[arg(long, requires = "asset_id", value_parser = clap::value_parser!(u64).range(1..))]
    max_age_secs: Option<u64>,
}

struct InventoryFacts {
    distribution_id: Option<String>,
    kernel_release: Option<String>,
    memory_total_bytes: Option<u64>,
}

#[derive(Parser)]
#[command(
    name = "inventory",
    about = "Collect, sign, verify or compare offline system reports",
    disable_help_subcommand = true
)]
struct InventoryCli {
    #[command(subcommand)]
    action: Option<Action>,
}

pub(crate) struct InventoryFeature;

pub(crate) static FEATURE: InventoryFeature = InventoryFeature;

impl Feature for InventoryFeature {
    fn name(&self) -> &'static str {
        "inventory"
    }

    fn command(&self) -> clap::Command {
        InventoryCli::command()
    }

    fn run(&self, matches: &ArgMatches, request: &LayerRequest) -> Result<String, String> {
        let cli = InventoryCli::from_arg_matches(matches)
            .map_err(|error| format!("invalid inventory arguments: {error}"))?;
        execute(
            cli.action,
            request.env.get("XFETCH_VERSION").map(String::as_str),
        )
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "security inventory".to_string(),
            description: "Collect, sign, verify or compare offline system reports".to_string(),
            usage: "xfetch security inventory [collect|schema|sign|verify|compare]".to_string(),
        }
    }
}

pub(crate) fn execute(
    action: Option<Action>,
    host_version: Option<&str>,
) -> Result<String, String> {
    match action {
        None => collect(host_version, None),
        Some(Action::Collect { asset_id }) => collect(host_version, Some(asset_id)),
        Some(Action::Schema { version }) => json_output(&schema::schema(version)),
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
fn collect(host_version: Option<&str>, asset_id: Option<String>) -> Result<String, String> {
    let version = host_version
        .filter(|version| !version.is_empty())
        .ok_or("missing XFETCH_VERSION in the layer request")?;
    let mut report = report::Inventory::from_facts(collect_facts(), version.to_owned());
    if let Some(asset_id) = asset_id {
        report.schema_version = report::ASSET_SCHEMA_VERSION;
        report.asset_id = Some(asset_id);
        report.collected_at_unix_secs = Some(report::unix_time()?);
    }
    let output = json_output(&report)?;
    report::parse_report(output.as_bytes())?;
    Ok(output)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn collect(_host_version: Option<&str>, _asset_id: Option<String>) -> Result<String, String> {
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
