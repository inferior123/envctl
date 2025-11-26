use super::shell::Shell;
use std::env;
use std::path::PathBuf;

pub struct BashShell {
    config_path: PathBuf,
}

#[cfg(debug_assertions)]
const BASH_CFG_PATH: &str = "./target/debug/.bashrc";

#[cfg(not(debug_assertions))]
const BASH_CFG_PATH: &str = ".bashrc";

impl Shell for BashShell {
    fn new() -> Self {
        let config_path = if cfg!(debug_assertions) {
            std::env::current_dir()
                .map(|cwd| cwd.join(BASH_CFG_PATH))
                .unwrap_or_else(|_| PathBuf::from(BASH_CFG_PATH))
        } else {
            let home = env::var("HOME").unwrap_or_else(|_| "~".to_string());
            PathBuf::from(home).join(BASH_CFG_PATH)
        };

        BashShell { config_path }
    }

    fn read_config(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(std::fs::read_to_string(&self.config_path)?)
    }

    fn write_config(&self, content: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(std::fs::write(&self.config_path, content)?)
    }

    fn append_config(&self, line: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut content = self.read_config()?;
        if !content.ends_with('\n') {
            content.push('\n');
        }
        content.push_str(line);
        content.push('\n');
        self.write_config(&content)
    }

    fn name(&self) -> &str {
        "bash"
    }

    fn config_file(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(self.config_path.to_string_lossy().to_string())
    }

    fn set_env(&self, key: &str, value: &str) -> Result<String, Box<dyn std::error::Error>> {
        let line = format!("export {}={}", key, value);
        self.append_config(&line)?;
        Ok(format!("Set {}={}", key, value))
    }

    fn unset_env(&self, key: &str) -> Result<String, Box<dyn std::error::Error>> {
        let content = self.read_config()?;
        let target_prefix = format!("export {}=", key);
        let mut removed = false;
        let filtered: Vec<&str> = content
            .lines()
            .filter(|line| {
                let should_remove = line.trim_start().starts_with(&target_prefix);
                if should_remove {
                    removed = true;
                }
                !should_remove
            })
            .collect();

        if !removed {
            return Ok(format!("{} not found in config", key));
        }

        self.write_config(&filtered.join("\n"))?;
        Ok(format!("Unset {}", key))
    }

    fn add_to_path(&self, path: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.append_config(&format!("export PATH=\"$PATH:{}\"", path))?;
        Ok(format!("Added {} to PATH", path))
    }

    fn remove_from_path(&self, path: &str) -> Result<String, Box<dyn std::error::Error>> {
        let content = self.read_config()?;
        let mut changed = false;
        let new_lines: Vec<String> = content
            .lines()
            .map(|line| {
                let trimmed = line.trim_start();
                if trimmed.starts_with("export PATH=") && trimmed.contains(path) {
                    let leading_ws_len = line.len() - trimmed.len();
                    let leading_ws = &line[..leading_ws_len];
                    let rhs = trimmed
                        .split_once('=')
                        .map(|(_, value)| value.trim())
                        .unwrap_or("");

                    let (quote_char, inner_value) =
                        if rhs.starts_with('"') && rhs.ends_with('"') && rhs.len() >= 2 {
                            (Some('"'), &rhs[1..rhs.len() - 1])
                        } else if rhs.starts_with('\'') && rhs.ends_with('\'') && rhs.len() >= 2 {
                            (Some('\''), &rhs[1..rhs.len() - 1])
                        } else {
                            (None, rhs)
                        };

                    let inner_owned = inner_value.to_string();
                    let mut segments: Vec<&str> = inner_owned.split(':').collect();
                    let original_len = segments.len();
                    segments.retain(|segment| *segment != path);

                    if segments.len() != original_len {
                        changed = true;
                        let rebuilt_value = segments.join(":");
                        let quoted_value = if let Some(q) = quote_char {
                            format!("{q}{rebuilt_value}{q}")
                        } else {
                            rebuilt_value
                        };
                        return format!("{leading_ws}export PATH={quoted_value}");
                    }
                }
                line.to_string()
            })
            .collect();

        if !changed {
            return Ok(format!("{} not found in PATH", path));
        }

        let new_content = new_lines.join("\n");
        self.write_config(&new_content)?;
        Ok(format!("Removed {} from PATH", path))
    }

    fn get_env(&self, key: &str) -> Result<String, Box<dyn std::error::Error>> {
        Ok(std::env::var(key)?)
    }

    fn is_available(&self) -> bool {
        true // bash 通常可用
    }
}
