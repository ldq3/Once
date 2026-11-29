use std::path::PathBuf;

use anyhow::Result;
use structopt::StructOpt;

#[derive(Debug, StructOpt)]
#[structopt(about = "once：手动管理包管理器未收录的工具版本")]
enum Once {
    /// 初始化 ~/.once.toml
    Init {
        #[structopt(long)]
        dir: Option<PathBuf>,
    },
    /// 激活安装工具（下载配置、安装、依赖解析、同步、别名）
    Install {
        programs: Vec<String>,
    },
    /// 仅重新同步 [path] 配置
    Sync {
        programs: Vec<String>,
    },
    /// 归档 latest 为具体版本，并新建 latest
    Update {
        tool: String,
        version: Option<String>,
    },
    /// 输出别名定义（供 shell eval）
    Alias {
        #[structopt(long)]
        shell: Option<String>,
    },
    /// 列出管理目录中的工具与版本
    List,
    /// 脚手架：创建 <tool>/latest
    New {
        tool: String,
    },
}

fn main() {
    env_logger::init();

    let opt = Once::from_args();
    log::debug!("command: {:?}", opt);

    let result = dispatch(opt);
    if let Err(err) = result {
        eprintln!("error: {:#}", err);
        std::process::exit(1);
    }
}

fn dispatch(opt: Once) -> Result<()> {
    match opt {
        Once::Init { dir } => once::config::init(dir),
        Once::Install { programs } => once::install::run(&programs),
        Once::Sync { programs } => once::sync::run(&programs),
        Once::Update { tool, version } => once::update::run(&tool, version),
        Once::Alias { shell } => once::alias::run(shell.as_deref()),
        Once::List => once::config::list(),
        Once::New { tool } => once::install::new(&tool),
    }
}
