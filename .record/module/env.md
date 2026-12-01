# env

- 模块职责：把各激活工具的 `bin_dir`（相对 `soft/` 的目录列表）输出为 PATH 注入脚本，供 shell `eval` 使用；`enable` 额外导出 `info.toml` 的 `[env]` 环境变量（变量名自动转大写）。
- 系统架构：被 main 的 env/enable 命令调用；依赖 config/resolve/info。
- 关键技术设计：按拓扑序收集各工具与依赖的 `soft/<bin_dir>` 绝对路径并去重；按 shell 输出不同语法（bash/zsh 用 `:`、fish 用列表、PowerShell 用 `;`）；`--paths` 只输出冒号分隔的纯路径（供 hook 拼接）；`[env]` 值支持 `$SOFT` 占位符（展开为 `soft/` 的 Windows 绝对路径）；在 MSYS2/Cygwin 下，仅 POSIX shell（bash/zsh/fish）把 PATH 路径转成 POSIX（`C:/...` → `/c/...`），pwsh/powershell 保持 Windows 路径；`detect_shell` 在无 `SHELL` 时靠 `PSModulePath`/`PSHOME` 自动识别 PowerShell。
- 接口：`run(shell, paths)`；`enable(shell)`。
- 单元测试：无，靠冒烟测试覆盖。
- 纯函数与 IO 分离：`collect_bin_dir`/`collect_env`/`emit_*`/`detect_shell` 为纯逻辑；`run`/`enable` 为 IO（读配置与 info.toml）。
