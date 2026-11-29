# alias

- 模块职责：把 `info.toml` 的 `bin` 输出为 shell alias 定义，供 shell `eval` 使用。
- 系统架构：被 main 的 alias 命令调用。
- 关键技术设计：别名名为 bin 路径的文件名；路径统一转正斜杠；按 shell 输出不同语法（bash/zsh、fish、PowerShell）；从 `--shell` 或 `$SHELL` 探测。
- 接口：`run(shell)`。
- 单元测试：无，靠冒烟测试覆盖。
- 纯函数与 IO 分离：`emit_aliases`/`detect_shell` 为纯逻辑；`run` 为 IO（读配置与 info.toml）。
