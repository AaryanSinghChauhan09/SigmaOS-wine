#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
use sigmaos_wine::{WineArch, WineManager, WinePrefix};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "sigmaos-wine", about = "SigmaOS Wine prefix manager")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add { name: String, path: PathBuf, #[arg(default_value="win64")] arch: String },
    List,
    Remove { name: String },
}

fn main() {
    let cli = Cli::parse();
    let mut mgr = WineManager::new();
    match cli.cmd {
        Commands::Add { name, path, arch } => {
            let wa = WineArch::from_str(&arch).expect("Invalid arch");
            mgr.add_prefix(WinePrefix::new(&name, path, wa)).expect("Failed");
            println!("Prefix '{}' added.", name);
        }
        Commands::List => {
            for p in mgr.list_prefixes() {
                println!("{}: {:?} ({})", p.name, p.arch, if p.enabled { "enabled" } else { "disabled" });
            }
        }
        Commands::Remove { name } => {
            mgr.remove_prefix(&name).expect("Not found");
            println!("Prefix '{}' removed.", name);
        }
    }
}
