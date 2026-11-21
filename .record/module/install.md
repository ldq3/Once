# install

- 模块职责：程序本体的下载、安装与更新。解析 `once.toml` 中声明的依赖关系，调用包管理器（Windows winget / Linux apt）执行安装与升级。
- 系统架构：独立代码模块 `src/install.rs`，通过 `crate::get_root_path` 读取项目根目录，不依赖 `local.rs` 的其他逻辑。上游由 `main.rs` 的 `install` / `update` 子命令触发。
- 关键技术设计：
  - 依赖解析：DFS 三色标记拓扑排序，检测循环依赖，返回「被依赖者在前」的安装顺序。
  - 配置读取：`[<os>.install]` 段（`package` + `dependencies`），`dependencies` 缺省为空。
  - 下载/更新：`std::process::Command` 调用 winget/apt，非交互式（自动接受协议）。
- 接口：
  - `pub fn install(programs: &[String]) -> Result<()>`
  - `pub fn update(programs: &[String]) -> Result<()>`
  - `pub fn resolve_dependencies(root: &str, deps_map: &HashMap<String, Vec<String>>) -> Result<Vec<String>>`（纯函数）
- 单元测试：`resolve_dependencies` 覆盖线性依赖、树形依赖、无依赖、循环依赖报错。
- 纯函数与 IO 分离：`resolve_dependencies` 为纯函数；`load_install_config` / `download` / `update_package` 为 IO 操作，二者分离。
