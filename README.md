本项目用于帮助手动管理各类包管理器未收录的工具版本。

# 信息组织
`~/.once.toml` 文件的内容格式：
```toml
dir = "/path/to/management/dir"

tools = [  # 系统激活使用的工具
	'claude',
	{ name = "git", version = "1.0.0" },
	{ name = "node", version = ">=1.0.0" },
	{ name = "python", version = "1.0.0-2.0.0" }
]
```

管理目录结构组织：
- `<tool>/`
	- `<version1>/`: `latest`，`1-0-0`（将 `1.0.0` 中的  `.` 替换为 `-` 得到）
		- `conf/`：配置目录
        - `soft`：软件安装目录。这个目录是切换版本特性所必要的。
		- `install.sh`：安装脚本，可由 skill 生成
        - uninstall.sh
		- info.toml
- `.gitignore`

`info.toml` 的内容格式：

```toml
dependence = [
	{ name = "git", version = "1.0.0" }
]
remote = "https://github.com/"  # 配置仓库
bin_dir = [ "path1/bin1/", "path2\\bin2\\" ]  # 相对于 soft/ 的路径
env = { env_name = "env1", }  # 变量名自动转大写

[conf]
conf1 = [ "/link1", "C:\\link1" ]
conf2 = { path = "/link2", type = "copy" }

```

`.gitignore` 的内容：

```
conf/
soft/
```

# 特性
## 初始化
- 前提：二进制可执行文件 `once` 所在目录需要位于环境 PATH 变量中。
- 命令：init
- 参数：dir

如果系统配置文件 `~/.once.toml` 已存在，则尝试解析该文件，解析失败直接覆盖该文件，否则提示已存在系统配置，打印已有系统配置信息，询问是否覆盖。

## 配置同步
- 命令：sync
- 参数（可选）：tool

两种配置同步方式，默认为 `link`：
- `copy`：在 path 处复制一份配置文件
- `link`：在 path 处保存一份符号链接

## PATH 管理
- 命令：path

## 环境变量管理
- 命令：env

## shell 集成
自动下载、拉取配置、设置命令别名
根据 `dependence` 进行依赖解析，如果确定满足，否则需要确认 `latest` 的具体版本号

## 添加

## 更新
 `update` 命令将一个工具的 latest 版本归档为一个有具体版本号的版本，并创建一个新的 latest 版本

## 工作区
如果工作目录下存在 `once.toml` 文件，则会自动读取该文件，覆盖系统 .once.toml 配置

`once.toml` 的内容格式：

```toml
tools = []
```

## 跨平台
支持 windows 和 linux 平台，根据 path 模式自动识别


# SKILL
可以使用 AI agent 的 skill 能力来协助使用此工具
