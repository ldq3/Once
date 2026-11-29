//! 输出别名定义（供 shell eval）：把 `bin` 里的可执行文件映射为 shell alias。

use std::path::Path;

use anyhow::{bail, Result};

use crate::config;
use crate::info::Info;
use crate::resolve;
use crate::version::VersionDir;

/// 输出当前激活工具的全部别名定义，供 shell eval 使用。
pub fn run(shell: Option<&str>) -> Result<()> {
    let cfg = config::load()?;
    if cfg.tools.is_empty() {
        bail!("没有要生成别名的工具：请在 once.toml 中配置 tools");
    }
    let shell = detect_shell(shell);

    for tool in &cfg.tools {
        let order = resolve::resolve(&cfg.dir, tool.name(), tool.version(), &mut |t| resolve::confirm_stdin(t))?;
        for r in &order {
            emit_aliases(&cfg.dir, &r.name, &r.version_dir, &shell)?;
        }
    }
    Ok(())
}

fn emit_aliases(root: &Path, name: &str, version_dir: &VersionDir, shell: &str) -> Result<()> {
    let dir = root.join(name).join(version_dir.dir_name());
    let info = Info::load_optional(&dir.join("info.toml"))?;

    for bin in &info.bin {
        let normalized = bin.replace('\\', "/");
        let bin_name = match normalized.rsplit('/').next() {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => continue,
        };
        let abs = dir.join("soft").join(&normalized).to_string_lossy().replace('\\', "/");

        match shell {
            "fish" => println!("alias {bin_name} '{}'", abs),
            "powershell" | "pwsh" => println!("Set-Alias {bin_name} '{}'", abs),
            _ => println!("alias {bin_name}='{}'", abs),
        }
    }
    Ok(())
}

fn detect_shell(shell: Option<&str>) -> String {
    if let Some(s) = shell {
        return s.to_lowercase();
    }
    std::env::var("SHELL")
        .ok()
        .and_then(|s| {
            Path::new(&s)
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "bash".to_string())
        .to_lowercase()
}
