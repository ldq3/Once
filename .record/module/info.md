# info

- 模块职责：`info.toml`（`dependence`/`remote`/`bin_dir`/`path`/`env`）的结构定义与加载。
- 系统架构：被 resolve/install/sync/env 调用。
- 关键技术设计：`PathTarget` 为 untagged 枚举（字符串/表/数组），`Array` 排在 `Table` 之前以规避 serde 结构体从序列反序列化的歧义；`load_optional` 在文件缺失时返回空 Info。
- 接口：`Info::load`/`load_optional`；`Dependency`、`PathTarget` 结构。
- 单元测试：完整与最小 info.toml 解析。
- 纯函数与 IO 分离：结构体为纯数据；`load`/`load_optional` 为 IO。
