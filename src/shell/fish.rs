use super::shell::Shell;
use std::path::PathBuf;

pub struct FishShell {
    _config_path: PathBuf,
}

impl Shell for FishShell {
    fn new() -> Self {
        FishShell {
            _config_path: PathBuf::from("~/.config/fish/config.fish"),
        }
    }

    fn read_config(&self) -> Result<String, Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn write_config(&self, _content: &str) -> Result<(), Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn append_config(&self, _content: &str) -> Result<(), Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn name(&self) -> &str {
        "fish"
    }

    fn config_file(&self) -> Result<String, Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn set_env(&self, _key: &str, _value: &str) -> Result<String, Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn unset_env(&self, _key: &str) -> Result<String, Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn add_to_path(&self, _path: &str) -> Result<String, Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn remove_from_path(&self, _path: &str) -> Result<String, Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn get_env(&self, _key: &str) -> Result<String, Box<dyn std::error::Error>> {
        Err("Not implemented".into())
    }

    fn is_available(&self) -> bool {
        false // 或者 true，取决于你的需求
    }
}
