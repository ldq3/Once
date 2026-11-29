//! 版本化依赖解析：版本选择、依赖收集、拓扑排序、循环检测、latest 版本确认。

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use semver::Version;

use crate::info::Info;
use crate::version::{select_version, VersionDir, VersionSpec};

/// 一个已解析到具体版本目录的工具。
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub name: String,
    pub version_dir: VersionDir,
}

/// 列出管理目录中某工具的全部版本目录。
pub fn list_versions(root: &Path, tool: &str) -> Result<Vec<VersionDir>> {
    let dir = root.join(tool);
    let entries =
        fs::read_dir(&dir).with_context(|| format!("工具 {tool} 不存在（{}）", dir.display()))?;

    let mut out = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Ok(vd) = VersionDir::parse(&name) {
                out.push(vd);
            }
        }
    }
    Ok(out)
}

/// 解析单个工具 + 版本约束到具体版本目录。
///
/// `spec` 为 `None` 表示 `latest`。当约束未在具体版本目录中命中、但存在 `latest`
/// 目录时，调用 `confirm_latest` 确认 `latest` 的具体版本号以判断是否满足。
pub fn resolve_version(
    root: &Path,
    tool: &str,
    spec: Option<&str>,
    confirm_latest: &mut dyn FnMut(&str) -> Result<Version>,
) -> Result<VersionDir> {
    let cands = list_versions(root, tool)?;
    let spec = match spec {
        Some(s) => VersionSpec::parse(s)?,
        None => VersionSpec::Latest,
    };

    match &spec {
        VersionSpec::Latest => {
            if !cands.iter().any(|d| d.is_latest()) {
                bail!("工具 {tool} 缺少 latest 版本目录");
            }
            Ok(VersionDir::Latest)
        }
        VersionSpec::Req(_) => {
            if let Some(v) = select_version(&spec, &cands) {
                return Ok(v);
            }
            if cands.iter().any(|d| d.is_latest()) {
                let concrete = confirm_latest(tool)?;
                if spec.matches(&VersionDir::Version(concrete.clone())) {
                    Ok(VersionDir::Latest)
                } else {
                    bail!("工具 {tool} 的 latest（{concrete}）不满足版本约束");
                }
            } else {
                bail!("工具 {tool} 没有满足版本约束的版本目录");
            }
        }
    }
}

/// 解析 root 工具及其全部依赖，返回拓扑序（被依赖者在前）。
pub fn resolve(
    root: &Path,
    tool: &str,
    spec: Option<&str>,
    confirm_latest: &mut dyn FnMut(&str) -> Result<Version>,
) -> Result<Vec<Resolved>> {
    let mut resolved: HashMap<String, VersionDir> = HashMap::new();
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();

    collect(root, tool, spec, confirm_latest, &mut resolved, &mut graph)?;

    let order = topo_sort(tool, &graph)?;
    order
        .into_iter()
        .map(|name| {
            let version_dir = resolved
                .get(&name)
                .cloned()
                .with_context(|| format!("内部错误：{name} 缺少已解析版本"))?;
            Ok(Resolved { name, version_dir })
        })
        .collect()
}

fn collect(
    root: &Path,
    tool: &str,
    spec: Option<&str>,
    confirm_latest: &mut dyn FnMut(&str) -> Result<Version>,
    resolved: &mut HashMap<String, VersionDir>,
    graph: &mut HashMap<String, Vec<String>>,
) -> Result<()> {
    if graph.contains_key(tool) {
        return Ok(());
    }

    let version_dir = resolve_version(root, tool, spec, confirm_latest)?;
    resolved.insert(tool.to_string(), version_dir.clone());

    let info = Info::load_optional(&info_path(root, tool, &version_dir))?;
    let deps: Vec<String> = info.dependence.iter().map(|d| d.name.clone()).collect();
    graph.insert(tool.to_string(), deps);

    for dep in &info.dependence {
        collect(
            root,
            &dep.name,
            dep.version.as_deref(),
            confirm_latest,
            resolved,
            graph,
        )?;
    }
    Ok(())
}

fn info_path(root: &Path, tool: &str, vd: &VersionDir) -> PathBuf {
    root.join(tool).join(vd.dir_name()).join("info.toml")
}

/// 交互式确认 latest 的具体版本号（从 stdin 读取）。
pub fn confirm_stdin(tool: &str) -> Result<Version> {
    print!("工具 {tool} 使用 latest，请输入其具体版本号: ");
    io::stdout().flush().context("刷新输出失败")?;
    let mut input = String::new();
    io::stdin().read_line(&mut input).context("读取输入失败")?;
    Version::parse(input.trim()).with_context(|| "非法版本号")
}

/// 纯函数：对依赖图做 DFS 拓扑排序（被依赖者在前），检测循环依赖。
pub fn topo_sort(root: &str, graph: &HashMap<String, Vec<String>>) -> Result<Vec<String>> {
    let mut state: HashMap<String, u8> = HashMap::new();
    let mut order = Vec::new();
    dfs(root, graph, &mut state, &mut order)?;
    Ok(order)
}

fn dfs(
    node: &str,
    graph: &HashMap<String, Vec<String>>,
    state: &mut HashMap<String, u8>,
    order: &mut Vec<String>,
) -> Result<()> {
    match state.get(node).copied() {
        Some(1) => bail!("检测到循环依赖：{node}"),
        Some(2) => return Ok(()),
        _ => {}
    }
    state.insert(node.to_string(), 1);
    if let Some(deps) = graph.get(node) {
        for dep in deps {
            dfs(dep, graph, state, order)?;
        }
    }
    state.insert(node.to_string(), 2);
    order.push(node.to_string());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    struct TempRoot(PathBuf);
    impl TempRoot {
        fn new() -> Self {
            let mut p = std::env::temp_dir();
            p.push(format!(
                "once-resolve-test-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&p).unwrap();
            TempRoot(p)
        }
        fn path(&self) -> &Path {
            &self.0
        }
        fn add_version(&self, tool: &str, version_dir: &str, info: &str) {
            let dir = self.0.join(tool).join(version_dir);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("info.toml"), info).unwrap();
        }
    }
    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn no_confirm() -> impl FnMut(&str) -> Result<Version> {
        |_: &str| unreachable!("不应触发确认")
    }

    fn confirm(v: &str) -> impl FnMut(&str) -> Result<Version> {
        let v = v.to_string();
        move |_: &str| Ok(Version::parse(&v).unwrap())
    }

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
    fn topo_linear() {
        let g = deps(&[("a", &["b"]), ("b", &["c"]), ("c", &[])]);
        assert_eq!(topo_sort("a", &g).unwrap(), to_strings(&["c", "b", "a"]));
    }

    #[test]
    fn topo_tree() {
        let g = deps(&[("a", &["b", "c"]), ("b", &["d"]), ("c", &[]), ("d", &[])]);
        let o = topo_sort("a", &g).unwrap();
        assert_eq!(o.last().unwrap(), "a");
        assert!(o.iter().position(|x| x == "d").unwrap() < o.iter().position(|x| x == "b").unwrap());
        assert!(o.iter().position(|x| x == "b").unwrap() < o.iter().position(|x| x == "a").unwrap());
        assert!(o.iter().position(|x| x == "c").unwrap() < o.iter().position(|x| x == "a").unwrap());
    }

    #[test]
    fn topo_no_deps() {
        let g = deps(&[("a", &[])]);
        assert_eq!(topo_sort("a", &g).unwrap(), to_strings(&["a"]));
    }

    #[test]
    fn topo_cycle() {
        let g = deps(&[("a", &["b"]), ("b", &["a"])]);
        let err = topo_sort("a", &g).unwrap_err();
        assert!(err.to_string().contains("循环依赖"));
    }

    #[test]
    fn resolve_version_exact() {
        let t = TempRoot::new();
        t.add_version("git", "1-0-0", "");
        t.add_version("git", "2-0-0", "");
        let v = resolve_version(t.path(), "git", Some("1.0.0"), &mut no_confirm()).unwrap();
        assert_eq!(v.dir_name(), "1-0-0");
    }

    #[test]
    fn resolve_version_highest_range() {
        let t = TempRoot::new();
        t.add_version("git", "1-0-0", "");
        t.add_version("git", "2-0-0", "");
        let v = resolve_version(t.path(), "git", Some(">=1.0.0"), &mut no_confirm()).unwrap();
        assert_eq!(v.dir_name(), "2-0-0");
    }

    #[test]
    fn resolve_version_latest() {
        let t = TempRoot::new();
        t.add_version("git", "latest", "");
        let v = resolve_version(t.path(), "git", None, &mut no_confirm()).unwrap();
        assert_eq!(v.dir_name(), "latest");
    }

    #[test]
    fn resolve_version_range_confirms_latest() {
        let t = TempRoot::new();
        t.add_version("git", "latest", "");
        let v = resolve_version(t.path(), "git", Some(">=2.0.0"), &mut confirm("2.5.0")).unwrap();
        assert_eq!(v.dir_name(), "latest");
    }

    #[test]
    fn resolve_version_range_rejects_latest_mismatch() {
        let t = TempRoot::new();
        t.add_version("git", "latest", "");
        let err = resolve_version(t.path(), "git", Some(">=2.0.0"), &mut confirm("1.0.0"))
            .unwrap_err();
        assert!(err.to_string().contains("不满足"));
    }

    #[test]
    fn resolve_linear_deps() {
        let t = TempRoot::new();
        t.add_version("a", "1-0-0", "dependence = [{ name = 'b', version = '1.0.0' }]\n");
        t.add_version("b", "1-0-0", "dependence = [{ name = 'c', version = '1.0.0' }]\n");
        t.add_version("c", "1-0-0", "");
        let order = resolve(t.path(), "a", Some("1.0.0"), &mut no_confirm()).unwrap();
        let names: Vec<&str> = order.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["c", "b", "a"]);
    }

    #[test]
    fn resolve_cycle() {
        let t = TempRoot::new();
        t.add_version("a", "1-0-0", "dependence = [{ name = 'b', version = '1.0.0' }]\n");
        t.add_version("b", "1-0-0", "dependence = [{ name = 'a', version = '1.0.0' }]\n");
        let err = resolve(t.path(), "a", Some("1.0.0"), &mut no_confirm()).unwrap_err();
        assert!(err.to_string().contains("循环依赖"));
    }

    #[test]
    fn resolve_latest_dep_confirms() {
        let t = TempRoot::new();
        t.add_version("a", "1-0-0", "dependence = [{ name = 'b', version = '>=2.0.0' }]\n");
        t.add_version("b", "latest", "");
        let order = resolve(t.path(), "a", Some("1.0.0"), &mut confirm("2.5.0")).unwrap();
        let names: Vec<&str> = order.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["b", "a"]);
        assert!(order[0].version_dir.is_latest());
    }
}
