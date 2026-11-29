//! 版本更新：归档 latest -> 具体版本目录，并新建 latest。

use std::fs;
use std::io::{self, Write};

use anyhow::{bail, Context, Result};
use semver::Version;

use crate::config;
use crate::version::VersionDir;

/// 将 `<tool>/latest` 归档为 `<tool>/<version>`，并新建一个空的 `latest`。
pub fn run(tool: &str, version: Option<String>) -> Result<()> {
    let cfg = config::load()?;
    let tool_dir = cfg.dir.join(tool);
    let latest_dir = tool_dir.join("latest");

    if !latest_dir.is_dir() {
        bail!("工具 {tool} 缺少 latest 目录");
    }

    let version = match version {
        Some(v) => v,
        None => prompt_version(tool)?,
    };
    let vd = parse_version_input(&version)?;
    let target_dir = tool_dir.join(vd.dir_name());

    if target_dir.exists() {
        bail!("目标版本目录已存在：{}", target_dir.display());
    }

    fs::rename(&latest_dir, &target_dir).with_context(|| {
        format!("归档 {} -> {} 失败", latest_dir.display(), target_dir.display())
    })?;

    // 新建 latest：复制 info.toml 与 install.sh，conf/soft/ 置空。
    fs::create_dir_all(latest_dir.join("conf"))
        .with_context(|| format!("无法创建 {}", latest_dir.display()))?;
    fs::create_dir_all(latest_dir.join("soft"))
        .with_context(|| format!("无法创建 {}", latest_dir.display()))?;

    for f in ["info.toml", "install.sh"] {
        let src = target_dir.join(f);
        let dst = latest_dir.join(f);
        if src.is_file() {
            fs::copy(&src, &dst)
                .with_context(|| format!("复制 {} -> {} 失败", src.display(), dst.display()))?;
        }
    }

    println!("已归档 {} -> {}", latest_dir.display(), target_dir.display());
    println!("已新建 {}", latest_dir.display());
    Ok(())
}

/// 解析用户输入的版本号：接受 semver（`2.4.0`）或目录名（`2-4-0`）。
fn parse_version_input(s: &str) -> Result<VersionDir> {
    let s = s.trim();
    if s == "latest" {
        bail!("新版本号不能是 latest");
    }
    if let Ok(v) = Version::parse(s) {
        return Ok(VersionDir::Version(v));
    }
    VersionDir::parse(s).with_context(|| format!("非法版本号: {s}"))
}

fn prompt_version(tool: &str) -> Result<String> {
    print!("请输入 {tool} 的新版本号（如 1.0.0）: ");
    io::stdout().flush().context("刷新输出失败")?;
    let mut input = String::new();
    io::stdin().read_line(&mut input).context("读取输入失败")?;
    let s = input.trim().to_string();
    if s.is_empty() {
        bail!("未输入版本号");
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_dots() {
        assert_eq!(parse_version_input("2.4.0").unwrap().dir_name(), "2-4-0");
    }

    #[test]
    fn parse_version_dashes() {
        assert_eq!(parse_version_input("2-4-0").unwrap().dir_name(), "2-4-0");
    }

    #[test]
    fn parse_version_rejects_latest() {
        assert!(parse_version_input("latest").is_err());
    }

    #[test]
    fn parse_version_rejects_invalid() {
        assert!(parse_version_input("not-a-version").is_err());
    }
}
