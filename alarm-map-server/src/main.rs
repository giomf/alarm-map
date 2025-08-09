mod data;
use clap::Parser;
use std::path::PathBuf;

use crate::data::read_excel;

#[derive(Parser)]
#[command(name = "alarm-map-server")]
#[command(version = "0.1.0")]
#[command(about = "Serves alarm markers to show on a leaflet map")]
struct Cli {
    /// Path to the data file
    #[arg(long)]
    data: PathBuf,
}

fn main() {
    let cli = Cli::parse();
    let df = read_excel(&cli.data);
    dbg!(df);
}
