# 版本 0.3.0 变更报告

- 版本号：0.3.0
- 本版本范围：
  - 需求：R1（配置同步）、R2（跨平台识别）、R3（版本管理）、R4（依赖解析）、R5（自动下载与安装）、R6（加入 PATH）、R7（版本更新）、R8（工作目录覆盖）、R9（目录级自动切换）
- 涉及特性：F1（数据模型）、F2（激活安装）、F3（配置同步与 PATH 注入）、F4（版本更新）
- 涉及模块：config、version、info、resolve、download、install、sync、env、hook、update
- 实现总结：大幅重构。废弃旧的 `~/.config/once` 根路径 + 每程序 `once.toml` + winget/apt 模型，改为「管理目录 `<tool>/<version>/`（conf/soft/install.sh/info.toml）+ 全局 `~/.once.toml` + 项目 `./once.toml`」模型；新增 semver 版本匹配、版本化依赖解析、git 拉取配置到 conf/、install.sh 安装到 soft/、`[path]` link/copy 同步、`once env` 注入 PATH（含 MSYS2 路径转换 `C:/` → `/c/`）、`once hook` 目录级自动切换、`once update` latest 归档、`once add` 添加并启用工具、`once enable` 启用（PATH + `[env]` 环境变量）。
- 测试结果：45 个单元测试全部通过；list / install / sync / env / hook / update 冒烟测试通过。
