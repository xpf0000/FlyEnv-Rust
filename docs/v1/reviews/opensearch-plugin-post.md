# OpenSearch 0.1.1 独立实现后审

2026-12-16，osp_post。原版 FlyEnv 工作树干净，固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。审查 FlyEnv-Rust `f4ef9e5bb83be3cb98ccd6221399d37f2e0328cd` 上的未提交改动，包括新增模块、宿主、桥接、插件页面和测试。依据[独立前审](opensearch-plugin-pre.md)、[迁移清单](../modules/opensearch-plugin.md)及[macOS 记录](../evidence/macos/opensearch-plugin.md)。以下 Rust 文件相对 `crates/modules/opensearch/src`。本次只读核对源码与主代理运行证据，未自行运行编译或应用。视觉对照单独审查。

**结论**　首轮发现的旧配置误写、开发模式与 TLS 并发写入、续签后重复键、同版后端归属、停止短路及终端准入范围问题已修复。通过下述 macOS arm64 范围的实现后审。尚缺的系统验证和原版差异见末节，不能据此关闭全部验收项。

## 逐项复核

| 编号 | 源码与复测 |
| --- | --- |
| OSP01–05 | 官方清单、插件资格与延迟激活经宿主 `plugins/services.rs`。撤销请求在等待写锁前通知在途操作，错误返回后释放。核对原版 Module、aside、Index 与 `src/plugins/OpenSearch/Module.tsx` 的 searchEngine 第 4 位、服务与托盘声明、四页顺序、公共版本管理和 Homebrew 单源。初版只在查询包规格时持读锁，现 `application/src/lib.rs` 的 `with_registry` 包含创建或恢复终端。隔离测试确认停用后 `terminal.catalogOpen` 返回 `plugin_unavailable`。 |
| OSP06–07 | `discovery.rs` 复用扫描与版本缓存，区分外层启动脚本及 libexec 内层引擎，跟踪脚本、JAR 等指纹。初版删除 config 链接后可继续写旧目标。修复后重新求实际目录并比对，`discovery/ownership.rs` 覆盖空格与中文、链接删除和换向、引擎替换。 |
| OSP08–11 | `service.rs`、`startup.rs` 沿用进程组监管。要求当前组 PID、精确 JVM 参数与本次新增的 Node started 日志同时成立。旧行、相近 logger、分段输出、截短、轮换、JSON 与敏感字段有断言。移除了并行停止前会提前失败的状态读取。第二次实测重新开启面板后停止主服务，检查面板和引擎端口及登记。 |
| OSP12–15 | `document.rs` 补回 Homebrew 逐文件回退，原版 Config.vue 的外层备用文件被内层同文文件替代时旧修订不可保存。配置换版、日志轮换和确认后清空均重验身份。开发模式写入改为锁忙立即拒绝，避免 TLS 发布后执行排队写入。兼容 disabled 键冒号前空格。页面控制器保留脏草稿、取消重启保留写入，重启限定原实例与代次。 |
| OSP16–19 | 启动仍比对 home 与配置目录，签发前及发布前按配置目录检查 OpenSearch JVM，覆盖不同 home 共享配置的判断。仅允许打开本会话签发且目录身份未变的结果。原版可在开发模式下续签后恢复两组相同安全键，现 `tls/yaml.rs` 先恢复 FlyEnv 标记再合并，回归验证再次开关后只剩一组证书路径且保留历史 DN。另核对签发、有效期、用途、权限、文件冲突、原文备份与清理失败断言。 |
| OSP20–23 | `panel/brew.rs` 只认同版 Homebrew 包，缺失才查 stable 和请求 bottle，外部 Node 限 v22。页面冻结实际运行项，合并重复请求，两阶段各有空闲及总时限，拒绝非法地址及迟到结果。两阶段重读 YAML，区分 TLS、认证与版本失败。原版按端口范围首项请求时可能连到同版其他实例，现 `panel/http.rs` 额外复核该端口回环连接归属 JVM。 |
| OSP24–27 | `panel.rs`、`panel/coordination.rs` 使用请求合并、内核锁和持久代次。停止先失效再回收，包含排队取消及旧代次拒绝断言。伴随进程由宿主独立持有，复用前重验登记、入口、配置、版本与监听者，磁盘 PID 单独不提供信号权限。已复测单停、旧代次拒绝、新代次重开和联停。 |

## 运行证据

核对临时目录 `/tmp/flyenv-phb.BObkFnex/worker/` 的下列日志，主代理确认 `olive2`、`otests`、`oarch`、`onsh2` 总退出码均为 0。嵌套测试不重复计数。

- `olive2` 的隔离宿主测试用时 20.11 秒。已装 OpenSearch 3.9.0 JVM 42960，HTTP 57046、传输 57047，首个 Dashboards Node 43347 监听 5602。复核 `licensing/market_flow/opensearch_flow.rs` 中的插件安装、三份配置读取、YAML 保存与冲突、开发模式往返、HTTP 200、端口回退、复用、单停、重开、联停和撤权断言。
- `otests` 中 OpenSearch 21 项通过，宿主插件 62 项通过，1 项需要原生内存插件 worker 的用例忽略，终端 2 项通过。`oarch` 中 12 项 OpenSearch 控制器测试及插件替换脚本均通过，架构负例被拒绝，生产边界检查通过。早前 `owire` 的协议检查匹配 64 个类型及 530 个方法。
- 首轮 `onsh` 的扩展检查通过，随后构建宿主报 E0599，找不到 `with_withdrawal`，该轮整体失败。复跑 `onsh2` 分别记录扩展检查通过 6.1 秒、Rust 扩展构建通过 48.4 秒。整体通过依据为主代理取得的退出码。

## 差异与待验

- OSP13 原版 store 另存按路径的状态缓存。当前 `Settings.ts` 在会话内按路径缓存，从实际 YAML 重读持久状态。尚未证明原版缓存迁移和重开首帧一致。OSP25 常规平铺配置优先保留原文，嵌套冲突等需要重序列化时，行末注释及注释位置仍可能变化。
- OSP11、27 联停已实测成功路径。双重停止故障、部分失败时已停止 PID 的逐项反馈、宿主异常退出后残留登记、禁用时正在安装或启动的真实进程回收仍需验证。未以磁盘登记接管外部 PID。
- 待补真实多安装同版切换与共享配置 JVM、缓存命中和失效计数、Homebrew 实际安装与撤销、带安全插件的 TLS 启动、系统浏览器、托盘和群控。测试只使用本机既有软件、隔离配置和临时 CA，未触及系统信任。未实测 macOS Intel。
