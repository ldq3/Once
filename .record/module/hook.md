# hook

- 模块职责：输出 shell 集成代码（zsh/bash/fish），在 `cd` 进入项目目录时自动切换 PATH。
- 系统架构：被 main 的 hook 命令调用；生成的代码内部调用 `once env --paths`。
- 关键技术设计：捕获基础 PATH（`_ONCE_BASE_PATH`）实现幂等、可逆；zsh 用 `chpwd`、bash 用 `PROMPT_COMMAND`、fish 用 `--on-variable PWD`。
- 接口：`run(shell)`。
- 单元测试：无，靠冒烟测试覆盖。
- 纯函数与 IO 分离：纯输出静态脚本。
