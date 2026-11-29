//! `[path]` 配置同步：把 `conf/` 下的配置 link/copy 到目标绝对路径，并按路径模式识别平台。

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::config;
use crate::info::{Info, PathTarget};
use crate::resolve;
use crate::version::VersionDir;
use crate::{detect_platform, Platform};

#[derive(Clone, Copy, PartialEq)]
enum SyncType {
    Link,
    Copy,
}

/// 仅重新同步 `[path]` 配置。
pub fn run(programs: &[String]) -> Result<()> {
    let cfg = config::load()?;
    let tools = cfg.active_tools(programs);
    if tools.is_empty() {
        bail!("没有要同步的工具");
    }

    for tool in &tools {
        let order = resolve::resolve(&cfg.dir, tool.name(), tool.version(), &mut |t| resolve::confirm_stdin(t))?;
        for r in &order {
            sync_one(&cfg.dir, &r.name, &r.version_dir)?;
        }
    }
    Ok(())
}

/// 同步单个工具某个版本目录的 `[path]` 配置。
pub fn sync_one(root: &Path, name: &str, version_dir: &VersionDir) -> Result<()> {
    let dir = root.join(name).join(version_dir.dir_name());
    let info = Info::load_optional(&dir.join("info.toml"))?;

    for (conf_name, target) in &info.path {
        let source = dir.join("conf").join(conf_name);
        for (path, ty) in flatten_targets(target) {
            if detect_platform(&path) != Platform::current() {
                continue;
            }
            let dest = expand_path(&path)?;
            if !source.exists() {
                println!("配置源 {} 不存在，跳过", source.display());
                continue;
            }
            match ty {
                SyncType::Link => link_config(&source, &dest)?,
                SyncType::Copy => copy_config(&source, &dest)?,
            }
        }
    }
    Ok(())
}

/// 把 PathTarget 展平为「目标路径 + 同步方式」列表。
fn flatten_targets(t: &PathTarget) -> Vec<(String, SyncType)> {
    match t {
        PathTarget::Str(p) => vec![(p.clone(), SyncType::Link)],
        PathTarget::Table(t) => {
            let ty = if t.r#type.as_deref() == Some("copy") {
                SyncType::Copy
            } else {
                SyncType::Link
            };
            vec![(t.path.clone(), ty)]
        }
        PathTarget::Array(v) => v.iter().flat_map(flatten_targets).collect(),
    }
}

fn expand_path(p: &str) -> Result<PathBuf> {
    let p = crate::replace_home(PathBuf::from(p))?;
    crate::parse_env(p)
}

fn link_config(source: &Path, dest: &Path) -> Result<()> {
    if dest.exists() {
        println!("{} 已存在，跳过", dest.display());
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).with_context(|| format!("无法创建目录 {}", parent.display()))?;
    }
    create_symlink(source, dest)?;
    println!("链接 {} -> {}", dest.display(), source.display());
    Ok(())
}

fn copy_config(source: &Path, dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).with_context(|| format!("无法创建目录 {}", parent.display()))?;
    }
    if source.is_dir() {
        copy_dir_recursive(source, dest)?;
    } else {
        fs::copy(source, dest)
            .with_context(|| format!("复制 {} -> {} 失败", source.display(), dest.display()))?;
    }
    println!("复制 {} -> {}", source.display(), dest.display());
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst).with_context(|| format!("无法创建目录 {}", dst.display()))?;
    for entry in fs::read_dir(src).with_context(|| format!("无法读取 {}", src.display()))? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)
                .with_context(|| format!("复制 {} -> {} 失败", src_path.display(), dst_path.display()))?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn create_symlink(original: &Path, link: &Path) -> Result<()> {
    std::os::unix::fs::symlink(original, link)
        .with_context(|| format!("创建符号链接 {} -> {} 失败", link.display(), original.display()))
}

#[cfg(windows)]
fn create_symlink(original: &Path, link: &Path) -> Result<()> {
    use std::os::windows::fs as os_fs;

    let metadata = fs::metadata(original)
        .with_context(|| format!("无法获取 {} 的元数据", original.display()))?;

    let result = if metadata.is_dir() {
        os_fs::symlink_dir(original, link)
    } else {
        os_fs::symlink_file(original, link)
    };

    result.with_context(|| {
        format!(
            "创建符号链接 {} -> {} 失败（Windows 需要管理员权限或开发者模式）",
            link.display(),
            original.display()
        )
    })
}
