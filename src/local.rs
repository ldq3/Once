use std::{
    fs, io, io::ErrorKind, path::{self, PathBuf}
};
#[cfg(target_os = "linux")]
use std::os::unix::fs as os_fs;
#[cfg(target_os = "windows")]
use std::os::windows::fs as os_fs;
use std::io::Write;
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use toml::Table;
use once;

use crate::get_root_path;

#[derive(Deserialize)]
#[allow(dead_code)]
struct Once {
    windows: Config,
    linux: Config,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Config {
    commands: String,
    links: Table
}

#[derive(Deserialize)]
struct Program {
    files: Table,
    folders: Vec<String>,
}

const PROGRAM: &str = r#"
folders = ["settings", "states"]

[files]
"once.toml" = """
[windows]
commands = '''
Write-Host "Hello Once!"
'''

[windows.links]
original = 'link'

[linux]
commands = '''
echo "Hello Once!"
'''

[linux.links]
original = 'link'
"""
"#;

pub fn init(root: path::PathBuf) -> Result<()> {
    let config_path = crate::get_config_path()?;

    let mut file = match fs::File::create_new(&config_path) {
        Err(reason) if reason.kind() == ErrorKind::AlreadyExists => {
            println!("配置文件 {} 已存在，是否覆盖？(Y/N)", config_path.display());

            let mut input = String::new();
            io::stdin().read_line(&mut input).context("读取输入失败")?;

            input = input.trim().to_lowercase().to_string();

            if input == "y" {
                fs::File::create(&config_path)
                    .with_context(|| format!("无法创建文件 {}", config_path.display()))?
            } else {
                bail!("已取消，未覆盖文件");
            }
        },
        Err(reason) => bail!("无法创建文件 {}: {}", config_path.display(), reason),
        Ok(file) => file,
    };

    let root_str = root.to_str().context("路径不是有效的 UTF-8")?;
    let root_path = once::replace_home(path::PathBuf::from(root_str))?;

    if !(root_path.exists() && fs::metadata(&root_path).map_or(false, |md| md.is_dir())) {
        bail!("无效的根目录路径：{}", root_str);
    }

    println!("初始化 once 根目录：{:?}", &root_path);
    file.write_all(root_path.as_os_str().as_encoded_bytes())
        .with_context(|| format!("无法写入 {}", config_path.display()))?;
    println!("成功写入 {}", config_path.display());

    Ok(())
}

pub fn new(programs: &[String]) -> Result<()> {
    let template: Program = toml::from_str(PROGRAM).context("解析内置模板失败")?;

    let root = get_root_path()?;

    for program in programs.iter() {
        let mut program_dir = root.clone();
        program_dir.push(program);
        fs::create_dir(&program_dir)
            .with_context(|| format!("无法创建目录 {}", program_dir.display()))?;

        for (name, content) in template.files.iter() {
            let mut path = program_dir.clone();
            path.push(name);

            let parent = path.parent().context("无法确定父目录")?;
            fs::create_dir_all(parent)
                .with_context(|| format!("无法创建目录 {}", parent.display()))?;

            let content = content.as_str().context("模板文件内容不是字符串")?;
            fs::write(&path, content)
                .with_context(|| format!("无法写入 {}", path.display()))?;
        }

        for folder in template.folders.iter() {
            let mut path = program_dir.clone();
            path.push(folder);

            fs::create_dir(&path)
                .with_context(|| format!("无法创建目录 {}", path.display()))?;
        }
    }

    Ok(())
}

pub fn check(programs: &[String]) -> Result<()> {
    println!("This is check! I receive {:?}", programs);
    Ok(())
}

pub fn link(programs: &[String]) -> Result<()> {
    let root = crate::get_root_path()?;

    for program in programs.iter() {
        let mut program_config = root.clone();
        program_config.push(program.clone());
        program_config.push("once.toml");

        println!("{:?}", program_config);
        let contents = fs::read_to_string(&program_config)
            .with_context(|| format!("无法读取 {}", program_config.display()))?;

        #[cfg(target_os = "windows")]
        let contents = contents.replace("\r\n", "\n");

        let value: Once = toml::from_str(&contents)
            .with_context(|| format!("解析 {} 失败", program_config.display()))?;

        #[cfg(target_os = "windows")]
        let links_iter = value.windows.links.iter();

        #[cfg(target_os = "linux")]
        let links_iter = value.linux.links.iter();

        for (key, value) in links_iter {
            let mut original = root.clone();
            original.push(program);
            original.push("settings");
            original.push(key);

            let link = path::PathBuf::from(value.as_str().context("链接路径不是字符串")?);
            let link = once::replace_home(link)?;
            println!("{:?}, {:?}", original, link);

            if !original.exists() {
                println!("{} 不存在", original.display());
                continue;
            }

            if link.exists() {
                println!("{} 已存在，跳过", link.display());
                continue;
            }

            create_symlink(&original, &link)?;
        }
    }

    Ok(())
}

#[cfg(target_os = "linux")]
fn create_symlink(original: &PathBuf, link: &PathBuf) -> Result<()> {
    os_fs::symlink(original, link)
        .with_context(|| format!("创建符号链接 {} -> {} 失败", link.display(), original.display()))
}

#[cfg(target_os = "windows")]
fn create_symlink(original: &PathBuf, link: &PathBuf) -> Result<()> {
    let metadata = fs::metadata(original)
        .with_context(|| format!("无法获取 {} 的元数据", original.display()))?;

    let result = if metadata.is_dir() {
        os_fs::symlink_dir(original, link)
    } else {
        os_fs::symlink_file(original, link)
    };

    result.with_context(|| {
        format!(
            "创建符号链接 {} -> {} 失败（在 Windows 上需要管理员权限或已开启开发者模式）",
            link.display(),
            original.display()
        )
    })
}

pub fn unlink(programs: &[String]) -> Result<()> {
    let root = get_root_path()?;

    for program in programs.iter() {
        let mut program_config = root.clone();
        program_config.push(program.clone());
        program_config.push("once.toml");

        println!("{:?}", program_config);
        let contents = fs::read_to_string(&program_config)
            .with_context(|| format!("无法读取 {}", program_config.display()))?;

        #[cfg(target_os = "windows")]
        let contents = contents.replace("\r\n", "\n");

        let value: Once = toml::from_str(&contents)
            .with_context(|| format!("解析 {} 失败", program_config.display()))?;

        #[cfg(target_os = "windows")]
        let links_iter = value.windows.links.iter();

        #[cfg(target_os = "linux")]
        let links_iter = value.linux.links.iter();

        for (_, link) in links_iter {
            let link = path::PathBuf::from(link.as_str().context("链接路径不是字符串")?);
            let link = once::replace_home(link)?;

            let metadata = match fs::symlink_metadata(&link) {
                Ok(metadata) => metadata,
                Err(why) if why.kind() == ErrorKind::NotFound => {
                    println!("链接 {} 不存在", link.display());
                    continue;
                },
                Err(why) => {
                    bail!("无法获取 {} 的元数据: {}", link.display(), why);
                },
            };

            // Windows 上目录符号链接必须用 remove_dir 删除；
            // Unix 上符号链接的 file_type 不是 dir，会走 remove_file 分支（同样正确）。
            if metadata.file_type().is_dir() {
                fs::remove_dir(&link)
                    .with_context(|| format!("无法删除目录符号链接 {}", link.display()))?;
            } else {
                fs::remove_file(&link)
                    .with_context(|| format!("无法删除符号链接 {}", link.display()))?;
            }

            println!("成功删除 {}", link.display());
        }
    }

    Ok(())
}

pub fn install(programs: &[String]) -> Result<()> {
    println!("This is install! I receive {:?}", programs);
    Ok(())
}

pub fn migrate(programs: &[String]) -> Result<()> {
    println!("This is migrate! I receive {:?}", programs);
    Ok(())
}
