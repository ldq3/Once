use std::{
    path::{
        Component,
        PathBuf
    },
    env,
};
use anyhow::{Context, Result};
use dirs;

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
                    let var_value = env::var(var_name)
                        .with_context(|| format!("无法解析环境变量: ${}", var_name))?;
                    new_path.push(var_value);
                } else if component_str.starts_with('%')
                    && component_str.ends_with('%')
                    && component_str.len() > 2
                {
                    let var_name = &component_str[1..component_str.len() - 1];
                    let var_value = env::var(var_name)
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
        let expected = PathBuf::from(env::var("USERPROFILE").unwrap());
        assert_eq!(result, expected);
    }

    #[test]
    fn parse_env_expands_percent_var() {
        let result = parse_env(PathBuf::from("%USERPROFILE%")).unwrap();
        let expected = PathBuf::from(env::var("USERPROFILE").unwrap());
        assert_eq!(result, expected);
    }

    #[test]
    fn parse_env_reports_missing_var() {
        let err = parse_env(PathBuf::from("$THIS_VAR_DOES_NOT_EXIST")).unwrap_err();
        assert!(err.to_string().contains("无法解析环境变量"));
    }
}
