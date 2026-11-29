//! 激活安装：依赖解析、下载配置、install.sh、同步。

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::config;
use crate::download;
use crate::info::Info;
use crate::resolve;
use crate::sync;
use crate::version::VersionDir;

const INFO_TEMPLATE: &str = r#"dependence = []
remote = "https://github.com/"
bin_dir = []

[conf]
"#;

const INSTALL_TEMPLATE: &str = "#!/bin/sh\nset -e\n# 在此将工具安装到 soft/ 目录\n";

const UNINSTALL_TEMPLATE: &str = "#!/bin/sh\nset -e\n# 在此卸载工具（清理 soft/ 下的安装内容）\n";

/// 激活安装：解析依赖并逐项「拉配置 + 跑 install.sh + 同步」。
pub fn run(programs: &[String]) -> Result<()> {
    let cfg = config::load()?;
    let tools = cfg.active_tools(programs);
    if tools.is_empty() {
        bail!("没有要安装的工具：请传入工具名或在 once.toml 中配置 tools");
    }

    for tool in &tools {
        let order = resolve::resolve(&cfg.dir, tool.name(), tool.version(), &mut |t| resolve::confirm_stdin(t))?;
        for r in &order {
            install_one(&cfg.dir, &r.name, &r.version_dir)?;
        }
    }
    Ok(())
}

/// 安装单个工具的某个版本目录：拉配置 + 跑 install.sh + 同步 [conf]。
fn install_one(root: &Path, name: &str, version_dir: &VersionDir) -> Result<()> {
    let dir = root.join(name).join(version_dir.dir_name());
    let info = Info::load_optional(&dir.join("info.toml"))?;

    // 1. 下载配置到 conf/
    if let Some(remote) = &info.remote {
        if !remote.is_empty() {
            let conf = dir.join("conf");
            println!("拉取 {name} 的配置：{remote} -> {}", conf.display());
            download::pull_config(remote, &conf)?;
        }
    }

    // 2. 运行 install.sh（把工具装进 soft/）
    fs::create_dir_all(dir.join("soft"))
        .with_context(|| format!("无法创建 soft 目录 {}", dir.join("soft").display()))?;

    let install_sh = dir.join("install.sh");
    if install_sh.is_file() {
        println!("运行安装脚本：{}", install_sh.display());
        let status = Command::new("sh")
            .arg(&install_sh)
            .current_dir(&dir)
            .status()
            .with_context(|| format!("执行 {} 失败", install_sh.display()))?;
        if !status.success() {
            bail!("安装脚本失败（退出码 {:?}）", status.code());
        }
    } else {
        println!("{name} 没有 install.sh，跳过安装");
    }

    // 3. 同步 [conf] 配置
    sync::sync_one(root, name, version_dir)?;

    Ok(())
}

/// 脚手架：创建 `<tool>/latest/` 及 info.toml、install.sh、uninstall.sh 模板。
pub fn new(tool: &str) -> Result<()> {
    let cfg = config::load()?;
    let dir = cfg.dir.join(tool).join("latest");

    fs::create_dir_all(dir.join("conf")).with_context(|| format!("无法创建 {}", dir.display()))?;
    fs::create_dir_all(dir.join("soft")).with_context(|| format!("无法创建 {}", dir.display()))?;
    fs::write(dir.join("info.toml"), INFO_TEMPLATE)
        .with_context(|| format!("无法写入 {}", dir.join("info.toml").display()))?;
    fs::write(dir.join("install.sh"), INSTALL_TEMPLATE)
        .with_context(|| format!("无法写入 {}", dir.join("install.sh").display()))?;
    fs::write(dir.join("uninstall.sh"), UNINSTALL_TEMPLATE)
        .with_context(|| format!("无法写入 {}", dir.join("uninstall.sh").display()))?;

    println!("已创建 {}", dir.display());
    Ok(())
}
