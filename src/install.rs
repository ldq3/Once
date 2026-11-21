use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

use crate::get_root_path;

/// once.toml 中 [<os>.install] 段
#[derive(Deserialize)]
struct InstallConfig {
    package: String,
    #[serde(default)]
    dependencies: Vec<String>,
}

/// once.toml 顶层结构（本模块只关心 install 段）
#[derive(Deserialize, Default)]
#[allow(dead_code)]
struct OnceToml {
    #[serde(default)]
    windows: OsSection,
    #[serde(default)]
    linux: OsSection,
}

#[derive(Deserialize, Default)]
struct OsSection {
    #[serde(default)]
    install: Option<InstallConfig>,
}

/// 读取某程序的安装配置（package + dependencies），未配置时返回 None。
fn load_install_config(root: &Path, program: &str) -> Result<Option<InstallConfig>> {
    let mut path = root.to_path_buf();
    path.push(program);
    path.push("once.toml");

    let contents = fs::read_to_string(&path)
        .with_context(|| format!("无法读取 {}", path.display()))?;

    #[cfg(target_os = "windows")]
    let contents = contents.replace("\r\n", "\n");

    let value: OnceToml = toml::from_str(&contents)
        .with_context(|| format!("解析 {} 失败", path.display()))?;

    #[cfg(target_os = "windows")]
    let install = value.windows.install;

    #[cfg(target_os = "linux")]
    let install = value.linux.install;

    Ok(install)
}

/// 依赖解析（纯函数）：对 root 做 DFS 拓扑排序，返回「被依赖者在前」的安装顺序。
/// 检测到循环依赖时返回错误。
pub fn resolve_dependencies(
    root: &str,
    deps_map: &HashMap<String, Vec<String>>,
) -> Result<Vec<String>> {
    let mut state: HashMap<String, u8> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    dfs(root, deps_map, &mut state, &mut order)?;
    Ok(order)
}

fn dfs(
    node: &str,
    deps_map: &HashMap<String, Vec<String>>,
    state: &mut HashMap<String, u8>,
    order: &mut Vec<String>,
) -> Result<()> {
    match state.get(node).copied() {
        Some(1) => bail!("检测到循环依赖：{}", node),
        Some(2) => return Ok(()),
        _ => {}
    }

    state.insert(node.to_string(), 1);

    if let Some(deps) = deps_map.get(node) {
        for dep in deps {
            dfs(dep, deps_map, state, order)?;
        }
    }

    state.insert(node.to_string(), 2);
    order.push(node.to_string());
    Ok(())
}

/// 递归收集某程序及其全部依赖的「程序名 -> 依赖列表」映射。
fn build_deps_map(root: &Path, program: &str) -> Result<HashMap<String, Vec<String>>> {
    let mut map = HashMap::new();
    let mut stack = vec![program.to_string()];

    while let Some(current) = stack.pop() {
        if map.contains_key(&current) {
            continue;
        }

        let config = load_install_config(root, &current)?;
        let deps = config
            .as_ref()
            .map(|c| c.dependencies.clone())
            .unwrap_or_default();

        for dep in &deps {
            stack.push(dep.clone());
        }

        map.insert(current, deps);
    }

    Ok(map)
}

/// 下载并安装单个包。
fn download(package: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        let status = Command::new("winget")
            .args([
                "install",
                "--id",
                package,
                "--accept-package-agreements",
                "--accept-source-agreements",
            ])
            .status()
            .with_context(|| format!("执行 winget 安装 {} 失败", package))?;

        if !status.success() {
            bail!("winget 安装 {} 失败（退出码 {:?}）", package, status.code());
        }
    }

    #[cfg(target_os = "linux")]
    {
        let status = Command::new("sudo")
            .args(["apt", "install", "-y", package])
            .status()
            .with_context(|| format!("执行 apt 安装 {} 失败", package))?;

        if !status.success() {
            bail!("apt 安装 {} 失败（退出码 {:?}）", package, status.code());
        }
    }

    Ok(())
}

/// 更新单个包。
fn update_package(package: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        let status = Command::new("winget")
            .args([
                "upgrade",
                "--id",
                package,
                "--accept-package-agreements",
                "--accept-source-agreements",
            ])
            .status()
            .with_context(|| format!("执行 winget 更新 {} 失败", package))?;

        if !status.success() {
            bail!("winget 更新 {} 失败（退出码 {:?}）", package, status.code());
        }
    }

    #[cfg(target_os = "linux")]
    {
        let status = Command::new("sudo")
            .args(["apt", "upgrade", "-y", package])
            .status()
            .with_context(|| format!("执行 apt 更新 {} 失败", package))?;

        if !status.success() {
            bail!("apt 更新 {} 失败（退出码 {:?}）", package, status.code());
        }
    }

    Ok(())
}

/// once install：依赖解析 + 按序下载安装。
pub fn install(programs: &[String]) -> Result<()> {
    let root = get_root_path()?;

    for program in programs {
        let deps_map = build_deps_map(&root, program)?;
        let order = resolve_dependencies(program, &deps_map)?;

        println!("程序 {} 的安装顺序：{}", program, order.join(" -> "));

        for name in &order {
            let config = load_install_config(&root, name)?
                .with_context(|| format!("{} 未配置安装信息", name))?;
            println!("正在安装 {}（包：{}）", name, config.package);
            download(&config.package)?;
        }
    }

    Ok(())
}

/// once update：更新已安装程序。
pub fn update(programs: &[String]) -> Result<()> {
    let root = get_root_path()?;

    for program in programs {
        let config = load_install_config(&root, program)?
            .with_context(|| format!("{} 未配置安装信息", program))?;
        println!("正在更新 {}（包：{}）", program, config.package);
        update_package(&config.package)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deps(entries: &[(&str, &[&str])]) -> HashMap<String, Vec<String>> {
        entries
            .iter()
            .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
            .collect()
    }

    fn to_strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn resolve_linear_dependencies() {
        // a -> b -> c
        let map = deps(&[("a", &["b"]), ("b", &["c"]), ("c", &[])]);
        let order = resolve_dependencies("a", &map).unwrap();
        assert_eq!(order, to_strings(&["c", "b", "a"]));
    }

    #[test]
    fn resolve_tree_dependencies() {
        // a -> b, c; b -> d
        let map = deps(&[("a", &["b", "c"]), ("b", &["d"]), ("c", &[]), ("d", &[])]);
        let order = resolve_dependencies("a", &map).unwrap();
        assert_eq!(order.last().unwrap(), "a");
        assert!(order.iter().position(|x| x == "d").unwrap() < order.iter().position(|x| x == "b").unwrap());
        assert!(order.iter().position(|x| x == "b").unwrap() < order.iter().position(|x| x == "a").unwrap());
        assert!(order.iter().position(|x| x == "c").unwrap() < order.iter().position(|x| x == "a").unwrap());
    }

    #[test]
    fn resolve_no_dependencies() {
        let map = deps(&[("a", &[])]);
        let order = resolve_dependencies("a", &map).unwrap();
        assert_eq!(order, to_strings(&["a"]));
    }

    #[test]
    fn resolve_detects_cycle() {
        // a -> b -> a
        let map = deps(&[("a", &["b"]), ("b", &["a"])]);
        let err = resolve_dependencies("a", &map).unwrap_err();
        assert!(err.to_string().contains("循环依赖"));
    }
}
