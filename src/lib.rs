pub mod config;
pub mod download;
pub mod env;
pub mod hook;
pub mod info;
pub mod install;
pub mod resolve;
pub mod sync;
pub mod update;
pub mod version;

use std::path::{Component, PathBuf};
use anyhow::{Context, Result};

pub fn replace_home(path: PathBuf) -> Result<PathBuf> {
    let home_dir = dirs::home_dir().context("无法获取用户主目录")?;

    let mut components = path.components();

    if let Some(Component::Normal(first_element)) = components.next() {
        let first_element = first_element
            .to_str()
            .context("路径包含非 UTF-8 字符")?;

        if first_element == "~" {
            let mut new_path = home_dir.clone();

            for component in components {
                new_path.push(component.as_os_str());
            }

            return Ok(new_path);
        }
    }

    // 如果路径不是以"~"开头，直接返回原路径
    Ok(path)
}

// 展开路径中的环境变量，支持 $VAR 和 %VAR% 两种写法。
// 注意：$PROFILE 等是 PowerShell 内置变量而非系统环境变量，无法在此展开，
// 请改用 %USERPROFILE% 或直接填写完整路径。
pub fn parse_env(path: PathBuf) -> Result<PathBuf> {
    let mut new_path = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Normal(component) => {
                let component_str = component.to_str().context("路径包含非 UTF-8 字符")?;

                if let Some(var_name) = component_str.strip_prefix('$') {
                    let var_value = std::env::var(var_name)
                        .with_context(|| format!("无法解析环境变量: ${}", var_name))?;
                    new_path.push(var_value);
                } else if component_str.starts_with('%')
                    && component_str.ends_with('%')
                    && component_str.len() > 2
                {
                    let var_name = &component_str[1..component_str.len() - 1];
                    let var_value = std::env::var(var_name)
                        .with_context(|| format!("无法解析环境变量: %{}%", var_name))?;
                    new_path.push(var_value);
                } else {
                    new_path.push(component);
                }
            }
            _ => {
                // 处理其他类型的组件（如根目录、父目录等）
                new_path.push(component.as_os_str());
            }
        }
    }

    Ok(new_path)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Unix,
}

impl Platform {
    /// 当前运行平台。
    pub fn current() -> Self {
        if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Unix
        }
    }
}

/// 根据路径写法识别其适用的平台（用于 `[path]` 目标路径自动识别）。
pub fn detect_platform(path: &str) -> Platform {
    let b = path.as_bytes();

    // Windows 盘符路径，如 C:\ 或 C:/
    if b.len() >= 2 && b[1] == b':' {
        return Platform::Windows;
    }
    // Windows UNC 路径，如 \\server\share 或 //server/share
    if path.starts_with("\\\\") || path.starts_with("//") {
        return Platform::Windows;
    }
    // Unix 绝对路径，如 /etc/foo
    if path.starts_with('/') {
        return Platform::Unix;
    }
    // 其余（相对路径等）默认按 Unix 处理
    Platform::Unix
}

/// 是否运行在 MSYS2/Cygwin 环境（通过 MSYSTEM 环境变量判断）。
pub fn is_msys() -> bool {
    std::env::var("MSYSTEM").is_ok()
}

/// 把 Windows 风格路径（`C:/...`）转成 MSYS2 POSIX 风格（`/c/...`）。
pub fn to_msys_path(path: &str) -> String {
    let p = path.replace('\\', "/");
    if p.len() >= 2 && p.as_bytes()[1] == b':' {
        format!("/{}{}", &p[..1].to_lowercase(), &p[2..])
    } else {
        p
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn replace_home_expands_tilde() {
        let result = replace_home(PathBuf::from("~/test")).unwrap();
        let expected = dirs::home_dir().unwrap().join("test");
        assert_eq!(result, expected);
    }

    #[test]
    fn replace_home_passes_through_other_paths() {
        let path = PathBuf::from("/etc/foo");
        assert_eq!(replace_home(path.clone()).unwrap(), path);
    }

    #[test]
    fn parse_env_expands_dollar_var() {
        let result = parse_env(PathBuf::from("$USERPROFILE")).unwrap();
        let expected = PathBuf::from(std::env::var("USERPROFILE").unwrap());
        assert_eq!(result, expected);
    }

    #[test]
    fn parse_env_expands_percent_var() {
        let result = parse_env(PathBuf::from("%USERPROFILE%")).unwrap();
        let expected = PathBuf::from(std::env::var("USERPROFILE").unwrap());
        assert_eq!(result, expected);
    }

    #[test]
    fn parse_env_reports_missing_var() {
        let err = parse_env(PathBuf::from("$THIS_VAR_DOES_NOT_EXIST")).unwrap_err();
        assert!(err.to_string().contains("无法解析环境变量"));
    }

    #[test]
    fn detect_platform_unix_path() {
        assert_eq!(detect_platform("/etc/foo"), Platform::Unix);
        assert_eq!(detect_platform("/"), Platform::Unix);
    }

    #[test]
    fn detect_platform_windows_drive() {
        assert_eq!(detect_platform("C:\\foo"), Platform::Windows);
        assert_eq!(detect_platform("C:/foo"), Platform::Windows);
    }

    #[test]
    fn detect_platform_windows_unc() {
        assert_eq!(detect_platform("\\\\server\\share"), Platform::Windows);
    }

    #[test]
    fn to_msys_path_converts_drive() {
        assert_eq!(to_msys_path("C:/Users/x"), "/c/Users/x");
        assert_eq!(to_msys_path("D:\\foo\\bar"), "/d/foo/bar");
    }

    #[test]
    fn to_msys_path_passes_through_posix() {
        assert_eq!(to_msys_path("/usr/bin"), "/usr/bin");
    }
}
