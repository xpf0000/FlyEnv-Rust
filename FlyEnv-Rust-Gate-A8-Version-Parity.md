# FlyEnv-Rust — Gate A8: Version Discovery & Cache Parity

## 本地 Codex 执行任务（修订版）：版本查询、扫描与持久化缓存对齐

**目标仓库：** FlyEnv-Rust  
**行为基准：** 原版 FlyEnv 的实际版本查询实现、历史修复及回归测试  
**技术栈：** Native Shell TSX + Rust  
**任务性质：** 版本查询专项迁移，不再包含服务启停架构对齐。  
**执行顺序：** A8.0 → A8.1 → A8.2 → A8.3 → A8.4 → A8.5。

> 本文件完整替代此前的 Gate A8: Core Behavior Parity 任务。此前 A8 中关于进程身份、服务实例登记、启停调度、伴随进程、进程树回收及 Helper 的专项对齐任务，本轮全部延期。不要同时执行旧版任务书。

---

## 0. 背景、目标及范围

FlyEnv-Rust 已完成 PoC Gate 0–6、架构重构 A0–A6 和 A7 加固。A7 已建立 InstallationProvider、按需激活、扫描并发限制、进程内探测缓存、命令超时及 Application Admission。本轮在现有工程底座上继承原版 FlyEnv 已经验证过的版本查询业务规则和性能优化。

**Align first. Optimize second. 先对齐，再优化。**

本轮必须交付：

1. 完整对齐已安装版本的发现、查询、解析、去重、排序、来源识别、刷新和状态同步。以原版实际调用链为准，不将 `--version` 等同于完整版本查询体系。
2. 继承原版两级缓存：按模块的已安装版本列表缓存，以及按二进制文件指纹与解析规则的探测结果缓存。
3. **持久化版本探测缓存是硬性要求。** 重启应用后，未变化的软件应命中缓存并跳过实际版本探测。不能以进程内缓存或生成一个 JSON 文件代替实际产品路径验证。
4. 保留 A7 已验证的并发去重、代次保护、命令执行上限、按需初始化和数据隔离等增强。对原版与新版差异逐项记录依据与证据。
5. 复用现有版本列表、公共 UI 和模块接口，避免为每个软件重复实现扫描、查询与缓存管理。

### 0.1 用户已明确决定：服务启停本轮保持现状

- 保留现有 `OwnedProcess`、`OwnedService`、Supervisor、私有控制管道、Nginx `daemon off` 等启动和监管方式。不得将现有前台监管模式改回原版独立 daemon 模式，也不要求本轮建立多种服务启动策略。
- 不开展原版 `ServiceProcess`、`ServiceLifecycle`、进程身份/代次、PID 快照、服务实例注册表、伴随进程、启停/重启调度、停止确认、PID 文件处理的专项对齐或重构。
- A7 Review 中的 Stopping 观察等服务相关问题，登记为后续独立任务，不是本轮实施或验收项。此前 A8 中的服务对齐矩阵、服务生命周期契约等不再是本轮交付要求。
- Linux 低端口、Helper 接入、提权、Windows 服务进程树等工作继续延期；不得为本轮改变宿主权限或启动系统 Helper。
- 允许为版本查询作最小必要的集成：版本列表缓存失效/刷新、扫描取消与超时、安装/卸载完成后的刷新通知、正常退出时缓存 flush。不得借这些集成改变现有服务启动命令、停止策略、所有权、状态机或退出资源清理语义。
- 现有 Nginx/Redis 启停、配置、日志和终端只作为不退化回归检查。既有缺陷应明确记录，不能冒充本轮新增问题，也不能用它们扩大本轮范围。若本轮改动造成回归，修正本轮改动。
- 如此前旧版 A8 已经部分执行，先用 `git status`、`git log`、`git diff` 区分已完成的版本工作、服务工作与用户修改。不要自动回退提交、删除用户改动或重写历史。保留已完成且可用的版本工作；服务相关未完成任务停止推进，记录现状及是否需要用户另行决定恢复。

### 0.2 版本查询的具体范围

本轮面向原版的 **已安装版本发现及查询体系**，同时处理与其直接关联的安装、卸载、在线列表已安装标记和刷新行为。不是全面重写在线版本目录、下载器或包管理器；不是提前迁移 Node.js、PHP、Java 等业务模块。公共能力以 Nginx 和 Redis opt-in 切片验证，原版其他模块用于调查公共规则及特例、建立未来迁移依据。原版支持但未迁移软件的专属规则，清楚记录为后续模块工作，不伪造完成。

不得机械复制 Electron IPC、Electron Store 或 Worker 池。继承原版行为及工程经验，以适合 Rust 的实现落地；不得以更漂亮的架构为理由省略已经验证过的优化和边界行为。


## 1. 工作环境与必读资料

### 1.1 仓库与基线

- 目标仓库：https://github.com/xpf0000/FlyEnv-Rust
- 原版参考：https://github.com/xpf0000/FlyEnv
- A7 Review 基线：`b1120addd7738d4a38a7bac81f7640d8bc43efa9`
- A6 基线：`6c971095ed50b8ef5f79788bfd0099d3f2278ede`
- 原版 Review 参考：`c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`
- A7 Review 时远端 CI 已通过：`https://github.com/xpf0000/FlyEnv-Rust/actions/runs/48537679464`。这是历史基线，不代表本轮结果。

以上 SHA 用于定位证据，不要求回退。开始时记录两个仓库实际 HEAD、分支、工作树、工具链、平台及可用测试环境。优先使用相邻 `../FlyEnv`，如不存在，定位现有 checkout 或将公开原版获取到独立参考目录。原版仅作只读参考，不得修改其源代码、配置或真实用户数据。不要覆盖用户未提交改动、重写远程历史或自动 push。若原版不可访问，记录阻塞，不得将猜测标记为对齐。

### 1.2 必须使用的 Skills

阅读并实际遵循现有：

- `.agents/skills/nsh/SKILL.md`
- `.agents/skills/nsh-design-guides/SKILL.md`
- `.agents/skills/ohmyrust/SKILL.md` 及相关 references
- `.agents/skills/flyenv-module-boundaries/SKILL.md`
- `.agents/skills/flyenv-migration/SKILL.md` 及相关 references

读取原版 `AGENTS.md`、`.codex/skills/flyenv-module-boundaries/SKILL.md`、相关失败边界规范、开发文档及测试入口。用实际命令帮助和已安装工具确认 ohmyrust/NSH 参数，不得猜测命令或掩盖失败。

### 1.3 新版必读代码与文档

- `AGENTS.md`、`README.md`、`docs/DEVELOPMENT.md`。
- `docs/architecture/` 的架构、回归、模块接入及 Helper/Plugin 文档；`docs/architecture/a7/` 下的 `FINAL-REPORT.md`、`REGRESSION-REPORT.md`、`LEGACY-ALIGNMENT.md`、各 Gate 和 A7.0 调查证据。
- `crates/application/src/{admission,registry,routes,composition,lib}.rs`；`crates/module-api/src/`；`crates/platform/src/{command,scan,process}.rs` 中的版本探测；`crates/shared/`；`crates/core/src/{download,package_manager}/` 中与版本刷新有关的入口。服务及终端代码只需核查与版本查询的交界和回归范围。
- `crates/modules/{nginx,redis}/`，及其现有工作流、真实进程与文件安全测试。
- `src/core/Module/{LazyService,ModuleInstalledItem,ModuleStaticItem}.ts`、`src/core/AppModules.ts`、`src/app/{Bootstrap,Composition,Lifecycle}.ts`、`src/components/{ServiceManager,VersionManager,Terminal}/`、`src/modules/{Nginx,Redis}/`。
- `contracts/bridge.json`、`src/bridge/`、模块 contract、`scripts/check-architecture.py`、`scripts/check-wire.py`、`.github/workflows/architecture.yml`。
- 既有 `scripts/verify-workflow.py`、`scripts/verify-redis.py`、`scripts/measure-architecture.py`、`tests/architecture/scheduling.mjs` 及相关测试。

### 1.4 安全与数据边界

全部新增实机测试使用独立绝对路径 `FLYENV_POC_HOME`、独立配置/PID/日志/数据目录、回环地址及临时非特权端口。原版实际数据和已有系统服务不得被修改或停止；不得根据进程名、端口、可执行文件路径或历史 PID 就认领/杀死不属于本次实例的进程。不要使用全局 killall/taskkill 模糊匹配、任意 root shell、自动修改 hosts/证书/权限或安装/卸载系统软件。只执行已经授权且可隔离验证的操作。涉及现有 Go Helper 的系统安装、权限授权、生产数据迁移等危险动作必须单独取得授权；可先用契约与受控 fixture 验证，不得把 fixture 当作系统实测。

## 2. Gate A8.0 — Legacy Version Discovery Audit

先调查再实施。A7 的原版调查是起点，而非完整对齐证明。追踪原版 UI/应用启动/托盘/MCP 等真实消费者 → 版本列表缓存与刷新 → 模块扫描 → 二进制缓存 → 实际外部命令 → 版本解析、UI 同步与失败处理。不要求本轮迁移托盘、MCP 或启动组功能。

### 2.1 原版版本扫描调查入口

| 路径（原版仓库） | 必须研究的内容 |
|---|---|
| `src/fork/module/Version/index.ts` | 多模块扫描、惰性加载、失败隔离、批量发现 |
| `src/fork/module/Base/index.ts`、`src/fork/Fn.ts` | 公共版本发现/目录枚举/候选验证，调用实际模块方法 |
| `src/fork/util/{Version,Dir,BrewFormula,PATH.win,Linux,BinVersionCache}.ts` | 路径、文件类型、版本探测、平台规则、缓存接入 |
| `src/fork/module/{Nginx,Redis,Node,Node.win,Php,Php.win,Java,Python,GoLang,Brew,MacPorts,Sdkman}/` | 实际扫描源、版本解析、软件特例及语言模块差异 |
| `src/main/core/ServiceVersionManager.ts` | 已安装版本列表缓存、缓存只读/缺失刷新、批量请求、安装后更新 |
| `src/main/core/{BinVersionCacheStore,BinVersionCachePersistence,BinVersionCacheBridge}.ts` | 持久化、schemaVersion、并发、revision、防抖、flush、错误降级 |
| `src/fork/BinVersionCacheClient.ts`、`src/shared/BinVersionCache.ts` | 指纹、协议、序列化、校验、失效 |
| `src/render/core/Module/{Module,ModuleInstalledItem,ModuleStaticItem,ModuleHomebrewItem,ModuleMacportsItem,ModuleSdkmanItem}.ts` | 已安装列表、选中版本、刷新去重、来源及安装联动 |
| `src/render/store/brew.ts`、`src/render/components/{ServiceManager,VersionManager}/` | 显示策略、批量检测、路径/备注、静态安装状态、刷新 |
| `src/main/{Application,Launcher}.ts`、`src/main/core/lazy/` | 启动加载、缓存 flush、延迟运行时、版本消费者 |

追踪原版中每种实际参与扫描的来源及支持平台，包括 PATH、FlyEnv 管理目录、用户自定义路径、Homebrew/兼容包管理器、MacPorts、SDKMAN、语言版本管理器等。具体哪些属于公共扫描规则，哪些只属于某个模块，以原版源码为准。不要为了本轮范围而实现未迁移软件的全部包管理功能。

### 2.2 历史修复与测试调查

- 用 `git log -- <path>`、`git log -S '<symbol>' --all -- <path>`、`git blame`、`git show <sha>` 追踪版本查询、缓存、目录/环境解析、扫描并发与刷新相关修复。`53800878`、A7.0 scheduling 调查是起点；继续定位实际相关测试及后续修改。不要调查与版本查询无关的服务启停历史。
- 从原版 `package.json`、`scripts/`、`test/`、CI、docs 找到真实测试入口。对已删除历史测试，保留最后存在的 SHA 和相关断言。能安全运行的原版测试实际执行，不能运行的说明原因；区分读取、fixture、OS 与性能测试。
- 在当前工作树建立基线：候选来源、探测命令、列表查询与重复刷新、跨进程重启丢失缓存、并发扫描、文件替换、扫描预算。实际确认是否仍存在问题，不人为制造假失败。记录冷启动、列表可用时间和命令调用次数，留作最终对照。

### 2.3 行为矩阵

只建立 `docs/architecture/a8/VERSION-DISCOVERY-PARITY.md`，不建立服务对齐矩阵。每行对应一个可独立验证的版本查询行为：

`行为 ID | 原版 SHA/路径/符号 | 调用链与实际效果 | 平台/模块 | 历史修复/测试 | 当前表现 | 迁移策略 | 新版位置 | 回归证据 | 行为状态 | 验证状态`

行为状态使用 ALIGNED（等价）、ADAPTED（实现不同但语义等价）、SUPERSEDED（有证据的更强实现）、MISSING、BLOCKED、NOT APPLICABLE；对尚未迁移软件的专属规则另标 DEFERRED 并说明责任。不得把缺失的公共能力标成 DEFERRED 来规避验收。验证状态独立记录 OS_VERIFIED、FIXTURE_VERIFIED、COMPILE_ONLY、NOT_RUN、FAILED，并注明平台。原版不同模块的适用规则不得强行合并为一个全局策略。

交付：`BASELINE.md`、`LEGACY-ALIGNMENT.md`、`VERSION-DISCOVERY-PARITY.md` 初版、基线数据及 `GATE-A8.0.md`。


## 3. Gate A8.1 — Version Discovery Parity

目标：完整继承原版发现、识别及安装项语义。

- 逐项调查原版候选目录、PATH 解析、安装目录、系统包管理器、FlyEnv 自己的管理目录、自定义扫描目录、别名/软链接、平台路径标准化、Windows 大小写及可执行文件扩展、架构及模块特例。
- 对齐实际支持的 Nginx/Redis 扫描路径、来源、过滤、版本命令与解析、版本排序、去重、真实路径、PATH 优先级、别名、已选择版本、备注、删除/升级后的刷新。Redis 最小验证切片未覆盖的正式业务由矩阵区分；可在本轮补齐其公共扫描所需规则，不迁移 Redis Commander 等业务。
- 版本探测与安装来源相分离，模块提供特有规则，公共层负责已验证的扫描原语。不要把 Homebrew/目录枚举在每个新模块复制一次，也不要强制所有软件使用 Nginx 的版本格式。
- 原版语言模块可能同时拥有项目服务能力；不能简单依据 `isService` 名称划分扫描策略。保留 A7 InstallationProvider、CheckProvider 与 ServiceProvider 独立的设计。
- 每次真实刷新重新发现候选并检查存在性；持久化探测缓存不等于永远复用旧安装列表。不可读路径、坏链接、探测失败、错误输出、软件消失、用户修改目录及 PATH 均要按原版行为处理；安全相关增强保留。

验收：逐一对照适用的原版 Nginx/Redis 扫描规则，测试真实安装项及隔离 fixture 的路径、来源、别名、版本排序、重复、非法输出、缺失及路径变化。保留当前选中版本、备注、配置路径等关联状态；不改变服务运行策略。对未迁移模块专属扫描规则记录未来接入方式，不虚构支持。

交付 `GATE-A8.1.md`、版本查询契约初版、行为矩阵更新及实际扫描证据。

## 4. Gate A8.2 — Installed Version List & Refresh（第一层缓存）

参考 `ServiceVersionManager.ts` 与前端 `Module.fetchInstalled` 的调用链，落实按模块的已安装列表缓存和统一刷新入口：

- 单模块查询、批量查询、只读缓存查询、缺失按需加载、明确强制刷新；同模块并发扫描合并，互不依赖的模块失败隔离。
- 区分“未扫描”“扫描成功为空”“扫描失败/未知”“已缓存但需刷新”。不要将错误或过期数据当成真实空列表。对照原版具体返回语义并记录任何有依据的增强。
- 安装、卸载、升级、自定义目录、PATH/环境变化、外部 Shell 操作完成时，按原版规则触发相应模块刷新与缓存失效；刷新失败不能覆盖已知操作结果或触发重复安装。
- 允许未来 UI、MCP、托盘和启动组读取共享列表/状态，不分别发起昂贵扫描。仅实现当前公共接口及可验证消费者，不新增整个 MCP 或 Tray 业务。
- 继承原版启动阶段实际扫描哪些模块、哪些延迟/按需、哪些批量查询的语义。A7 的按需激活如果提供等价或更强用户体验应保留，不机械恢复 Electron 的全部进程池/启动策略；对比真实 UI 初始列表、侧栏操作与启动性能证明不退化。

检查已有 `InstallationProvider`、`ModuleClient`、`InstallationsController` 和模块扫描实现。优先建立一个清楚的共享列表 owner 与查询/刷新契约，而不是前端、后台各自保留多个互不一致的权威列表。具体结构依原版调用链与现有工程边界决定。安装项列表的刷新不得被误当成服务状态刷新，也不得改变正在运行的服务及其资源归属。

验收：缓存只读零探测；缺失按需扫描；同模块请求去重；独立模块失败不影响其他模块；旧查询迟到不覆盖新列表；空列表和失败正确区分；安装/卸载或路径变化后的列表及静态安装标记正确刷新；现有选择与备注语义不退化。

交付 `GATE-A8.2.md`、版本查询契约和矩阵更新、批量/单模块刷新证据。

## 5. Gate A8.3 — Persistent Version Cache（必须完成）

目标：完整继承原版已验证的二进制版本探测持久化优化，使应用重启后未变化的二进制真正跳过版本命令。原版 `BinVersionCacheStore`、`BinVersionCachePersistence`、`BinVersionCacheAccess`、Bridge/Client/Shared 契约与相关测试为基准。

### 5.1 持久化语义

- 继承规范路径、文件大小、修改时间、Windows 路径/大小写规范化及实际缓存值校验。保留 A7 Unix dev/inode/ctime 等更强的文件指纹、不同 parser rule 隔离、探测前后指纹一致性及并发去重。Windows 文件身份/时间精度按原版和实际 OS 能力验证，避免误将不同文件认成同一个。
- 缓存键包含会影响探测结果的实际解析语义；原版某些模块可能返回不止版本字符串，调查实际类型及校验，不把未来需要的结构数据强行压成通用字符串。探测结果的格式/解析规则升级必须有明确失效机制。
- 只缓存有效、成功且仍对应当前文件指纹的结果。失败、取消、未知、空值或探测期间替换的文件不得写成有效缓存；命中前重新确认当前文件与数据校验。不得使用缓存授权运行/停止/卸载未知二进制。
- 持久化文件位于新版独立受管数据目录。使用 schema 版本、有界读取、原子写入、适当权限、并发访问/所有权保护和错误降级。不得读写原版实际 `bin-version-cache` 文件，除非另行明确授权并验证兼容性；本轮对齐行为，不强制兼容旧存储字节格式。旧版缓存导入如非本轮必要，记录后续迁移策略即可。
- 对齐原版加载 ready、写入防抖（原版默认 2000ms，具体实际值由源码确认）、save-in-flight、dirty/revision、flush、保存期间新增条目与失败重试语义。若使用不同落盘机制，证明行为和 I/O 开销等价或更好。
- 持久化 owner 应归当前应用数据根或等价明确上下文，而非隐式跨根共享全局可写文件。现有 `platform/scan.rs` 的进程内缓存应统一纳入新方案，不维护两套互相不一致的探测缓存。保留合理的容量/内存边界；若调整 A7 的 256 项容量目标，以原版实际版本数与测量依据决定，确保多模块不出现不必要的抖动。
- 应用正常退出要 flush 已接纳的有效缓存；与 A7 Admission 排空和关闭任务协调，缓存写入不能绕过关闭约束或导致无限等待。落盘失败不应抹去已经成功的业务操作，按原版降级/诊断行为处理，现有服务及终端资源清理优先。仅增加缓存所需的 flush 接入，不重新设计退出或服务生命周期。异常退出可丢失尚未持久化的缓存，但不能留下不可恢复的半写文件；下次启动正常降级。
- 缓存损坏、未知 schema、缺失、权限错误、磁盘写入失败、并发保存及退出 flush 都应有明确恢复策略。不要为了缓存失败清空其他用户配置或删除目录。诊断不得包含凭据、环境变量秘密或完整敏感命令。

### 5.2 强制跨进程测试

以下测试必须实际跨两个独立进程或真实应用重启完成，不能只创建两个指向同一进程内存的对象：

1. 空缓存，实际启动探测程序，记录探测次数，持久化，正常退出。
2. 新进程同一数据根，文件未改变，读取缓存、命中，探测次数不增加。
3. 修改/替换文件（包括同名、同大小及时间戳边界）、删除、软链接目标改变、解析规则改变，必须产生正确失效或重新探测。
4. 改变 PATH 或自定义扫描目录，已安装列表刷新，不能将已消失的缓存条目显示成已安装。
5. 多模块同候选并发、不同解析规则，验证共享或隔离正确；多个数据根独立。
6. 保存进行中写入新 revision，最终持久化包含应保留的数据；模拟写入失败、下次重试、缓存损坏、未知 schema、异常终止及正常退出 flush。
7. 用真实 Nginx 和 Redis 的扫描入口（Redis 仍使用 opt-in 验证入口）做同目录重启验证，证明持久化优化实际接入产品路径，而非仅独立缓存测试通过。

使用测试专用计数器、可控探测程序和实际探测日志，区分候选枚举、指纹命中、版本命令执行次数；不要将未执行模块、测试预设返回值或操作系统缓存当作版本缓存命中。

### 5.3 性能实测

对照 A7 同机器、同版本构建模式、同软件集合、同数据根策略、同操作序列；分别比较 A7 冷/重复启动、A8 无持久化缓存的首次运行、A8 有持久化缓存的后续独立启动。交替测量顺序，保留原始样本、环境、次数、中位数和异常值；建议至少五轮，环境不足如实记录。记录首窗可见、首个已安装列表可用、模块扫描完成、实际版本探测次数、命中/失效次数与比例、落盘次数/耗时、空闲 CPU/RSS；如原版可在同等范围安全对照，额外记录原版数据，不将完整原版和单切片的差值误归为缓存收益。

**硬性功能验收：** 跨重启不变候选的版本探测实际被跳过；变更候选重新探测；真实产品扫描结果保持正确；并发保存和正常退出不丢失已接纳缓存。性能收益以实测为准，不预设百分比、不捏造数据。若实际探测次数没有下降，必须定位原因并修复，不得仅凭 JSON 文件存在宣称完成。

交付 `GATE-A8.3.md`、持久化设计说明、真实跨进程证据、性能原始数据与版本行为矩阵更新。

## 6. Gate A8.4 — Scan Scheduling, Timeout & Integration

保留 A7 两个扫描许可、代次失效、指纹缓存、命令执行期限。核对原版扫描/单候选超时和失败处理，记录选择的预算语义。修复 A7 Review 指出的预算漏洞：若公共层承诺 30 秒预算，排队、遍历及具体外部命令须共享剩余预算（单命令取自身上限与剩余预算的较小值），撤销/超时后的 OS 工作也要有界回收。对于不可中断内核 I/O 明确未知结果和所有权，不承诺虚假的硬实时保证。

验收：真实候选与 fixture 对照、不同扫描来源/路径变化/重复/非法版本、并发合并/独立失败、安装/卸载刷新、旧扫描迟到结果不覆盖新状态、批量和只读缓存行为、剩余预算及超时后的真实进程回收。记录原版实际扫描行为和新版差异，不得只测一个 PATH 上的 Nginx。

上述剩余预算及取消只针对扫描/版本探测命令，不改变服务启动或停止的命令、超时和策略。检查原版版本查询调度与 A7 的现有行为，避免为了对齐而恢复无意义的全模块同步扫描。

将两级缓存接入现有应用启动、模块激活、手动刷新、版本列表、安装及卸载后的刷新链。确认正常退出 flush 与现有 Admission 的组合不会改变已有服务资源回收行为或引入新的无界等待。更新 `VERSION-DISCOVERY-CONTRACT.md`，明确缓存 owner、查询模式、失效条件、并发、失败和退出语义。

交付 `GATE-A8.4.md`、完整版本查询契约、真实集成及预算测试证据、矩阵更新。

## 7. Gate A8.5 — Integration, Regression & Acceptance

### 7.1 综合验收

| 类别 | 必须验证的结果 |
|---|---|
| 原版行为对照 | 版本发现、查询、来源、过滤、排序、PATH、alias、自定义目录及刷新规则有证据 |
| 第一层缓存 | 按模块查询、批量、只读、缺失按需刷新、显式刷新、失败隔离 |
| 第二层缓存 | 真实跨进程重启命中、探测跳过、失效、降级、并发保存及退出 flush |
| 调度 | 代次保护、重复查询、扫描预算、取消及短命令回收不退化 |
| 真实 Nginx | 扫描及重启缓存命中；下载安装、卸载、配置、HTTP、日志、启停等已有工作流不退化 |
| 真实 Redis opt-in | 版本查询与缓存复用；RESP、独立配置、日志及双服务隔离既有验证不退化 |
| A7 回归 | 按需初始化、64 模块调度、终端同键隔离、包任务重试、关闭准入及原有门禁 |
| UI | 版本列表、来源、选择、备注及刷新正确；原生布局、主题、中英文无无关改版 |
| 性能 | A7/A8 同口径冷/暖启动、首个列表可用、扫描耗时、实际外部探测次数及命中率 |
| 平台 | macOS 实机；Windows/Linux 版本查询可安全构建/运行则验证，未验证如实记录 |

不再要求完成服务身份、代次、多实例、伴随进程或 Helper 的新版行为对齐。现有服务相关测试按原有口径运行，不能将服务对齐延期视为本轮失败，也不能以延期掩盖本轮造成的功能退化。

真实 GUI 可用时运行原有 NSH/AppKit 和工作流脚本；锁屏或缺少环境则记录未验证及复跑命令。未经授权不安装/卸载系统软件、不修改真实服务及权限；Redis 仍为原有隔离验证切片。

### 7.2 工程门禁

以仓库当前工具链和实际帮助为准，至少执行并记录：

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
nsh check
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 scripts/check-wire.py --self-test
node --experimental-transform-types tests/architecture/scheduling.mjs
```

按现有开发手册执行适用 opt-in Rust tests、NSH UI tests、`scripts/verify-workflow.py`、`scripts/verify-redis.py`、缓存跨进程测试及性能脚本。必要时用新临时目录、实际 `nsh test` CLI 参数和独立 target 路径。新协议 DTO 必须更新 `contracts/bridge.json`/模块 contract，使用现有生成及 wire 负例机制；不要手改生成文件绕过检查。新增测试纳入本地/CI 的可重复入口，扩充既有 workflow 而非另建重复流程；无法触发远端时只报告本地结果。

执行 ohmyrust doctor、audit、deps、gate --strict 等项目适用检查，先核实工具语法。A7 已知 NSH 生成 runner 的 42 项警告与 strict 退出 2 需重新实测，区分手写源码和生成代码；不得通过随意排除源码、禁用 lint、修改生成依赖或伪造输出把失败标为成功。记录所有失败、修复、复跑、实际退出码及剩余问题。

### 7.3 永久工程规范与文档

在现有 `AGENTS.md` 与 `flyenv-migration` Skill / references 中保留或补充 **Behavior Parity First**：对纳入迁移范围的原版能力，先继承成熟业务行为、历史修复、测试与验证过的性能优化，再改变实现。技术栈可以不同；刻意差异必须有依据。用户明确延期的能力不强制在当前任务补齐，记录后续责任即可。

更新开发手册、新增模块指南、版本缓存及故障排查说明、测试和 CI 入口。保留 A0–A7 历史报告，不修改旧证据伪装当时已具备本轮能力。不新增服务生命周期专项规范或要求所有服务切换进程模型。


## 8. 交付、执行及最终判定

```text
docs/architecture/a8/
├── README.md
├── BASELINE.md
├── LEGACY-ALIGNMENT.md
├── VERSION-DISCOVERY-PARITY.md
├── VERSION-DISCOVERY-CONTRACT.md
├── GATE-A8.0.md ... GATE-A8.5.md
├── REGRESSION-REPORT.md
├── PERFORMANCE-REPORT.md
├── FINAL-REPORT.md
└── evidence/
    ├── A8.0/ ... A8.5/
    └── ...
```

文档按项目惯例可合并或调整文件名，但必须可追溯。此前版 A8 可能已有同名阶段记录；如已存在，保留历史证据并明确标注任务版本、有效范围和后续接续位置，不覆盖历史。每阶段交付真实实现、测试、命令/退出码、行为矩阵更新、原始证据、未验项及独立 Git Commit。不要提交运行缓存、测试二进制、凭据、私钥或用户数据。

依次持续执行 A8.0–A8.5；各阶段保持可构建、可验证。除危险操作、用户数据修改、实质性产品决策或无法解决的阻塞外，不在阶段间暂停等待确认，不仅交付计划。未经授权不 push、不重写历史。

### 8.1 本轮明确不做

- 服务启停对齐、服务监管重构、独立 daemon 管理实现、服务身份/代次/进程树/PID/伴随进程专项建设及 Stopping 问题专项修复。
- Go Helper 接入或重写、低端口提权、系统权限调整、Windows/Linux 服务管理专项验证。
- Redis 正式产品迁移、其他软件模块批量迁移、Startup Groups、Host、MCP、插件市场等新业务。
- 无关目录重构、UI 改版、下载/包管理器整体重写、未经证据的性能优化。原版已经验证的版本持久化缓存不属于可延期优化。

### 8.2 最终报告必须回答

1. 原版版本查询调用链、规则、历史修复及测试有哪些？分别在哪里实现、以何种证据验证？哪些专属规则待对应模块迁移？
2. 版本发现、来源、排序、去重、选中版本、安装标记、缓存列表、刷新及错误处理是否对齐？
3. 已安装列表缓存与探测持久化缓存如何分工？缓存键、文件指纹、解析规则、失效、并发、防抖、落盘和退出语义是什么？
4. 是否用独立进程及真实 Nginx/Redis 路径验证重启命中？首次与再次实际探测多少次？哪些候选因何失效？
5. A7/A8 同口径冷暖启动、列表可用和扫描耗时、命中率、实际探测次数如何？有哪些测量限制？
6. 哪些原版回归断言已实际运行，哪些迁移为新版测试，哪些未运行？各平台证据是什么？
7. 现有 Supervisor、OwnedProcess、Nginx 前台运行及服务启停行为是否保留？是否只改了必要的版本刷新或缓存退出接入？列出任何相关 diff 的原因和回归结果。
8. Cargo、NSH、ohmyrust、架构门禁、协议、CI 的真实结果是什么？剩余问题和延期任务是什么？
9. 在版本查询专项范围内是否具备进入下一项实际业务迁移的条件？不能将此结论扩展为完整服务对齐或全平台发布通过。

### 8.3 判定标准

- **PASS（注明适用模块和平台）**：本轮适用版本行为有等价实现和对应证据，两级缓存实际集成，跨重启未变化候选确实跳过探测，变化候选正确重新探测，现有工作流与工程门禁没有本轮引入的回归。
- **CONDITIONAL PASS**：已验证范围的核心版本查询和持久化缓存通过，其他平台或可独立延期的模块专属规则存在明确未验项。不得将持久化核心缺失、错误安装列表或本轮引入的严重回归标成条件通过。
- **FAIL / BLOCKED**：适用核心行为缺失、持久化未在独立进程真实命中、错误缓存/失效导致版本列表不可信、数据风险或本轮引入关键回归未修复。报告最小复现、真实阻塞及已完成部分。

服务启停原版对齐为用户明确延期事项，不纳入以上专项完成度；现有功能不退化仍是底线。不要把源码阅读、fixture 或编译当作 OS 实测。

---

**从 Gate A8.0 开始执行。本轮只做版本查询、扫描、两级缓存与其必要集成。必须使用 Native Shell Skills、ohmyrust、flyenv-module-boundaries 和 flyenv-migration。保留现有服务监管模式，先完成原版已经验证的版本查询优化，再进入业务模块迁移。**

