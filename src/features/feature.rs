use clap::{ArgMatches, Command};
use xfetch_layer_api::{LayerCommand, LayerRequest};

pub(crate) trait Feature: Sync {
    fn name(&self) -> &'static str;
    fn command(&self) -> Command;
    fn run(&self, matches: &ArgMatches, request: &LayerRequest) -> Result<String, String>;
    fn describe(&self) -> LayerCommand;
}
