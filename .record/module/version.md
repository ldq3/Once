# version

- 模块职责：版本目录名（`latest` 或 `X-Y-Z`）与 semver 约束的解析、匹配与选择。
- 系统架构：被 resolve 与 update 调用；依赖 `semver` crate。
- 关键技术设计：目录名仅核心三段用 `-` 分隔，预发布保留自身 `.`/`-`，构建用 `+` 前缀；裸完整版本号显式加 `=` 强制精确（规避 semver crate 对无操作符版本的 caret 默认）；连字符区间 `X.Y.Z-A.B.C` 转 `>=X, <=A`；`x`/`X` 通配转 `*`。
- 接口：`VersionDir::parse`/`dir_name`/`is_latest`；`VersionSpec::parse`/`matches`；`select_version()`。
- 单元测试：目录名往返（含预发布/构建）、约束匹配（精确/区间/^~/通配/预发布）、选择最高版本。
- 纯函数与 IO 分离：全部为纯函数。
