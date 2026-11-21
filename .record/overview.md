# 版本 0.2.0 变更报告

- 版本号：0.2.0
- 本版本范围：
  - 需求：R001（支持依赖解析）、R002（支持下载）、R003（支持更新）
  - 问题修正：I001（错误处理与 unlink 目录符号链接缺陷）
- 涉及特性：F001
- 涉及模块：install、local、lib
- 实现总结：新增 `src/install.rs` 模块，实现依赖解析（DFS 拓扑排序 + 循环检测）、包管理器下载/更新（Windows winget / Linux apt）；新增 `once update` 子命令；`once.toml` 模板增加 `[<os>.install]` 段示例。
- 测试结果：依赖解析 4 项单元测试全部通过；`cargo build` 无警告。
