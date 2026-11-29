//! `info.toml` 的数据结构与加载。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

/// `<tool>/<version>/info.toml` 的内容。
#[derive(Debug, Deserialize, Default, Clone)]
pub struct Info {
    #[serde(default)]
    pub dependence: Vec<Dependency>,
    /// 配置仓库地址；`once` 用 git 拉取到 `conf/`。
    pub remote: Option<String>,
    /// 相对 `soft/` 的目录，会被加入 PATH（如 `"bin"` 表示 `soft/bin`）。
    pub bin_dir: Option<String>,
    /// `[path]` 段：conf 文件名 -> 同步目标。
    #[serde(default)]
    pub path: BTreeMap<String, PathTarget>,
    /// `[env]` 段：环境变量名 -> 值（支持 `$SOFT` 占位符）。
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Dependency {
    pub name: String,
    /// 版本约束；None 表示 `latest`。
    #[serde(default)]
    pub version: Option<String>,
}

/// `[path]` 中某个 conf 的同步目标。
#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
pub enum PathTarget {
    Str(String),
    // 注意：Array 必须排在 Table 之前。serde 派生实现默认允许结构体从序列
    // 按字段顺序反序列化，若 Table 在前会把数组误解析成 { path, type }。
    Array(Vec<PathTarget>),
    Table(PathTargetTable),
}

#[derive(Debug, Deserialize, Clone)]
pub struct PathTargetTable {
    pub path: String,
    /// `link`（默认）或 `copy`。
    #[serde(default)]
    pub r#type: Option<String>,
}

impl Info {
    pub fn load(path: &Path) -> Result<Self> {
        let contents = fs::read_to_string(path)
            .with_context(|| format!("无法读取 {}", path.display()))?;
        parse(&contents, path)
    }

    /// 文件不存在时返回默认（空）Info，其余错误照常报错。
    pub fn load_optional(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(contents) => parse(&contents, path),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Info::default()),
            Err(e) => Err(e).with_context(|| format!("无法读取 {}", path.display())),
        }
    }
}

fn parse(contents: &str, path: &Path) -> Result<Info> {
    let contents = contents.replace("\r\n", "\n");
    toml::from_str(&contents).with_context(|| format!("解析 {} 失败", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_info() {
        let text = r#"
dependence = [
    { name = "git", version = "1.0.0" }
]
remote = "https://github.com/"
bin_dir = "bin"

[path]
conf1 = "/link1"
conf2 = { path = "C:\\link1", type = "copy" }
conf3 = [ "/unix", "C:\\win" ]

[env]
RUSTUP_HOME = "$SOFT/.rustup"
CARGO_HOME = "$SOFT/.cargo"
"#;
        let info: Info = toml::from_str(text).unwrap();
        assert_eq!(info.dependence.len(), 1);
        assert_eq!(info.dependence[0].name, "git");
        assert_eq!(info.dependence[0].version.as_deref(), Some("1.0.0"));
        assert_eq!(info.remote.as_deref(), Some("https://github.com/"));
        assert_eq!(info.bin_dir.as_deref(), Some("bin"));
        assert_eq!(info.path.len(), 3);
        assert!(matches!(info.path["conf1"], PathTarget::Str(_)));
        assert!(matches!(info.path["conf2"], PathTarget::Table(_)));
        assert!(matches!(info.path["conf3"], PathTarget::Array(_)));
        assert_eq!(info.env.len(), 2);
        assert_eq!(info.env["RUSTUP_HOME"], "$SOFT/.rustup");
        assert_eq!(info.env["CARGO_HOME"], "$SOFT/.cargo");
    }

    #[test]
    fn parse_minimal_info() {
        let info: Info = toml::from_str("remote = \"x\"\n").unwrap();
        assert!(info.dependence.is_empty());
        assert!(info.bin_dir.is_none());
        assert!(info.path.is_empty());
        assert!(info.env.is_empty());
    }
}
