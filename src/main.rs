mod features;

use std::io::{self, Read};

use clap::{Parser, Subcommand};
use features::inventory;
use xfetch_layer_api::{
    LayerCommand, LayerDescription, LayerOperation, LayerRequest, LayerResponse,
    parse_layer_request, write_layer_description, write_layer_response,
};

const MAX_REQUEST_BYTES: u64 = 128 * 1024;
const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

#[derive(Parser)]
#[command(name = "xfetch security", about = DESCRIPTION, disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    feature: Feature,
}

#[derive(Subcommand)]
enum Feature {
    /// Collect, sign, verify or compare offline system reports.
    Inventory {
        #[command(subcommand)]
        action: Option<inventory::Action>,
    },
}

fn main() {
    if let Err(error) = run() {
        let response = failure(1, error);
        if write_layer_response(&response).is_err() {
            eprintln!("{}", response.stderr);
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), String> {
    let mut input = String::new();
    io::stdin()
        .take(MAX_REQUEST_BYTES + 1)
        .read_to_string(&mut input)
        .map_err(|error| format!("cannot read layer request: {error}"))?;
    if input.len() as u64 > MAX_REQUEST_BYTES {
        return Err("layer request exceeds 128 KiB".to_owned());
    }
    let request = parse_layer_request(&input)?;
    match request.operation {
        LayerOperation::Describe => write_layer_description(&describe()),
        LayerOperation::Command => write_layer_response(&command(&request)),
        LayerOperation::PreFetch | LayerOperation::PostRender => {
            write_layer_response(&LayerResponse::default())
        }
    }
}

fn command(request: &LayerRequest) -> LayerResponse {
    let argv = if request.argv.is_empty() {
        &["--help".to_string()][..]
    } else {
        &request.argv
    };
    let cli = match Cli::try_parse_from(
        std::iter::once("xfetch security").chain(argv.iter().map(String::as_str)),
    ) {
        Ok(cli) => cli,
        Err(error) if !error.use_stderr() => return LayerResponse::text(error.to_string()),
        Err(error) => return failure(2, error.to_string()),
    };
    let Feature::Inventory { action } = cli.feature;
    match inventory::run(
        action,
        request.env.get("XFETCH_VERSION").map(String::as_str),
    ) {
        Ok(output) => LayerResponse::text(output),
        Err(error) => failure(1, error),
    }
}

fn failure(exit_code: i32, stderr: String) -> LayerResponse {
    LayerResponse {
        exit_code,
        stderr,
        ..LayerResponse::default()
    }
}

fn describe() -> LayerDescription {
    let mut description = LayerDescription::new("security", env!("CARGO_PKG_VERSION"), DESCRIPTION);
    description.usage = "xfetch security <feature> [options]".to_string();
    description.commands = vec![LayerCommand {
        name: "security inventory".to_string(),
        description: "Collect, sign, verify or compare offline system reports".to_string(),
        usage: "xfetch security inventory [collect|schema|sign|verify|compare]".to_string(),
    }];
    description
}
