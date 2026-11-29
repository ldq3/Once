# sync

- 模块职责：`[conf]` 配置同步：把 `conf/` 配置 link/copy 到目标路径，按路径模式识别平台。
- 系统架构：被 install 与 sync 命令调用。
- 关键技术设计：`PathTarget` 展平为「路径 + 方式」；`detect_platform` 过滤非当前平台目标；link 在 Windows 区分目录/文件符号链接；copy 支持递归目录。
- 接口：`run(programs)`；`sync_one(root, name, version_dir)`。
- 单元测试：无（IO），靠冒烟测试覆盖。
- 纯函数与 IO 分离：`flatten_targets` 为纯函数；link/copy 为 IO。
