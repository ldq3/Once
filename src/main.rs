use std::path::PathBuf;

#[cfg(not(test))]
use anyhow::Result;
use structopt::StructOpt;

#[derive(Debug, StructOpt)]
#[structopt(about = "once：手动管理包管理器未收录的工具版本")]
#[cfg_attr(test, allow(dead_code))]
enum Once {
    /// 初始化 ~/.once.toml（dir 缺省时交互询问）
    Init {
        dir: Option<PathBuf>,
    },
    /// 添加工具到配置文件并启用（项目根有 ./once.toml 则加项目，否则加 ~/.once.toml）
    Add {
        tool: String,
        version: Option<String>,
    },
    /// 激活安装工具（下载配置、安装、依赖解析、同步）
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
    /// 输出 PATH 注入脚本（供 shell eval）
    Env {
        #[structopt(long)]
        shell: Option<String>,
        /// 只输出冒号分隔的路径（供 shell 钩子使用）
        #[structopt(long)]
        paths: bool,
    },
    /// 启用全部工具：bin_dir 加入 PATH，env 导出环境变量
    Enable {
        #[structopt(long)]
        shell: Option<String>,
    },
    /// 输出 shell 集成代码（进入项目目录自动切换 PATH）
    Hook {
        shell: String,
    },
    /// 列出管理目录中的工具与版本
    List,
    /// 脚手架：创建 <tool>/latest
    New {
        tool: String,
    },
}

#[cfg(not(test))]
fn main() {
    let opt = Once::from_args();

    let result = dispatch(opt);
    if let Err(err) = result {
        eprintln!("error: {:#}", err);
        std::process::exit(1);
    }
}

#[cfg(not(test))]
fn dispatch(opt: Once) -> Result<()> {
    match opt {
        Once::Init { dir } => once::config::init(dir),
        Once::Add { tool, version } => once::config::add(&tool, version.as_deref()),
        Once::Install { programs } => once::install::run(&programs),
        Once::Sync { programs } => once::sync::run(&programs),
        Once::Update { tool, version } => once::update::run(&tool, version),
        Once::Env { shell, paths } => once::env::run(shell.as_deref(), paths),
        Once::Enable { shell } => once::env::enable(shell.as_deref()),
        Once::Hook { shell } => once::hook::run(&shell),
        Once::List => once::config::list(),
        Once::New { tool } => once::install::new(&tool),
    }
}
