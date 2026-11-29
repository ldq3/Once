//! 配置仓库下载：git clone/pull remote -> conf/。

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};

/// 将 `remote` 配置仓库拉取到 `conf_dir`。
/// 已有 `.git` 则 `git pull`，否则 clone 到临时目录后原子替换为 `conf_dir`。
pub fn pull_config(remote: &str, conf_dir: &Path) -> Result<()> {
    if conf_dir.join(".git").is_dir() {
        return git(&["pull"], conf_dir, "git pull");
    }

    let parent = conf_dir.parent().context("conf 目录缺少父目录")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("无法创建目录 {}", parent.display()))?;

    let tmp = parent.join(format!(".conf-clone-{}", std::process::id()));
    if tmp.exists() {
        fs::remove_dir_all(&tmp).with_context(|| format!("清理临时目录 {} 失败", tmp.display()))?;
    }

    let status = Command::new("git")
        .args(["clone", "--depth", "1", remote])
        .arg(&tmp)
        .status()
        .with_context(|| format!("执行 git clone {remote} 失败"))?;
    if !status.success() {
        bail!("git clone 失败（退出码 {:?}）", status.code());
    }

    if conf_dir.exists() {
        fs::remove_dir_all(conf_dir).with_context(|| format!("移除旧 conf {} 失败", conf_dir.display()))?;
    }
    fs::rename(&tmp, conf_dir).with_context(|| format!("重命名 conf 到 {} 失败", conf_dir.display()))?;
    Ok(())
}

fn git(args: &[&str], cwd: &Path, what: &str) -> Result<()> {
    let status = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .status()
        .with_context(|| format!("{what} 失败（{}）", cwd.display()))?;
    if !status.success() {
        bail!("{what} 失败（退出码 {:?}）", status.code());
    }
    Ok(())
}
