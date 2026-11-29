本项目用于帮助手动管理各类包管理器未收录的工具版本。

# 管理组织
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
		- `soft/`：工具安装目录
		- install.sh
		- info.toml
- `.gitignore`

`info.toml` 的内容格式：

```toml
dependence = [
	{ name = "git", version = "1.0.0" }
]
remote = "https://github.com/"  # 配置仓库
bin = [ "path1/bin1", "path2\bin2" ]  # 相对于 soft/ 的路径

[path]
conf1 = "/link1"
conf1 = "C:\\link1"
conf2 = { path = "/link2", type = "copy" }
```

`.gitignore` 的内容：

```
conf/
soft/
```


# 配置同步
两种配置同步方式，默认为 `link`：
- `copy`：在 path 处复制一份配置文件
- `link`：在 path 处保存一份符号链接

# 跨平台
支持 windows 和 linux 平台，根据 path 模式自动识别

# 依赖解析
根据 `dependence` 进行依赖解析，如果确定满足，否则需要确认 `latest` 的具体版本号

# 自动激活
自动下载、拉取配置、设置命令别名

# 版本更新
 `update` 命令将一个工具的 latest 版本归档为一个有具体版本号的版本，并创建一个新的 latest 版本

# 工作目录
如果工作目录下存在 `once.toml` 文件，则会自动读取该文件，覆盖系统 .once.toml 配置

`once.toml` 的内容格式：

```toml
tools = []
```

# SKILL
可以使用 AI agent 的 skill 能力来协助使用此工具
