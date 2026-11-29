//! 配置加载：全局 `~/.once.toml` 与项目 `./once.toml` 的加载与合并。

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// `tools` 列表中的一项：裸字符串或 `{ name, version }`。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolSpec {
    Name(String),
    Named {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<String>,
    },
}

impl ToolSpec {
    pub fn name(&self) -> &str {
        match self {
            ToolSpec::Name(n) => n,
            ToolSpec::Named { name, .. } => name,
        }
    }

    /// 版本约束；None 表示 `latest`。
    pub fn version(&self) -> Option<&str> {
        match self {
            ToolSpec::Name(_) => None,
            ToolSpec::Named { version, .. } => version.as_deref(),
        }
    }
}

/// 一个配置文件（`~/.once.toml` 或 `./once.toml`）的原始内容。
#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct RawConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolSpec>>,
}

/// 合并后的有效配置。
#[derive(Debug, Clone)]
pub struct Config {
    pub dir: PathBuf,
    pub tools: Vec<ToolSpec>,
}

impl Config {
    /// 本次要操作的工具：显式传入则用传入项（按 `latest` 处理），否则用配置的 tools。
    pub fn active_tools(&self, programs: &[String]) -> Vec<ToolSpec> {
        if programs.is_empty() {
            self.tools.clone()
        } else {
            programs
                .iter()
                .map(|p| ToolSpec::Name(p.clone()))
                .collect()
        }
    }
}

pub fn global_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("无法获取用户主目录")?;
    Ok(home.join(".once.toml"))
}

pub fn load() -> Result<Config> {
    let global = load_optional(&global_path()?)?;
    let project = load_optional(Path::new("once.toml"))?;
    merge(global, project)
}

fn load_optional(path: &Path) -> Result<Option<RawConfig>> {
    if !path.exists() {
        return Ok(None);
    }
    let contents =
        fs::read_to_string(path).with_context(|| format!("无法读取 {}", path.display()))?;
    #[cfg(target_os = "windows")]
    let contents = contents.replace("\r\n", "\n");
    let cfg: RawConfig = toml::from_str(&contents)
        .with_context(|| format!("解析 {} 失败", path.display()))?;
    Ok(Some(cfg))
}

/// 项目配置逐字段覆盖全局配置。
fn merge(global: Option<RawConfig>, project: Option<RawConfig>) -> Result<Config> {
    let mut dir = global.as_ref().and_then(|g| g.dir.clone());
    let mut tools = global.as_ref().and_then(|g| g.tools.clone());

    if let Some(p) = &project {
        if p.dir.is_some() {
            dir = p.dir.clone();
        }
        if p.tools.is_some() {
            tools = p.tools.clone();
        }
    }

    let dir = dir.context("未配置管理目录：请在 ~/.once.toml 中设置 dir")?;
    let dir = crate::replace_home(dir)?;
    let dir = crate::parse_env(dir)?;

    Ok(Config {
        dir,
        tools: tools.unwrap_or_default(),
    })
}

#[derive(Serialize)]
struct InitDoc {
    dir: String,
    tools: Vec<ToolSpec>,
}

/// 初始化 `~/.once.toml`。
pub fn init(dir_arg: Option<PathBuf>) -> Result<()> {
    let dir = match dir_arg {
        Some(d) => d,
        None => prompt_dir()?,
    };
    let dir = crate::replace_home(dir)?;
    let dir = crate::parse_env(dir)?;
    if !dir.is_dir() {
        bail!("管理目录不存在: {}", dir.display());
    }

    let path = global_path()?;
    if path.exists() {
        // 已存在：对比 dir 是否相同，相同则无需修改（幂等）
        if let Some(existing) = load_optional(&path)? {
            if let Some(existing_dir) = existing.dir {
                let existing_dir = crate::replace_home(existing_dir)?;
                let existing_dir = crate::parse_env(existing_dir)?;
                if existing_dir == dir {
                    println!("{} 已存在且 dir 相同，无需修改", path.display());
                    return Ok(());
                }
            }
        }

        let existing = fs::read_to_string(&path)
            .with_context(|| format!("无法读取 {}", path.display()))?;
        println!("配置文件 {} 已存在，内容如下：", path.display());
        println!("{}", existing);
        print!("是否覆盖？(Y/N): ");
        io::stdout().flush().context("刷新输出失败")?;
        let mut input = String::new();
        io::stdin().read_line(&mut input).context("读取输入失败")?;
        let input = input.trim().to_lowercase();
        if input != "y" && input != "yes" {
            bail!("已取消，未覆盖文件");
        }
    }

    let doc = InitDoc {
        dir: dir.display().to_string(),
        tools: Vec::new(),
    };
    let text = toml::to_string_pretty(&doc).context("序列化配置失败")?;
    fs::write(&path, text).with_context(|| format!("无法写入 {}", path.display()))?;
    println!("已写入 {}", path.display());
    Ok(())
}

/// 管理目录下的工具名（不以 `.` 开头、且存在 `latest` 子目录的文件夹）。
pub fn tool_names(dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("无法读取 {}", dir.display()))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') && entry.path().join("latest").is_dir() {
                names.push(name);
            }
        }
    }
    names.sort();
    Ok(names)
}

/// 添加工具到配置文件并启用：项目根有 `./once.toml` 则加项目，否则加 `~/.once.toml`。
pub fn add(tool: &str, version: Option<&str>) -> Result<()> {
    if tool.starts_with('.') {
        bail!("非法工具名：不能以 . 开头");
    }

    let cfg = load()?;

    // 校验：工具必须是管理目录下的工具（不以 . 开头且存在 latest 子目录）
    let names = tool_names(&cfg.dir)?;
    if !names.iter().any(|n| n == tool) {
        bail!(
            "工具 {tool} 不存在于管理目录 {}（可用：{}）",
            cfg.dir.display(),
            names.join(", ")
        );
    }

    // 确定目标配置文件：项目根有 once.toml 则加项目，否则加系统
    let path = if Path::new("once.toml").exists() {
        PathBuf::from("once.toml")
    } else {
        global_path()?
    };

    let raw = load_optional(&path)?;
    let dir = raw.as_ref().and_then(|c| c.dir.clone());
    let mut tools = raw.as_ref().and_then(|c| c.tools.clone()).unwrap_or_default();

    add_tool(&mut tools, tool, version);

    let out = RawConfig {
        dir,
        tools: Some(tools),
    };
    let text = toml::to_string_pretty(&out).context("序列化配置失败")?;
    fs::write(&path, text).with_context(|| format!("无法写入 {}", path.display()))?;
    println!("已添加并启用 {tool}（{}）", path.display());
    Ok(())
}

fn add_tool(tools: &mut Vec<ToolSpec>, tool: &str, version: Option<&str>) {
    tools.retain(|t| t.name() != tool);
    let spec = match version {
        Some(v) => ToolSpec::Named {
            name: tool.to_string(),
            version: Some(v.to_string()),
        },
        None => ToolSpec::Name(tool.to_string()),
    };
    tools.push(spec);
}

fn prompt_dir() -> Result<PathBuf> {
    print!("请输入管理目录路径: ");
    io::stdout().flush().context("刷新输出失败")?;
    let mut input = String::new();
    io::stdin().read_line(&mut input).context("读取输入失败")?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        bail!("未输入路径");
    }
    Ok(PathBuf::from(trimmed))
}

/// 列出管理目录中的工具与版本。
pub fn list() -> Result<()> {
    let cfg = load()?;
    if !cfg.dir.is_dir() {
        bail!("管理目录不存在: {}", cfg.dir.display());
    }

    let mut tools: Vec<(String, Vec<String>)> = Vec::new();
    for name in tool_names(&cfg.dir)? {
        let mut versions = Vec::new();
        for v in fs::read_dir(cfg.dir.join(&name))
            .with_context(|| format!("无法读取 {}", cfg.dir.join(&name).display()))?
        {
            let v = v?;
            if v.file_type()?.is_dir() {
                versions.push(v.file_name().to_string_lossy().into_owned());
            }
        }
        versions.sort();
        tools.push((name, versions));
    }

    tools.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, versions) in tools {
        println!("{}: {}", name, versions.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn global(dir: &str, tools: Vec<ToolSpec>) -> RawConfig {
        RawConfig {
            dir: Some(PathBuf::from(dir)),
            tools: Some(tools),
        }
    }

    #[test]
    fn parse_tool_spec() {
        let text = "tools = ['claude', { name = 'git', version = '1.0.0' }, { name = 'node', version = '>=1.0.0' }]\n";
        let cfg: RawConfig = toml::from_str(text).unwrap();
        let tools = cfg.tools.unwrap();
        assert_eq!(tools[0].name(), "claude");
        assert_eq!(tools[0].version(), None);
        assert_eq!(tools[1].name(), "git");
        assert_eq!(tools[1].version(), Some("1.0.0"));
        assert_eq!(tools[2].version(), Some(">=1.0.0"));
    }

    #[test]
    fn merge_project_overrides_tools() {
        let g = global("/g", vec![ToolSpec::Name("a".into())]);
        let p = RawConfig {
            dir: None,
            tools: Some(vec![ToolSpec::Name("b".into())]),
        };
        let cfg = merge(Some(g), Some(p)).unwrap();
        assert_eq!(cfg.dir, PathBuf::from("/g"));
        assert_eq!(cfg.tools.len(), 1);
        assert_eq!(cfg.tools[0].name(), "b");
    }

    #[test]
    fn merge_missing_dir_errors() {
        let p = RawConfig {
            dir: None,
            tools: None,
        };
        assert!(merge(None, Some(p)).is_err());
    }

    #[test]
    fn add_tool_appends_and_dedups() {
        let mut tools = vec![ToolSpec::Name("a".into())];
        add_tool(&mut tools, "b", None);
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[1].name(), "b");
        assert_eq!(tools[1].version(), None);

        // 重复添加同名工具：覆盖为带版本
        add_tool(&mut tools, "a", Some("1.0.0"));
        assert_eq!(tools.len(), 2);
        let a = tools.iter().find(|t| t.name() == "a").unwrap();
        assert_eq!(a.version(), Some("1.0.0"));
    }
}
