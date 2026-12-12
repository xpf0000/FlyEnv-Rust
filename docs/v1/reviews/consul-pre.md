# Consul 的原版调查

固定原版 `c39c72d` 在服务治理分类注册 Consul。四个真实标签为服务、版本管理、配置和日志。侧栏开关、启动组和托盘消费同一安装与服务状态。运行时的 Web UI 按当前选中版本的 JSON `ports.http` 生成回环地址，合法端口为 1–65535，缺失、无效或配置无法读取时用 8500。数据目录按绝对程序路径记录在 `flyenv-consul-storage-dir`，默认是 `consul-<major>-data`，切换目标只改变后续启动参数。

| 原版链路 | 迁移验收 |
| --- | --- |
| `Consul` fork、通用版本功能 | Unix 从目录与包管理器识别 `consul version`；Windows 查找 `consul.exe`。版本库有静态包、Homebrew 的 `consul` 与 MacPorts 的 `consul` 版本族。按平台包、可信摘要、实际二进制和安装缓存分别验收。 |
| `initConfig`、Conf 和 Log | 用主版本区分有效 JSON、默认模板及数据；日志原版为共享 `consul.log`。默认单服务器、回环客户端、启用 Web UI。Windows 显式用 BoltDB 避免 WAL 目录 fsync 失败。验证保留旧配置、选中版本、重开、外部文件冲突和轮转日志。 |
| `_startServer`、Base 停止 | 原版传入实际配置、数据、日志、`-bind` 和 PID 文件，普通用户可用。迁移沿用现有前台监管，需从真实启动身份与监听确认就绪。业务停止观察进程退出和端口回收；对新配置预检失败、候选启动晚失败、超时和换代分别验收。 |
| `Index.vue`、`aside.vue`、`setup.ts`、`mcpToolMetadata` | 运行后提供 UI 链接及数据目录操作，侧栏和启动组使用相同目标及数据目录。原版 MCP 注册服务控制、软件查询和安装。MCP 消费者、真实 Finder/浏览器动作、原版同状态对照单独复验。 |

历史 `34b874db` 加入 Web UI 端口解析。`1e1782a4` 把 Consul 优雅停止等待上限从通用 10 秒调整为 60 秒。固定源码的 `consul-stop-test.ts` 验证 16 秒延迟退出、快速退出和超时保留活 PID 及两份登记；`885e2c2b` 删除前的 `service-web-panel-test.ts` 核对运行时按钮及 `ports.http`。两个脚本在独立源码归档、私有 HOME 和 Node 22 均通过。第一遍测试加外层 macOS 进程沙箱时，原版 `ps` 调用被拒绝；复跑用实际系统 `ps` 和专属子进程夹具。

两个真实官方 darwin-arm64 归档按发布方 SHA256 校验。运行固定原版 `initConfig` 生成每个主版本的文件，临时配置仅启用私有回环监听并关闭更新检查。Consul 1.22.7 的 PID 90554、90569 在 TCP 65192、UDP 65196 验证 Web、KV、DNS；2.1.1 的 PID 90625、90638 在 TCP 65328、UDP 65332 重复同一流程。两套都能重启读回各自 KV，PID 文件随退出删除，全部本次 TCP 及 UDP 端口释放。[1.22.7 摘要](https://releases.hashicorp.com/consul/1.22.7/consul_1.22.7_SHA256SUMS) · [2.1.1 摘要](https://releases.hashicorp.com/consul/2.1.1/consul_2.1.1_SHA256SUMS)

使用原版默认单服务器配置时，`SIGINT` 关闭进程及端点后实际退出码为 1。显式启用中断时离开集群后，正常离开返回 0。停止状态必须核对已知 PID、子进程及监听，保留实际退出码和等待上限。[1.22.7 信号处理](https://github.com/hashicorp/consul/blob/v1.22.7/command/agent/agent.go#L258-L287) · [2.1.1 信号处理](https://github.com/hashicorp/consul/blob/v2.1.1/command/agent/agent.go#L258-L287)

```sh
python3 tests/parity/verify-original-consul.py --original FLYENV --node NODE22 --consul CONSUL_1 CONSUL_2 --historical
```

## macOS 已安装 Consul 独立前审

**APPROVED**。审查人 `/root/consul_pre`，行为 `consul.server-lifecycle`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，本项目基线 `660f843`。先从原版独立提取 C1 至 C8 并发送给主审，再对照本页及 [Consul 模块](../modules/consul.md)。主审已接纳下列处置，包括补核的版本点击语义、目录目标及 Homebrew 重链接边界。批准开始实现已安装版本的普通用户路径。正式入口、系统实测、同状态视觉比较与独立后审仍需完成。

以下路径相对原版 `src/`。

| ID | 原版行为与验收处置 |
| --- | --- |
| C1 注册与页面 | REUSE。渲染端 `components/Consul/{Module.ts,aside.vue,Index.vue}` 注册服务治理第 3 项、服务及托盘。侧栏隐藏、当前版本、运行指示和分组开关沿用 `core/ASide.ts`，区分加载、忙、待选与未安装。四页按服务、版本管理、配置、日志排列。`core/Module.ts` 在会话内记忆标签，缺当前版本时转版本管理。原版 `ServiceManager/index.vue` 的版本文字点击只发事件，Consul 未订阅，不能把它记为原版切换入口。 |
| C2 扫描与行操作 | REUSE。`fork/module/Version` → `Consul.allInstalledVersions` → `fork/util/Version.ts`。系统目录、which、自定义目录、AppDir 和匹配 Cellar 共享目录枚举。按 bin 去重，保留同版不同路径。`consul version` 成功输出从 v 后取 2–5 段数字，按数值降序。沿用文件身份与成功结果缓存。异常行保留诊断并禁止启动。复核刷新时运行身份、当前 path 与 version，原选择失效时回退首个有效版本。服务表需核对自定义目录、刷新、路径、备注、环境、别名、服务和更多操作。 |
| C3 独占切换和数据目录 | REUSE。`core/Module/{Module,ModuleInstalledItem}.ts` 合并并发启动，旧版未停成功或请求过期禁止继续切换。侧栏和组共用生命周期，后台保留非交互意图。`292a6cb0` 修正 `aside.vue` 的 startExtParam，按**本次目标**的 bin 和主版本查目录，不能取上个选中版本。默认同主版共用数据，覆盖按 bin 保存。运行中选择新目录只供下次启动，取消或失败保留原值，验证跨应用重开。 |
| C4 工具区与 Web | REUSE。`34b874db` 的 `Index.vue` 用任一已装行运行控制整个 tool-left。停止后隐藏 Web 图标、目录定位和编辑。点击重读当前主版配置，以 `Number(ports.http)` 检查整数范围，覆盖数字字符串、无字段、坏 JSON、0 和 65536。只生成 `http://127.0.0.1:<port>/ui/`，回退 8500。原版渲染与新版需同数据、尺寸、语言、主题核对运行和停止两态，验证焦点、键鼠及长路径截断。 |
| C5 配置 | REUSE / ADAPT。`Config.vue` 与启动共用 `initConfig`。缺 `consul-<major>.json` 时同时写入 JSON 和 `.default`，原 JSON 存在而模板缺失不补造。Conf 仅显示源码，底部定位、保存、默认、导入及另存。核对 ⌘S、5 MiB 导入上限、另存 conf、默认或导入只改草稿。原版变更落盘后对正在运行的版本延迟 800 ms 发起重启。原生保存绑定文档修订和对应实例，重启失败单独报告，防止迟到结果覆盖新版本。 |
| C6 启动 | ADAPT。`4ce79270` 使用 `serviceStartSpawn`，普通用户直接运行目标 bin 的 `agent`，分别传配置、数据、共享日志、bind 和 pid-file，cwd 为 bin 父目录。原版 `shared/network.ts` 优先物理 IPv4，再取候选，最终回环。私有测试绑定回环，不能据此宣称已验局域网。保留现有进程监管，检查 PID、真实监听、leader、DNS、Web 与 KV。原版初两秒退出附本次 stderr，启动日志按完整版本分开。旧错误不能污染本次诊断。 |
| C7 停止 | REUSE / ADAPT。`Base` 在 macOS 按应用、模块和版本的 PID 候选与版本路径核验归属，Consul 没有进程名兜底。向已确认目标发 SIGINT，按 `1e1782a4` 等待最多 60 秒。确认退出后仅清本人登记，核对监听释放。超时、进程查询失败或身份不明不得误清仍存活的登记或续启。覆盖快速退出、16 秒延迟、超时重试和跨版本切换。 |
| C8 日志及共享消费者 | REUSE。`Logs.vue` 使用跨版本单一 `consul.log`。缺文件禁用，存在时只读跟随、定位、刷新和清空，离页释放监听。实际验证需核对当前文件身份、轮转及清空结果。`c9264299` 的 getConfigFiles 缺版本返回空，有版本返回 config 和 default，getLogFiles 始终返回 log。托盘、MCP 生命周期、查询、安装以及软件来源按各自入口单独验收。 |

**共享副作用的归属。** 原版 `fork/module/Base/index.ts` 的 `_linkVersion` 可在启动前异步调用 Homebrew unlink 和强制 link。此操作会改变系统包链接，单列到公共包管理器与授权验收。已安装服务按已核验的绝对程序路径启动，隔离测试禁止改动用户 Homebrew。此次审查只覆盖 macOS，无第三方软件构建。

**独立证据边界。** 本次只读核对原版、提交差异和测试断言。除本页上方已有的复跑记录，还读取 `c1e56ebc` 的 `scripts/service-start-diagnostics-test.ts` 及 `043533fa` 的 `scripts/module-lifecycle-single-flight-test.ts`。后者和 `service-web-panel-test.ts` 在 `885e2c2b` 被删除。历史并发测试要求只启动首个目标、忙时阻止操作、终态释放，原版 Web 脚本只断言源码接线。未独立运行这些脚本。当前 `tests/parity/verify-original-consul.py` 直接运行原版配置初始化，再由夹具启动服务，使用自选数据目录、cwd 和回环地址，日志只检查 `consul*.log` 非空。由此尚不能判定完整原版启动链、默认目录、页面实际读取的日志文件及系统浏览器已通过。
