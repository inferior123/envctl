use crate::shell::get_shell;
use clap::{Parser, Subcommand};
use std::path::Path;

const VERSION: &str = "0.0.1";
#[cfg(debug_assertions)]
const ENVCTL_CFG_PATH: &str = "./target/debug/envctl.toml";

#[cfg(not(debug_assertions))]
const ENVCTL_CFG_PATH: &str = "~/.envctl/envctl.toml";

#[derive(Parser)]
#[command(name = "envctl")]
#[command(version = VERSION)]
#[command(about = "a self made env path manager")]
struct Args {
    #[command(subcommand)]
    command: Commands,

    #[arg(long, short, default_value = ".")]
    path: String,
}

#[derive(Subcommand)]
enum Commands {
    // add a new env path
    Add {
        name: String,
        version: String,
    },
    Init {},
    List {
        spec_name: Option<String>,
    },
    Version {},
    Use {
        tool: Option<String>,
        version: Option<String>,
    },
    Set {
        setfile_path: String,
    },
    Mkset {},
    Update {},
}

pub fn envctl_main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match &args.command {
        Commands::Add { name, version } => {
            return envctl_command_add(name, version, args.path);
        }
        Commands::Init {} => {
            return envctl_command_init();
        }
        Commands::Version {} => {
            println!("version: {}", VERSION);
            return Ok(());
        }
        Commands::List { spec_name } => {
            return envctl_command_list(spec_name);
        }
        _ => {
            return Err("not implement error in envctl_main".into());
        }
    }
}

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolEntry {
    pub versions: HashMap<String, String>,
    pub default_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvCtlConfig {
    pub version: String,
    pub tools: HashMap<String, ToolEntry>, // 这个会自动处理
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metadata {
    pub pubcreated_at: String,
    pub last_updated: String,
}

impl Default for ToolEntry {
    fn default() -> Self {
        Self {
            versions: HashMap::new(),
            default_version: None,
        }
    }
}

impl Default for EnvCtlConfig {
    fn default() -> Self {
        Self {
            version: VERSION.to_string(),
            tools: HashMap::new(),
            metadata: Some(Metadata {
                pubcreated_at: chrono::Utc::now().to_rfc3339(),
                last_updated: chrono::Utc::now().to_rfc3339(),
            }),
        }
    }
}

impl EnvCtlConfig {
    fn config_path() -> Result<String, Box<dyn std::error::Error>> {
        let envctl_cfg_path = Path::new(&ENVCTL_CFG_PATH);
        return Ok(envctl_cfg_path.to_string_lossy().to_string());
    }

    pub fn config_init(allow_recreate: bool) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::config_path()?;
        let config_file = Path::new(&config_path);
        if (!config_file.exists()) || allow_recreate {
            if let Some(parent) = config_file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::File::create_new(config_file)?;
            let config_default = EnvCtlConfig::default();
            let default_content = toml::to_string_pretty(&config_default)?;
            std::fs::write(config_file, &default_content)?;
        } else {
            println!("the cfg file has already exists");
        }

        return Ok(());
    }

    fn update_metadata(&mut self) {
        if let Some(data) = &mut self.metadata {
            data.last_updated = chrono::Utc::now().to_rfc3339();
        } else {
            // 创建新的 metadata
            self.metadata = Some(Metadata {
                pubcreated_at: chrono::Utc::now().to_rfc3339(),
                last_updated: chrono::Utc::now().to_rfc3339(),
            });
        }
    }

    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = Self::config_path()?;
        let config_file = Path::new(&config_path);
        if !config_file.exists() {
            return Err(
                format!("No found config file {:?}, consider use init", config_path).into(),
            );
        }
        let content = fs::read_to_string(&config_file)?;
        let config: EnvCtlConfig = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::config_path()?;
        self.update_metadata();
        let toml_content = toml::to_string_pretty(self)?;
        let config_file = Path::new(&config_path);
        fs::write(&config_file, toml_content)?;
        Ok(())
    }

    pub fn add(
        &mut self,
        name: &str,
        version: &str,
        toolpath: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let toolentry = self
            .tools
            .entry(name.to_string())
            .or_insert_with(ToolEntry::default);
        toolentry
            .versions
            .insert(version.to_string(), toolpath.to_string());

        if toolentry.default_version.is_none() {
            // the tool entry is new
            toolentry.default_version = Some(version.to_string());
        }

        return Ok(());
    }
}

fn envctl_command_init() -> Result<(), Box<dyn std::error::Error>> {
    EnvCtlConfig::config_init(false)
}

fn envctl_command_add(
    name: &str,
    version: &str,
    add_path: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let add_abs_path = match get_abs_path(Some(add_path)) {
        Some(path) => path,
        _ => return Err("failed to parse path".into()),
    };
    println!(
        "get a add argument, path is {:?}, verison is {:?}",
        add_abs_path, version
    );
    let mut cfg = match EnvCtlConfig::load() {
        Ok(cfg) => cfg,
        Err(e) => {
            return Err(e);
        }
    };

    cfg.add(name, version, &add_abs_path)?;
    cfg.save()?;

    return Ok(());
}

fn envctl_command_list(spec_name_opt: &Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = EnvCtlConfig::load()?;

    if cfg.tools.is_empty() {
        println!("no tools in configture");
        return Ok(());
    }

    if let Some(spec_name) = spec_name_opt {
        if let Some(target_tool) = cfg.tools.get(spec_name) {
            println!(
                "Tool: {}, Default version: {}",
                spec_name,
                target_tool.default_version.as_deref().unwrap_or("Not set")
            );
            println!("  Available versions:");
            for (version, path) in &target_tool.versions {
                println!("    {} -> {}", version, path);
            }
        } else {
            println!("the tool {} is not configured", spec_name);
        }
    } else {
        for (name, tool_entry) in &cfg.tools {
            println!("Tool: {}", name);
            println!(
                "  Default version: {}",
                tool_entry.default_version.as_deref().unwrap_or("Not set")
            );
            println!("  Available versions:");

            for (version, path) in &tool_entry.versions {
                println!("    {} -> {}", version, path);
            }
            println!();
        }
    }

    return Ok(());
}

fn get_abs_path(rel_path: Option<String>) -> Option<String> {
    let path = match rel_path {
        Some(dir) => {
            if dir.is_empty() {
                return None;
            } else {
                dir
            }
        }
        _ => {
            return None;
        }
    };

    let abs_path = std::fs::canonicalize(path).ok()?;
    return Some(abs_path.as_os_str().to_string_lossy().to_string());
}
