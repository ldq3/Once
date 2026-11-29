# resolve

- 模块职责：版本化依赖解析：版本选择、依赖收集、拓扑排序、循环检测、latest 版本确认。
- 系统架构：被 install/sync/alias 调用；依赖 config/info/version。
- 关键技术设计：三色 DFS 拓扑排序检测循环；`collect` 以 `graph.contains_key` 防重入收集依赖图，`topo_sort` 做最终排序；`latest` 未命中时通过回调确认具体版本号。
- 接口：`resolve() -> Vec<Resolved>`；`resolve_version()`；`list_versions()`；`topo_sort()`；`confirm_stdin()`。
- 单元测试：topo 线性/树/无依赖/循环；resolve_version 精确/区间/latest/确认；resolve 线性/循环/latest 依赖。
- 纯函数与 IO 分离：`topo_sort` 为纯函数；`collect`/`resolve_version` 为 IO（读目录与 info.toml）。
