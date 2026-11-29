# download

- 模块职责：git clone/pull `remote` 配置仓库到 `conf/`。
- 系统架构：被 install 调用。
- 关键技术设计：已有 `.git` 则 `git pull`；否则 `git clone --depth 1` 到临时目录后原子 rename 为 `conf/`。
- 接口：`pull_config(remote, conf_dir)`。
- 单元测试：无（依赖外部 git），靠冒烟测试覆盖。
- 纯函数与 IO 分离：全为 IO（调用外部 git）。
