// the abstract layer of the shell part
// Defined a unified interface for the shell section.

// shell_trait.rs
pub trait Shell {
    // 创建一个新的对象
    fn new() -> Self
    where
        Self: Sized;

    // 读取config的内容
    fn read_config(&self) -> Result<String, Box<dyn std::error::Error>>;

    // 写入config
    fn write_config(&self, content: &str) -> Result<(), Box<dyn std::error::Error>>;

    // 追加config
    fn append_config(&self, content: &str) -> Result<(), Box<dyn std::error::Error>>;

    /// 获取 shell 名称
    fn name(&self) -> &str;

    /// 获取 shell 配置文件路径
    fn config_file(&self) -> Result<String, Box<dyn std::error::Error>>;

    /// 设置环境变量
    fn set_env(&self, key: &str, value: &str) -> Result<String, Box<dyn std::error::Error>>;

    /// 取消设置环境变量
    fn unset_env(&self, key: &str) -> Result<String, Box<dyn std::error::Error>>;

    /// 添加到 PATH
    fn add_to_path(&self, path: &str) -> Result<String, Box<dyn std::error::Error>>;

    /// 从 PATH 移除
    fn remove_from_path(&self, path: &str) -> Result<String, Box<dyn std::error::Error>>;

    /// 获取当前的环境变量值
    fn get_env(&self, key: &str) -> Result<String, Box<dyn std::error::Error>>;

    /// 检查是否支持该 shell
    fn is_available(&self) -> bool;
}

pub fn get_shell() -> Result<Box<dyn Shell>, Box<dyn std::error::Error>> {
    use super::bash::BashShell;
    use super::fish::FishShell;

    let shell_name = match std::env::var("SHELL") {
        Ok(name) => name
            .rsplit('/')
            .next()
            .ok_or_else(|| format!("Invalid SHELL path envvar format {name}"))?
            .to_string(),
        Err(_) => {
            return Err("SHELL environment variable is not set".into());
        }
    };
    match shell_name.as_str() {
        "bash" => Ok(Box::new(BashShell::new())),
        // "zsh" => Ok(Box::new(ZshShell::new())),
        "fish" => Ok(Box::new(FishShell::new())),
        _ => Err(format!("Unsupported shell: {}", shell_name).into()),
    }
}
