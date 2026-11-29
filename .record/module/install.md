# install

- 模块职责：激活安装编排（解析 → 下载 → install.sh → 同步）与 `new` 脚手架。
- 系统架构：被 main 的 install/new 命令触发；调用 config/resolve/download/sync。
- 关键技术设计：按拓扑序逐项安装；`install.sh` 以版本目录为 cwd 用 `sh` 执行；先建 `soft/` 再跑脚本；随后调用 `sync::sync_one`。
- 接口：`run(programs)`；`new(tool)`。
- 单元测试：无（IO 编排），靠冒烟测试覆盖。
- 纯函数与 IO 分离：全为 IO。
