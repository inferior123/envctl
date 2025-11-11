use clap::{Parser, Subcommand};
use std::path::Path;

const VERSION: &str = "0.0.1";
const ENVCTL_CFG_PATH: &str = "~/.envctl/envctl.cfg";

#[derive(Parser)]
#[command(name = "envctl")]
#[command(version = VERSION)]
#[command(about = "a self made env path manager")]
struct Args {
    #[command(subcommand)]
    command: Commands,

    #[arg(long, short, default_value=".")]
    path: String
}

#[derive(Subcommand)]
enum Commands {
    // add a new env path
    Add { name: String, version: String },
    Init {},
    List {},
    Version {},
}

pub fn envctl_main() -> Result<() , Box<dyn std::error::Error>> {
    let args = Args::parse();

    match &args.command {
        Commands::Add {name, version} => {
            return envctl_command_add(name, version, args.path);
        },
        Commands::Init {} => {
            if !Path::new(ENVCTL_CFG_PATH).exists() {
                std::fs::create_dir(ENVCTL_CFG_PATH)?;
            } else {
                println!("the cfg file has already exists");
            }
        },
        Commands::Version {} => {
            println!("envctl version {:?}", VERSION);
            return Ok(());
        },
        Commands::List {} => {
            println!("envctl list command");
        }
    };

    return Ok(());
}

fn envctl_command_add(name: &str, version: &str, add_path:String) -> Result<(), Box<dyn std::error::Error>> {
    println!("get a add argument, name is {:?}, verison is {:?}", name, version);
    let add_abs_path = get_abs_path(Some(add_path));
    println!("the execute file at {:?}", add_abs_path);
    return Ok(());
}

fn list_env_path() -> Result<(), Box<dyn std::error::Error>> {
    return Ok(())
}

fn get_abs_path(rel_path: Option<String>) -> Option<String> {
    let path = match rel_path {
        Some(dir) => {
            if dir.is_empty() {
                return None;                   
            } else {
                dir
            }
        },
         _ => {
            return None;
        }
    };

    let abs_path = std::fs::canonicalize(path).ok()?;
    return Some(abs_path.as_os_str().to_string_lossy().to_string());
}