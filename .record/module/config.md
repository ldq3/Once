# config

- 模块职责：加载与合并全局 `~/.once.toml` 与项目 `./once.toml`，解析 `dir` 与 `tools` 列表；提供 `init`（写全局配置）与 `list`（列出管理目录工具/版本）。
- 系统架构：被 main 及各命令模块调用；依赖 lib 的 `replace_home`/`parse_env` 展开路径。
- 关键技术设计：字段级合并（项目覆盖全局）；`ToolSpec` 为 untagged 枚举（字符串或 `{name, version}`）。
- 接口：`load() -> Config`；`init(dir)`；`add(tool, version)`；`tool_names(dir)`；`list()`；`Config::active_tools(&[String]) -> Vec<ToolSpec>`；`global_path()`。
- 单元测试：`parse_tool_spec`、`merge_project_overrides_tools`、`merge_missing_dir_errors`。
- 纯函数与 IO 分离：`merge` 为纯函数；`load`/`init`/`list` 为 IO。
