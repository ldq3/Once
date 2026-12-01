//! 输出 PATH 注入脚本（供 shell eval）：把各工具的 bin_dir 加入 PATH。

use std::collections::HashSet;
use std::path::Path;

use anyhow::{bail, Result};

use crate::config;
use crate::info::Info;
use crate::resolve;
use crate::version::VersionDir;

/// 输出当前激活工具的全部 bin_dir 注入 PATH 的脚本，供 shell eval 使用。
/// `paths` 为 true 时只输出冒号分隔的路径（供 shell 钩子拼接）。
pub fn run(shell: Option<&str>, paths: bool) -> Result<()> {
    let cfg = config::load()?;
    if cfg.tools.is_empty() {
        bail!("没有要加入 PATH 的工具：请在 once.toml 中配置 tools");
    }
    let shell = detect_shell(shell);
    // pwsh/powershell 使用 Windows 路径，不转成 MSYS 的 /c/ 形式
    let msys_path = crate::is_msys() && !is_pwsh(&shell);

    let mut dirs: Vec<String> = Vec::new();
    for tool in &cfg.tools {
        let order =
            resolve::resolve(&cfg.dir, tool.name(), tool.version(), &mut |t| resolve::confirm_stdin(t))?;
        for r in &order {
            collect_bin_dir(&cfg.dir, &r.name, &r.version_dir, &mut dirs, msys_path)?;
        }
    }

    // 去重（保持顺序）
    let mut seen: HashSet<String> = HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));

    if dirs.is_empty() {
        bail!("没有配置 bin_dir 的工具");
    }

    if paths {
        println!("{}", dirs.join(":"));
    } else {
        emit_path(&dirs, &shell);
    }
    Ok(())
}

/// 启用全部激活工具：把 bin_dir 加入 PATH，并把 `[env]` 变量导出。
pub fn enable(shell: Option<&str>) -> Result<()> {
    let cfg = config::load()?;
    if cfg.tools.is_empty() {
        bail!("没有要启用的工具：请在 once.toml 中配置 tools");
    }
    let shell = detect_shell(shell);
    // pwsh/powershell 使用 Windows 路径，不转成 MSYS 的 /c/ 形式
    let msys_path = crate::is_msys() && !is_pwsh(&shell);

    let mut dirs: Vec<String> = Vec::new();
    let mut envs: Vec<(String, String)> = Vec::new();
    for tool in &cfg.tools {
        let order =
            resolve::resolve(&cfg.dir, tool.name(), tool.version(), &mut |t| resolve::confirm_stdin(t))?;
        for r in &order {
            collect_bin_dir(&cfg.dir, &r.name, &r.version_dir, &mut dirs, msys_path)?;
            collect_env(&cfg.dir, &r.name, &r.version_dir, &mut envs)?;
        }
    }

    // 去重：路径按值，env 按 key（后者覆盖前者）
    let mut seen: HashSet<String> = HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    let mut seen_env: HashSet<String> = HashSet::new();
    envs.retain(|(k, _)| seen_env.insert(k.clone()));

    emit_enable(&dirs, &envs, &shell);
    Ok(())
}

fn collect_bin_dir(
    root: &Path,
    name: &str,
    version_dir: &VersionDir,
    dirs: &mut Vec<String>,
    msys_path: bool,
) -> Result<()> {
    let dir = root.join(name).join(version_dir.dir_name());
    let info = Info::load_optional(&dir.join("info.toml"))?;
    for bin_dir in &info.bin_dir {
        if !bin_dir.is_empty() {
            let abs = dir
                .join("soft")
                .join(bin_dir)
                .to_string_lossy()
                .replace('\\', "/");
            // 在 MSYS2/Cygwin 下转成 POSIX 风格路径（/c/...）；pwsh/powershell 保持 Windows 风格
            let abs = if msys_path { crate::to_msys_path(&abs) } else { abs };
            dirs.push(abs);
        }
    }
    Ok(())
}

fn collect_env(
    root: &Path,
    name: &str,
    version_dir: &VersionDir,
    envs: &mut Vec<(String, String)>,
) -> Result<()> {
    let dir = root.join(name).join(version_dir.dir_name());
    let info = Info::load_optional(&dir.join("info.toml"))?;
    let soft = dir.join("soft").to_string_lossy().replace('\\', "/");
    for (key, value) in &info.env {
        // 变量名自动转大写
        envs.push((key.to_uppercase(), value.replace("$SOFT", &soft)));
    }
    Ok(())
}

fn emit_path(dirs: &[String], shell: &str) {
    match shell {
        "fish" => {
            let quoted: Vec<String> = dirs.iter().map(|d| format!("'{}'", d)).collect();
            println!("set -gx PATH {} $PATH", quoted.join(" "));
        }
        "powershell" | "pwsh" => {
            println!("$env:PATH = \"{};$env:PATH\"", dirs.join(";"));
        }
        _ => {
            println!("export PATH=\"{}:$PATH\"", dirs.join(":"));
        }
    }
}

fn emit_enable(dirs: &[String], envs: &[(String, String)], shell: &str) {
    match shell {
        "fish" => {
            if !dirs.is_empty() {
                let quoted: Vec<String> = dirs.iter().map(|d| format!("'{}'", d)).collect();
                println!("set -gx PATH {} $PATH", quoted.join(" "));
            }
            for (k, v) in envs {
                println!("set -gx {k} '{}'", v);
            }
        }
        "powershell" | "pwsh" => {
            if !dirs.is_empty() {
                println!("$env:PATH = \"{};$env:PATH\"", dirs.join(";"));
            }
            for (k, v) in envs {
                println!("$env:{k} = \"{}\"", v);
            }
        }
        _ => {
            if !dirs.is_empty() {
                println!("export PATH=\"{}:$PATH\"", dirs.join(":"));
            }
            for (k, v) in envs {
                println!("export {k}=\"{}\"", v);
            }
        }
    }
}

fn detect_shell(shell: Option<&str>) -> String {
    if let Some(s) = shell {
        return s.to_lowercase();
    }
    if let Some(name) = std::env::var("SHELL")
        .ok()
        .and_then(|s| {
            Path::new(&s)
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
    {
        return name.to_lowercase();
    }
    // Windows PowerShell（powershell/pwsh）不设 SHELL，改用其特有变量识别
    if std::env::var("PSModulePath").is_ok() || std::env::var("PSHOME").is_ok() {
        return "pwsh".to_string();
    }
    "bash".to_string()
}

fn is_pwsh(shell: &str) -> bool {
    matches!(shell, "powershell" | "pwsh")
}
