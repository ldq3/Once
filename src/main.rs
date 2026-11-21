use std::{env, fs};
use std::path::PathBuf;
use std::io::prelude::*;
use anyhow::{Context, Result};
use structopt::StructOpt;

mod install;
mod local;
mod remote;

#[derive(Debug, StructOpt)]
#[structopt(about = "the tool for managing your settings")]
enum Once {
    Init {
        #[structopt(parse(from_os_str))]
        root: PathBuf,
    },
    New {
        programs: Vec<String>,
    },
    Check {
        programs: Vec<String>,
    },
    Link {
        programs: Vec<String>,
    },
    Unlink {
        programs: Vec<String>,
    },
    Install {
        programs: Vec<String>,
    },
    Update {
        programs: Vec<String>,
    },
    Immigrate {
        programs: Vec<String>,
    },
    Search {
        programs: Vec<String>,
    },
    Import {
        programs: Vec<String>,
    }
}

fn main() {
    env_logger::init();

    let os_type = env::consts::OS;
    log::debug!("OS: {}", os_type);

    let opt = Once::from_args();
    log::debug!("command: {:?}", opt);

    let result = match opt {
        Once::Init { root } => local::init(root),
        Once::New { programs } => local::new(&programs),
        Once::Check { programs } => local::check(&programs),
        Once::Link { programs } => local::link(&programs),
        Once::Unlink { programs } => local::unlink(&programs),
        Once::Install { programs } => install::install(&programs),
        Once::Update { programs } => install::update(&programs),
        Once::Immigrate { programs } => local::migrate(&programs),
        Once::Search { programs } => remote::search(&programs),
        Once::Import { programs } => remote::import_remote(&programs),
    };

    if let Err(err) = result {
        eprintln!("error: {:#}", err);
        std::process::exit(1);
    }
}

fn get_config_path() -> Result<PathBuf> {
    let home_path = dirs::home_dir().context("无法获取用户主目录")?;
    let mut config_path = home_path;
    config_path.push(".config");
    config_path.push("once");

    Ok(config_path)
}

fn get_root_path() -> Result<PathBuf> {
    let config_path = get_config_path()?;

    let mut file = fs::File::open(&config_path)
        .with_context(|| format!("无法打开配置文件 {}", config_path.display()))?;
    let mut s = String::new();
    file.read_to_string(&mut s)
        .with_context(|| format!("无法读取配置文件 {}", config_path.display()))?;

    Ok(s.into())
}
