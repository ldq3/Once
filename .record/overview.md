# 版本 0.3.0 变更报告

- 版本号：0.3.0
- 本版本范围：
  - 需求：R1（配置同步）、R2（跨平台识别）、R3（版本管理）、R4（依赖解析）、R5（自动下载与安装）、R6（命令别名）、R7（版本更新）、R8（工作目录覆盖）
- 涉及特性：F1（数据模型）、F2（激活安装）、F3（配置同步与别名）、F4（版本更新）
- 涉及模块：config、version、info、resolve、download、install、sync、alias、update
- 实现总结：大幅重构。废弃旧的 `~/.config/once` 根路径 + 每程序 `once.toml` + winget/apt 模型，改为「管理目录 `<tool>/<version>/`（conf/soft/install.sh/info.toml）+ 全局 `~/.once.toml` + 项目 `./once.toml`」模型；新增 semver 版本匹配、版本化依赖解析、git 拉取配置到 conf/、install.sh 安装到 soft/、`[path]` link/copy 同步、`once alias` 动态别名、`once update` latest 归档。
- 测试结果：43 个单元测试全部通过；list / install / sync / alias / update 冒烟测试通过。
