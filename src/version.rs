//! 版本目录名与版本约束的解析、匹配与选择。
//!
//! 目录名规则（见 README）：`latest`，或把 `1.0.0` 中的 `.` 替换为 `-` 得到 `1-0-0`。
//! 预发布/构建版本：仅核心三段 `X.Y.Z` 用 `-` 分隔，预发布部分保持 semver 自身的
//! `.`/`-` 结构不变，构建部分用 `+` 前缀。例如：
//! - `1.0.0`         -> `1-0-0`
//! - `1.0.0-alpha.1` -> `1-0-0-alpha.1`（预发布里的 `.` 保留）
//! - `1.0.0+build5`  -> `1-0-0+build5`

use anyhow::{Context, Result};
use semver::{Version, VersionReq};

/// 一个版本目录名（`latest` 或 `1-0-0`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionDir {
    Latest,
    Version(Version),
}

impl VersionDir {
    /// 从目录名解析（`latest` 或 `1-0-0`）。
    pub fn parse(name: &str) -> Result<Self> {
        if name == "latest" {
            return Ok(VersionDir::Latest);
        }
        Ok(VersionDir::Version(parse_dir_name(name)?))
    }

    /// 转回目录名。
    pub fn dir_name(&self) -> String {
        match self {
            VersionDir::Latest => "latest".to_string(),
            VersionDir::Version(v) => format_dir_name(v),
        }
    }

    pub fn is_latest(&self) -> bool {
        matches!(self, VersionDir::Latest)
    }
}

/// `1-0-0[-pre][+build]` -> `Version`。
fn parse_dir_name(name: &str) -> Result<Version> {
    let (base, build) = match name.split_once('+') {
        Some((b, bd)) => (b, bd),
        None => (name, ""),
    };

    let mut parts = base.splitn(4, '-');
    let major = parts.next().unwrap_or("");
    let minor = parts.next().unwrap_or("");
    let patch = parts.next().unwrap_or("");
    let pre = parts.next().unwrap_or("");

    let mut semver = format!("{major}.{minor}.{patch}");
    if !pre.is_empty() {
        semver.push('-');
        semver.push_str(pre);
    }
    if !build.is_empty() {
        semver.push('+');
        semver.push_str(build);
    }

    Version::parse(&semver).with_context(|| format!("非法版本目录名: {name}"))
}

fn format_dir_name(v: &Version) -> String {
    let mut s = format!("{}-{}-{}", v.major, v.minor, v.patch);
    if !v.pre.is_empty() {
        s.push('-');
        s.push_str(v.pre.as_str());
    }
    if !v.build.is_empty() {
        s.push('+');
        s.push_str(v.build.as_str());
    }
    s
}

/// 版本约束（来自 `once.toml` 或 `info.toml` 的 dependence）。
#[derive(Debug, Clone)]
pub enum VersionSpec {
    /// `latest`（或未写版本时的缺省）。
    Latest,
    /// semver 约束（精确 / 比较符 / ^ / ~ / 通配 / 预发布 / 区间）。
    Req(VersionReq),
}

impl VersionSpec {
    pub fn parse(s: &str) -> Result<Self> {
        let s = s.trim();
        if s == "latest" {
            return Ok(VersionSpec::Latest);
        }
        if let Some(req) = parse_hyphen_range(s)? {
            return Ok(VersionSpec::Req(req));
        }
        // 裸的完整版本号（可带预发布/构建）→ 精确匹配。
        // 注意：semver crate 对无操作符的版本默认按 caret 语义解析，这里需显式加 `=`。
        if Version::parse(s).is_ok() {
            let req = VersionReq::parse(&format!("={s}"))
                .with_context(|| format!("非法版本约束: {s}"))?;
            return Ok(VersionSpec::Req(req));
        }
        let normalized = normalize_wildcard(s);
        let req =
            VersionReq::parse(&normalized).with_context(|| format!("非法版本约束: {s}"))?;
        Ok(VersionSpec::Req(req))
    }

    pub fn matches(&self, dir: &VersionDir) -> bool {
        match (self, dir) {
            (VersionSpec::Latest, VersionDir::Latest) => true,
            (VersionSpec::Req(req), VersionDir::Version(v)) => req.matches(v),
            _ => false,
        }
    }
}

/// 从候选版本目录中选出满足约束的最高版本；`Latest` 约束需精确命中 `latest` 目录。
pub fn select_version(spec: &VersionSpec, candidates: &[VersionDir]) -> Option<VersionDir> {
    match spec {
        VersionSpec::Latest => candidates.iter().find(|d| d.is_latest()).cloned(),
        VersionSpec::Req(_) => {
            let best = candidates
                .iter()
                .filter_map(|d| match d {
                    VersionDir::Version(v) if spec.matches(d) => Some(v),
                    _ => None,
                })
                .max();
            best.cloned().map(VersionDir::Version)
        }
    }
}

/// 识别 `1.0.0-2.0.0` 这类连字符区间（两侧都是纯数字版本），转成 `>=A, <=B`。
fn parse_hyphen_range(s: &str) -> Result<Option<VersionReq>> {
    if let Some((a, b)) = s.split_once('-') {
        let (a, b) = (a.trim(), b.trim());
        if is_plain_version(a) && is_plain_version(b) {
            let req = VersionReq::parse(&format!(">={a}, <={b}"))?;
            return Ok(Some(req));
        }
    }
    Ok(None)
}

fn is_plain_version(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    !s.is_empty()
        && parts.len() <= 3
        && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// 把 npm 风格的 `x`/`X` 通配符转成 semver crate 支持的 `*`。
fn normalize_wildcard(s: &str) -> String {
    s.chars().map(|c| if c == 'x' || c == 'X' { '*' } else { c }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(s: &str) -> VersionDir {
        VersionDir::parse(s).unwrap()
    }

    #[test]
    fn parse_latest() {
        assert_eq!(dir("latest"), VersionDir::Latest);
    }

    #[test]
    fn dir_name_round_trip_simple() {
        assert_eq!(dir("1-0-0").dir_name(), "1-0-0");
        assert_eq!(dir("latest").dir_name(), "latest");
    }

    #[test]
    fn dir_name_round_trip_prerelease() {
        assert_eq!(dir("1-0-0-alpha-1").dir_name(), "1-0-0-alpha-1");
        assert_eq!(dir("1-0-0-alpha.1").dir_name(), "1-0-0-alpha.1");
    }

    #[test]
    fn dir_name_round_trip_build() {
        assert_eq!(dir("1-0-0+build5").dir_name(), "1-0-0+build5");
    }

    #[test]
    fn parse_invalid_dir() {
        assert!(VersionDir::parse("1-0").is_err());
        assert!(VersionDir::parse("abc").is_err());
    }

    fn spec(s: &str) -> VersionSpec {
        VersionSpec::parse(s).unwrap()
    }

    #[test]
    fn spec_latest() {
        assert!(matches!(spec("latest"), VersionSpec::Latest));
        assert!(spec("latest").matches(&dir("latest")));
        assert!(!spec("latest").matches(&dir("1-0-0")));
    }

    #[test]
    fn spec_exact() {
        assert!(spec("1.0.0").matches(&dir("1-0-0")));
        assert!(!spec("1.0.0").matches(&dir("1-0-1")));
    }

    #[test]
    fn spec_gte() {
        let s = spec(">=1.0.0");
        assert!(s.matches(&dir("1-0-0")));
        assert!(s.matches(&dir("2-0-0")));
        assert!(!s.matches(&dir("0-9-0")));
    }

    #[test]
    fn spec_caret() {
        let s = spec("^1.2.3");
        assert!(s.matches(&dir("1-5-0")));
        assert!(!s.matches(&dir("2-0-0")));
    }

    #[test]
    fn spec_hyphen_range() {
        let s = spec("1.0.0-2.0.0");
        assert!(s.matches(&dir("1-5-0")));
        assert!(s.matches(&dir("2-0-0")));
        assert!(!s.matches(&dir("2-0-1")));
        assert!(!s.matches(&dir("0-9-0")));
    }

    #[test]
    fn spec_wildcard() {
        assert!(spec("*").matches(&dir("0-0-1")));
        assert!(spec("1.x").matches(&dir("1-2-3")));
        assert!(!spec("1.x").matches(&dir("2-0-0")));
    }

    #[test]
    fn spec_prerelease() {
        assert!(spec("1.0.0-alpha.1").matches(&dir("1-0-0-alpha.1")));
        assert!(!spec("1.0.0-alpha.1").matches(&dir("1-0-0")));
    }

    #[test]
    fn select_highest() {
        let cands = vec![dir("1-0-0"), dir("1-5-0"), dir("2-0-0")];
        let chosen = select_version(&spec(">=1.0.0"), &cands).unwrap();
        assert_eq!(chosen.dir_name(), "2-0-0");
    }

    #[test]
    fn select_latest_needs_latest_dir() {
        assert!(select_version(&spec("latest"), &[dir("1-0-0")]).is_none());
        assert!(select_version(&spec("latest"), &[dir("latest")]).is_some());
    }
}
