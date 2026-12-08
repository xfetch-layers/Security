mod platform;
mod report;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser};
use xfetch_layer_api::{LayerCommand, LayerRequest};

use super::feature::Feature;

#[derive(clap::Args)]
pub(crate) struct Args {
    /// File or directory to inspect.
    #[arg(value_name = "FILE")]
    pub(crate) path: PathBuf,

    /// Print JSON instead of a human-readable report.
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Parser)]
#[command(
    name = "metadata",
    about = "Show metadata for a file or directory",
    disable_help_subcommand = true
)]
struct MetadataCli {
    #[command(flatten)]
    args: Args,
}

pub(crate) struct MetadataFeature;

pub(crate) static FEATURE: MetadataFeature = MetadataFeature;

impl Feature for MetadataFeature {
    fn name(&self) -> &'static str {
        "metadata"
    }

    fn command(&self) -> clap::Command {
        MetadataCli::command()
    }

    fn run(&self, matches: &ArgMatches, request: &LayerRequest) -> Result<String, String> {
        let cli = MetadataCli::from_arg_matches(matches)
            .map_err(|error| format!("invalid metadata arguments: {error}"))?;
        execute(cli.args, request.cwd.as_deref())
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "security metadata".to_string(),
            description: "Show metadata for a file or directory".to_string(),
            usage: "xfetch security metadata <FILE> [--json]".to_string(),
        }
    }
}

pub(crate) fn execute(args: Args, cwd: Option<&str>) -> Result<String, String> {
    let path = resolve_path(&args.path, cwd);
    let report = report::inspect(&path)?;
    if args.json {
        serde_json::to_string_pretty(&report)
            .map(|json| format!("{json}\n"))
            .map_err(|error| format!("cannot serialize metadata: {error}"))
    } else {
        Ok(report::to_human(&report))
    }
}

fn resolve_path(path: &Path, cwd: Option<&str>) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    let base = cwd
        .filter(|cwd| !cwd.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(path)
}
