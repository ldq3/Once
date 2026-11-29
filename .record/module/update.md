# update

- 模块职责：版本更新：归档 `latest` → 版本目录并新建 `latest`。
- 系统架构：被 main 的 update 命令调用；依赖 config/version。
- 关键技术设计：`rename latest → 目标版本目录`；新建 `latest` 并复制 `info.toml`/`install.sh`；版本号输入支持 semver（`2.4.0`）或目录名（`2-4-0`）。
- 接口：`run(tool, version)`。
- 单元测试：`parse_version_input`（点/横线/拒绝 latest/非法）。
- 纯函数与 IO 分离：`parse_version_input` 为纯函数；`run` 为 IO。
