# FlyEnv-Rust — Gate A7: Legacy Architecture Alignment & Hardening

## 本地 Codex 执行任务：原版架构对齐与工程加固

**目标仓库：** FlyEnv-Rust  
**架构及业务参考：** 原版 FlyEnv  
**技术栈：** Native Shell TSX + Rust  
**任务性质：** 现有架构收尾、成熟工程经验迁移、扩展性与生命周期加固；不是第二次全面重构。

---

## 0. 背景与核心原则

FlyEnv-Rust 已完成 PoC Gate 0–6 和工程化重构 Gate A0–A6。现有 AppShell、Module Registry、公共业务组件、领域 Controller、Rust Workspace、Module API、Application Runtime 等方向正确，应继续使用。Nginx 完整切片及 Redis 最小验证切片已有运行和回归证据。

本轮 Review 发现若干仍需解决的扩展性与生命周期问题。原版 FlyEnv 已经历多年实际开发及用户反馈，其中许多问题可能已有成熟解决方案、历史修复、测试及工程约束。

**Rewrite the implementation, not the experience. 重写技术实现，而不是重写已经积累的工程经验。**

原版 FlyEnv 不只是功能、界面参考，也是工程参考。对于每项业务迁移、公共能力建设、架构调整及缺陷修复，必须先调查原版对应实现，再选择继承、适配或重新设计。不得只看 FlyEnv-Rust 的当前实现就另起炉灶。

但不能假设原版一定已经解决所有问题，也不能机械翻译 TypeScript 或复制 Electron 进程模型。以实际源码、测试、历史修复和新运行时约束为依据，保留业务语义、安全边界及可观察行为，采用合适的 Rust/NSH 实现。

### 本轮最终目标

- 消除已知的会话身份、能力划分、模块初始化、状态查询、退出准入及资源回收问题。
- 以原版成熟实现为依据建立可扩展的模块专属业务接口、元数据和协议契约。
- 将已验证的原版性能优化和失败处理经验迁移到对应公共能力，不重复建设。
- 加强自动化架构门禁、基础 CI 和实际回归验证。
- 建立永久性的 `flyenv-migration` Skill，约束本轮及后续所有迁移任务。

## 1. 工作环境及参考资料

### 1.1 仓库与基线

- 目标：https://github.com/xpf0000/FlyEnv-Rust
- 原版：https://github.com/xpf0000/FlyEnv
- 重构后 Review 参考提交：`6c971095ed50b8ef5f79788bfd0099d3f2278ede`
- 重构前 Review 参考提交：`679d43e76334b5a41e18682ae73b8e6fc83e3aa7`
- 原版 Review 参考提交：`c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`

以上 SHA 仅用于定位 Review 证据，不能假定仍是本地最新代码，也不要求回退。记录两个仓库的实际 HEAD、分支和工作树状态；以当前本地版本为实施依据。若问题已有修复，验证后记录，不重复修改。不得覆盖用户未提交修改、不得更改原版仓库、不得自动 push 或修改远程历史。

优先读取 `../FlyEnv`。若不存在，先定位工作区已有原版源码，再按需将公开仓库获取到独立参考目录。不得覆盖现有目录。原版不可访问时，明确记录无法完成的源码对照，不得将推测写成已验证事实；可继续处理不依赖该证据的安全工作。

### 1.2 FlyEnv-Rust 必读资料

- `AGENTS.md`、`README.md`、`docs/DEVELOPMENT.md`、`docs/README.md`。
- 上一轮任务 `FlyEnv-Rust-Architecture-Refactor.md`（如存在）。
- `docs/architecture/{TARGET-ARCHITECTURE,LEGACY-MAPPING,ARCHITECTURE-REPORT,REGRESSION-REPORT,SECOND-MODULE-VALIDATION,ADDING-A-MODULE,HELPER-AND-PLUGINS}.md`。
- `docs/architecture/GATE-A0.md` 至 `GATE-A6.md`、对应 evidence 及 PoC 原始报告。
- `App.tsx`、`src/app/`、`src/core/`、`src/bridge/`、`src/components/`、`src/modules/{Nginx,Redis}/`。
- `crates/{application,module-api,core,shared,platform,terminal}/`、`crates/modules/{nginx,redis}/`、`ext/flyenv-native/`。
- `scripts/check-architecture.py`、现有 Rust/NSH/AppKit 测试、真实工作流脚本。
- `.agents/skills/{nsh,nsh-design-guides,ohmyrust,flyenv-module-boundaries}/SKILL.md` 及对应 references。

### 1.3 原版调查索引（入口，不是完整清单）

以下为此前 Review 定位的相关目录及文件。以实际 checkout 为准；如文件已移动或名称有差异，通过 `rg`、`git ls-files` 和历史定位真实实现。必须沿入口追踪调用链、消费者、相关测试、错误处理及平台分支，不能只阅读列出的文件。

| 领域 | 原版优先调查路径与符号 |
|---|---|
| 工程规则 | `AGENTS.md`、`.codex/skills/flyenv-module-boundaries/SKILL.md`、已有 failure-boundaries 相关规范及测试 |
| 模块注册、导航、状态 | `src/render/core/AppModules.ts`、`type.ts`、`ASide.ts`、`Module.ts`、`ModuleVisibility.ts`、`src/render/core/Module/`、`src/render/router/`、`src/render/store/brew.ts` |
| 能力与版本扫描 | `src/fork/module/Version/index.ts`、`src/fork/module/Base/index.ts`、`src/render/components/ServiceManager/{base,index}.vue`、`VersionManager/`、`ModuleInstalledItem.ts`、`src/render/core/Module/Module.ts` |
| 模块差异 | `src/render/components/{Nginx,Redis,Nodejs,GoLang,Rust,PHP}/`、对应 `src/fork/module/`；另选择一个真实无服务能力的工具/模块 |
| 延迟初始化 | `src/main/core/lazy/LazyRuntime.ts`、`src/fork/BaseManager.ts`、ForkManager、ForkWorkerPolicy、OptionalRuntimes、版本扫描启动触发链 |
| 缓存及空闲回收 | `src/main/core/BinVersionCacheStore.ts`、`src/fork/util/BinVersionCache.ts`、`src/shared/` 中 BinVersionCache 相关类型与指纹、缓存 client/bridge/persistence、`src/main/core/ForkIdleLifecycle.ts` |
| PTY 与任务 | `src/main/core/NodePTY.ts`、`src/render/util/{XTerm,XTermExec,ForkTerminalRequest}.ts`、`XTermExecDialog/`、`VersionManager/brew/{Controller,UpgradeController}.ts`、HomebrewOperationCoordinator |
| 退出及进程安全 | `src/main/core/ServiceLifecycle.ts`、Launcher、ForkManager、ServiceProcess、ServerManager、`src/shared/` 中进程身份、停止、任务队列相关实现、`src/fork/module/Base/` |
| 模块专属 API | `src/fork/BaseManager.ts`、具体 Fork Module、IPC/ForkPromise、插件后端路由；对照 PHP 扩展、MySQL 初始化等独有操作 |
| 契约与插件 | `src/shared/`、`src/types/`、`src/helper-go/contract/{README.md,helper-contract.json}`、`src/shared/plugin/`、`src/fork/PluginLoader.ts`、`src/main/core/PluginWorkerRegistry.ts`、`src/main/plugins/`、`plugins/` |
| 自动化验证 | 原版 `package.json`、`test/`、`scripts/`、CI 配置（若存在）、各专项回归测试及历史修复文档 |

注意：原版 Node.js、Go、Rust、PHP 模块在此前源码中均声明 `isService: true`，还涉及语言项目等产品级行为；不能把语言模块等同于无服务模块。需要区分软件安装项扫描、语言运行时、用户项目进程、标准守护进程、侧栏服务展示等概念，查清真实语义后再调整 capability。

## 2. 不可突破的边界

- 不重新安排整个目录树，不推翻 A0–A6 的已有结构，不重做 UI，不重复实现已经抽出的公共组件。
- 不全面迁移 Node.js、PHP、MySQL、Redis；Redis 保持已有 opt-in 验证定位。允许增加小型 fixture 或最小真实能力验证，但不得冒充正式模块。
- 不完整实现第三方插件宿主或市场，不重写/安装 Go Helper，不连接原版正在使用的特权服务；相关工作只核对边界、契约和后续需求。
- 不扩大到 Windows/Linux 全产品适配，不引入 Electron、WebView、Node.js 应用运行时。开发工具链可保留既有 Node 工具。
- 不无故改变应用 ID、默认数据根、配置格式、已发布路由、视觉及交互；契约确需改变时提供兼容方案及真实回归证据。
- 所有真实测试使用独立 `FLYENV_POC_HOME`、独立端口、独立 PID/配置/日志，确保只控制当前测试拥有的进程。禁止任意 killall、覆盖用户配置、卸载已有系统软件、自动 sudo、修改系统信任或安全策略。涉及真实系统安装/卸载、特权操作须明确获得授权。
- 不为门禁通过而关闭 Clippy、削弱安全验证、删除旧测试、降低断言强度或编造日志。未验证、失败、部分成功、结果未知必须真实记录。

## 3. 强制迁移工作流（适用于每项改动）

1. **定位差距**：复核新版实际源码及 Review 问题，形成可复现的失败场景或可检验的架构风险。
2. **调查原版**：找到对应代码、入口、调用链、数据流、状态与资源所有者、异常路径、平台差异和测试。
3. **追踪历史**：对复杂逻辑使用 `git log -- <path>`、`git blame`、`git log -S/-G` 等按需追踪修复原因；优先复用已有回归场景。避免无目的遍历全部历史。
4. **作出决策**：标记 `REUSE`（继承已成熟规则）、`ADAPT`（保留语义，适配 Rust/NSH）、`REDESIGN`（原版不存在或不适用）、`ALREADY-FIXED`（当前已有等价实现）、`DEFERRED`（明确不在本轮范围）。未查到不等于不存在，记录调查范围。
5. **先补测试**：优先用原版已有测试或历史缺陷重建等价回归测试；能复现问题时先证明旧实现失败。
6. **增量实施**：优先扩展现有接口、公共组件和运行时；仅在确有边界需求时新增抽象；每一小步保持项目可构建、可运行。
7. **对照验收**：比较原版期望行为、新版变更前行为、变更后实际结果。记录未实现差异及理由，不擅自改变产品语义。

每个 A7 子阶段都必须完成此闭环。不能仅写“参考 FlyEnv”而没有源码路径、符号、调用链及测试证据。

### 迁移决策记录模板

对每项独立问题在 `docs/architecture/a7/LEGACY-ALIGNMENT.md` 记录：

```markdown
### A7-xx — 问题名称
- 当前问题及复现：新版 commit、文件/符号、证据
- 原版参考：commit、文件/符号、必要的历史修复 commit
- 原版调用链：入口 → 状态/任务 owner → 实际系统行为 → 结果
- 原版测试及覆盖：测试路径、断言、已知限制
- 迁移决策：REUSE / ADAPT / REDESIGN / ALREADY-FIXED / DEFERRED
- 必须保留的行为与失败语义：
- 新技术栈差异及原因：
- 新版实现路径：
- 新增或迁移的回归测试：
- 实际执行结果及剩余风险：
```

## 4. 工具与执行纪律

- 必须实际使用 Native Shell 编程/设计 Skills、ohmyrust、flyenv-module-boundaries；A7.1 完成后必须使用 flyenv-migration。
- 先检查已安装版本及 `--help`。运行适用的 `ohmyrust doctor`、`audit`、`deps`、`gate --strict`，按当前 CLI 支持的参数在正确 workspace 执行。保存实际输出和退出码。不要覆盖全局 Cargo 配置或随意修改 RUSTC_WRAPPER。
- 使用既有 Native Shell 版本及 API，不为通过测试随意升级/降级框架或依赖。若必须变更，记录原因、锁文件及回归证据。生成 runner 由工具生成，不手改掩盖问题。
- 现有报告显示 ohmyrust 全树 strict 因生成 runner 警告返回 2，手写 Rust audit 无 findings；这不是 strict 通过。先核对现状。若工具支持可靠的生成代码范围过滤，可以建立清晰、可重复的独立手写代码检查，同时保留全树结果。不得全局忽略警告或伪造通过。
- 先 `git status --short --branch`，保留用户修改。每个子阶段完成后运行相关测试并提交独立 commit（如用户环境允许；不要提交与任务无关的文件，不自动 push）。本轮 docs/evidence 独立于 A0–A6，不覆盖历史报告。
- 除需授权的操作和不可安全解决的阻塞，不需要在子阶段之间等待人工确认。必须实际修改代码和运行测试，而不是停留在计划。阻塞项如实记录并继续独立可完成的工作。

---

## 5. 执行计划：Gate A7.0–A7.7

### A7.0 — Legacy Investigation & Regression Baseline

本阶段是实施前的强制前置调查，不是简单重复 A0。

- 复核 A0–A6 交付及当前工作树；定位本文件 A7.2–A7.6 的每个问题在新版的实际表现。若已有新修复，不机械执行旧 Review 建议。
- 使用第 1.3 节索引研究原版完整调用链及已有测试，记录状态/资源 owner、并发和安全约束。为每项问题建立初步迁移决策及对应原版参考。
- 执行当前 workspace/NSH/架构门禁及适用的已有 Nginx、Redis、终端回归，保存基线、工具版本、平台和未运行原因。
- 对当前已知缺陷建立最小复现；对于扩展性风险，设计有界、可自动运行的 fixture（不要求安装几十个软件）。
- 明确分阶段实施顺序、接口兼容策略及风险；避免同时大范围变更所有层。

**验收**：所有 P1 项均有原版调查记录或可验证的缺失说明，旧版已有行为与测试清楚；不得只提交泛化设计文档。输出 `GATE-A7.0.md`、`LEGACY-ALIGNMENT.md`、`BASELINE.md`。

### A7.1 — Permanent Migration Skill

新增 `.agents/skills/flyenv-migration/SKILL.md`，采用本仓库 Codex Skill 实际支持的格式及发现机制（含必要的 name/description frontmatter）。建议 references：

```text
.agents/skills/flyenv-migration/
├── SKILL.md
└── references/
    ├── source-mapping.md
    ├── migration-workflow.md
    ├── architecture-patterns.md
    └── regression-requirements.md
```

Skill 应做到：

- 明确触发场景：业务迁移、公共能力、架构调整、性能优化、Bug 修复、模块/插件接入。
- 强制原版源码调查、历史修复核对、测试迁移、差异记录；提供简洁可复用的决策模板。
- 对原版源码位置提供可维护的索引；明确源路径需要核实，不把某个旧 SHA 当永久当前版本。
- 继承原版 failure-boundaries 和 module-boundaries 的原则；与现有 flyenv-module-boundaries、nsh、ohmyrust 的职责互补，不复制大量内容或制造冲突。
- 当原版不可访问、没有相应实现、或旧实现存在缺陷时，要求记录并采用证据驱动的适配方案。
- 更新 `AGENTS.md`、开发手册及新增模块指南，使后续 Codex 任务必须先读取该 Skill；实际验证 Skill 被本地 Codex 识别（按现有技能发现方式检查，不能只创建文件便声称成功）。

**验收**：新 Skill 可发现、规则可执行、含至少一个本轮真实迁移决策案例。输出 `GATE-A7.1.md`。

### A7.2 — Module Registry, Capabilities & Module-specific API

#### A7.2.1 能力边界（P1）

当前问题：`crates/module-api/src/module.rs` 将 `scan()` 和 `check()` 放在 ServiceProvider，`application/src/routes.rs` 的 `scan` 路由依赖 `service()`；前端 `InstalledController` 也同时持有安装项与服务状态。该设计能支持 Nginx，但可能限制其他产品能力。

先研究原版 Version 模块、`ServiceManager/base.vue` 和 `index.vue`、语言模块的项目运行能力、安装项与服务状态关联。依据真实语义决定安装版本发现、在线来源、进程生命周期、配置检查等 capability 的边界，不强制采用任何预设 Trait 名称，也不要机械地将 Node.js 等标为非服务。

必须证明：安装版本查询不要求伪造守护进程接口；仅有工具/版本/配置等部分能力的模块可独立注册；标准服务与语言项目进程可以区分；可选检查不强迫每种服务实现 Nginx 式语法验证。UI 根据实际能力显示操作，而非依赖模块名判断。

验证：真实 Nginx/Redis 继续使用原有公共组件；新增无服务的版本扫描 fixture 和非服务工具 fixture；用原版真实模块的调用链证明接口可适配，必要时使用已安装且安全的运行时进行最小验证，不实施完整语言模块迁移。

#### A7.2.2 模块专属接口（P1）

当前公共 `routes.rs` 只覆盖标准操作。研究原版 BaseManager、具体模块方法分发及插件后端路由，继承模块自行拥有私有业务的规则。设计一个小而真实的扩展路径，使模块能通过受控注册暴露专属操作，不必每次修改中央 match。

要求：Rust 业务实现仍是类型化方法，JSON 解析/编码位于明确的宿主 API 边界；操作名、模块归属、参数、错误、准入及生命周期可验证；未知模块/操作/错误参数被拒绝；保留现有公共路由兼容性。不能把任意字符串转为任意 Rust 方法调用、Shell 命令或反射式权限旁路。

验证：使用一个实际安全的只读模块专属操作（或明确标注的测试 provider）打通 TSX → bridge → application → module → response；新增第二个专属操作无需更改通用路由实现。测试错误参数、未知操作、标准路由冲突及退出期间拒绝启动型操作。外部插件不能因本轮接口而获得可信内置 UI 权限。

#### A7.2.3 元数据权威来源（P2）

当前 `src/navigation.ts` 和 `Module.tsx` 重复声明部分信息，`buildNavigation()` 用旧导航表覆盖模块定义。参考原版 AppModules / Module.ts / ModuleVisibility。

已迁移模块的定义应有明确的权威来源；未迁移条目继续使用独立 legacy placeholder catalogue。保持侧栏排序、分类、平台过滤、图标、默认选中和原版视觉。前后端共享 ID/能力可自动核对；重复 ID、非法组合和注册不一致应有明确错误。不要求 Native Shell 支持原版 `import.meta.glob`，显式 composition root 合理，不允许模块依赖 Shell。

**验收**：以上能力、扩展路由与元数据测试通过，Nginx/Redis 实际注册和页面回归无变化。输出 `GATE-A7.2.md`。

### A7.3 — Lazy Initialization, Version Cache & State Scheduling（P1）

当前 `src/app/Bootstrap.ts` 遍历所有模块调用 initialize，每 1500ms 遍历 tick；Nginx/Redis initialize 会调用状态查询和版本扫描。Rust Registry 的延迟构造因此可能被启动期请求抵消。

先沿原版启动链调查：LazyRuntime、BaseManager、ForkIdleLifecycle、OptionalRuntimes、版本目录及二进制指纹缓存、`Module.fetchInstalled()`、侧栏/托盘/启动组状态同步及历史性能优化。

实施要求：

- 区分元数据注册、首次激活、真实操作、后台任务/运行中服务、空闲状态。元数据不必创建完整业务对象或进行磁盘扫描。
- 延迟初始化必须并发去重，失败可重试；模块被停用/替换后拒绝过期回调。不要为了懒加载牺牲首次访问或后台状态恢复的正确性。
- 首次页面访问、显式刷新、实际服务操作等触发必要的扫描；建立有界扫描并发及取消/超时。避免启动时所有模块执行版本探测。
- 根据原版实际版本缓存设计迁移必要的公共缓存：可执行文件身份/指纹、缓存有效性、失效、并发查询去重、持久化策略（若适用）。明确手动刷新、版本安装/删除、PATH 或扫描目录变化、文件被替换后的处理。不能缓存失败为永久成功，也不能无条件信任旧数据。优先复用原版规则并考虑 Rust/平台差异。
- 状态查询采用合适的聚合、事件或按需轮询机制；运行/忙碌资源离开页面后仍可被监控，停止/异常退出要及时反映。保留侧栏开关、托盘及未来启动组所需的状态语义。不需要为此构建巨型通用事件总线或照搬 Electron Worker 池。
- 空闲时回收不必要的订阅/计时器/缓存资源；不能把仍运行的服务、下载、终端或未保存文档当作空闲资源释放。

验证：注册 40–80 个模拟模块，记录首次访问前构造次数、扫描次数、状态请求次数、并发上限、闲置后资源；默认模块及用户实际触发的模块可初始化，其他无需求模块不能被全量初始化或扫描。验证并发首次访问只初始化一次、失败后重试、重复刷新、缓存命中/失效、运行中模块隐藏后状态恢复。用稳定 fixture/可控时钟而非偶然睡眠作为主要断言；对比已有真实 Nginx/Redis 测试和实际启动性能，给出请求计数与测量口径。

**验收**：大规模注册不等于大规模启动；重复扫描受控；缓存失效正确；后台状态保持真实。输出 `GATE-A7.3.md` 和测量证据。

### A7.4 — Terminal Identity & Operation Lifecycle（P1）

已确认差距：Rust `TerminalManager` 通过 `(namespace, key)` 区分会话，但 `src/components/Terminal/Provider.ts` 的 TerminalRequest 没有显式 namespace，`Sessions.ts` 和 `Presentation.tsx` 的去重、查找、渲染 key、退出观察主要依据单独 key。不同模块同 key 可能互相覆盖。现有 Redis UI 使用独立 `redis-shell`，不能证明前端同 key 隔离。

先查原版 NodePTY、XTerm、ForkTerminalRequest、Homebrew Controller 和退出/取消测试，核对会话命名、进程所有权、退后台、重连、退出码、取消和子进程回收的真实规则。不要假定原版必有 namespace 机制；若没有，记录为何需要适配。

实施要求：

- 统一前后台会话身份：所有者作用域 + 业务 key 用于创建/恢复和 UI 身份，后端 session ID 用于具体会话操作。全局 shell 与模块 shell 语义明确，复合 key 无拼接冲突；保留原有隐式 Nginx 包任务路由兼容性。
- 同一身份并发打开应遵循既有 CreateOrResume/ResumeOnly 语义；不同模块相同 key 必须互不覆盖。异步打开、切页、hide、resume、close、exit、chooser、onExit、后台观察及清理都采用一致身份与代次。
- 保留真实 PTY、原生 Terminal、输出边界、键盘输入顺序、ANSI、退出码、中文输入、取消与回收；不得改用普通文本框或 WebView。
- 继承原版包管理操作的确认、互斥、任务身份、最终退出码、操作结果与刷新失败分离等规则。检查结束后重试及重复提交是否误复用旧会话，按原版预期解决。不能允许未授权或未验证的 formula/命令。
- 检查长任务的跨页恢复、终态去重、迟到事件和取消后实际资源回收。保持用户主动关闭与暂时隐藏的区别；模块退出、应用退出与未来插件停用边界清楚。

验证：真实 Nginx/Redis 或测试模块在同一原生 UI 中使用完全相同业务 key，打开两条不同 PTY，写入不同标记，切换/隐藏/恢复两条会话，关闭一个不影响另一个，回调只作用于正确对象；补充并发打开、打开中隐藏、过期回调、重复操作、结束后重试、全局 shell 隔离及后台 Homebrew 状态测试。无需执行真实 brew 安装/卸载，使用可控命令 fixture 验证生命周期，安全的实际 brew 版本查询仍可执行。

**验收**：不仅 Rust 单测，而且 TSX Controller 及真实 NSH UI 同 key 隔离通过；无失控任务、错误复用及错误回收。输出 `GATE-A7.4.md`。

### A7.5 — Application Shutdown, Admission & Process Ownership（P1）

当前 `AppContext::request()` 在实际业务执行期间持有 closed 的读锁，shutdown 需获取写锁；`platform/process.rs::version_output()` 直接等待外部命令输出且无显式超时。前端 Lifecycle 还逐个 stopForExit，Rust 又统一 shutdown。需复核实际版本及所有潜在阻塞路径。

原版 `ServiceLifecycle.ts` 已包含请求许可、超时撤销、真实 worker 取消、排空、未知结果和迟到启动防护；沿 Launcher、ForkManager、进程身份及任务队列完整追踪，核对原版测试。尤其注意：Promise/请求超时不代表 OS 工作已经结束。Rust 的超时也不能仅仅丢弃 Future 或停止等待线程就视为取消成功。

实施要求：

- 明确应用运行、关闭准入、排空、关闭完成及失败可重试的语义；新启动型请求/任务不得在退出快照后绕过门禁。已受理任务如何继续/取消，依据原版策略分类。
- 避免锁覆盖任意耗时系统 I/O 造成无限等待；不能简单删除锁导致请求与 shutdown 竞态。使用适合现有同步 worker / Rust runtime 的请求准入、任务许可、取消及资源所有权方案。
- 检查版本探测、扫描、配置检查、外部命令、网络请求、下载、包管理、PTY、服务启动停止等所有实际阻塞点；为可能卡住的工作提供适当超时、取消、终止和回收。进程控制应识别所有权、PID/身份、子进程及平台差异，不误杀其他应用服务；未知结果可诊断，不伪报 stopped/succeeded。
- 前端负责用户确认、未保存文档提示、进度及错误展示；实际资源回收的权威由 Rust 应用运行时负责。消除不必要的双重停止，同时保留退出取消与失败重试；部分资源已经停止的事实不得回滚成假运行状态。
- 处理关闭时的迟到回调、重复退出、超时重试、部分失败、正常退出与宿主异常退出。记录 Windows/Linux 尚未实现的真实 OS 终止保证，不以 macOS 成功替代跨平台验证。
- 不使用任意特权 kill、全局进程匹配或脱离所有权的强制清理。对未完成回收的任务返回明确原因，并保留后续诊断/重试途径。

验证：可控阻塞进程或 mock worker、永不正常退出的版本探测、启动与退出并发、请求超时后迟到回调、重复 shutdown、部分失败重试、用户取消退出、下载未发布取消、已发布成功事实保留、后台 PTY 回收。断言真实进程及子进程结束（在已验证平台），并证明独立无关进程仍存活。不得只断言接口返回超时。

**验收**：正常退出在明确策略的有界时间内完成或报告真实失败；关闭期间无迟到启动；真实工作停止/未知状态处理有证据。输出 `GATE-A7.5.md`。

### A7.6 — Protocol Contracts, Architecture Gates & CI（P2）

#### 类型与接口契约

参考原版 shared/types、Helper contract 的机器可读契约和测试思路。现有 TSX `JSON.parse(result) as T` 与 Rust DTO 手工重复定义，状态枚举、nullability、路径、终端 ID 等可能漂移。

先检查 NSH 当前生成机制、既有 Rust/TS 类型工具，再决定使用单一契约源、Rust DTO 生成 TypeScript 或可靠的契约测试。无需强制引入 ts-rs/specta。至少对实际跨边界的 service、installation、download、config、log、terminal、manifest、错误和新增专属操作建立自动化覆盖。验证字段名、枚举、可空字段、旧请求兼容和非法输入；对 u64 等跨 JS 数字边界的身份/游标规定安全表示。生成物可重现，变更有检查。

#### 架构门禁

保留 `scripts/check-architecture.py` 及现有负例。当前硬编码检查主要列举 nginx/redis，新增模块可能不被覆盖。依据模块定义/清单动态发现 ID，避免仅搜索软件名就误判正常公共语言文案或兼容代码。

增强真实依赖边界、相对/alias import、动态 import（按项目实际支持）、公共层反向依赖、能力与注册一致性、模块专属操作边界；明确 regex 检查局限，关键契约通过实际编译或 runtime 验证。增加第三个任意 ID 的负例、无服务模块正例、重复/缺失注册、契约漂移、异常能力和合法兼容路径；不为通过门禁增加宽泛白名单。

#### 基础 CI

此前 Review 未看到当前提交对应 push workflow run。复核实际仓库，优先借鉴原版 CI 与工具链配置。在适合 runner 的环境建立最小 CI：锁文件一致性、架构检查及负例、Rust fmt/check/Clippy/单元测试、可行的 TS/NSH 契约检查。需要 macOS/AppKit/真实软件或授权的测试独立执行，条件不足则明确记录，不能 skip 后报全绿。使用最小权限，不暴露密钥，不改发行流程，不要求本地执行自动 push。

检查生成 runner 与手写源码的 ohmyrust 门禁口径，保留全树 strict 的真实结果。更新 `AGENTS.md`、开发手册、新模块指南、Skill 与测试矩阵。

#### 插件和 Helper 边界（仅对齐设计）

研究原版 PluginWorkerRegistry、PluginManifest、PluginLoader 以及 Helper contract。明确当前 registry.remove 不等价于安全动态卸载；未来必须有拒绝新请求、任务/服务/终端/文档 owner、授权撤销、代次、真实回收与失败处理。只为本轮内置模块建立合理约束，不假装第三方插件运行时或 Go Helper 已接入，不开放可信内部路由给外部插件。

**验收**：契约漂移有自动失败证据，新增模块自动纳入门禁，基础 CI 可执行且范围诚实，文档与实际架构一致。输出 `GATE-A7.6.md`。

### A7.7 — Full Regression & Architecture Acceptance

完成 A7.0–A7.6 后，按实际工具链执行完整回归。以 A0–A6 的测试和原版新增迁移用例共同作为验收基线，而非只运行本轮新测试。

- Nginx：真实扫描、版本下载/校验/取消重试、安全解包发布、卸载、服务启停重启、配置检查、编辑保存、revision 冲突、日志轮转/增量、HTTP 验证。
- Redis：保留 opt-in harness，真实双模块并行，HTTP/RESP 验证、配置持久、独立 PID/日志/端口、停止一个不影响另一个、公共组件复用。
- 能力与扩展：无服务的版本扫描 fixture、非服务工具 fixture、专属业务接口、重复/非法注册和原版语义对照。
- Terminal：同 key 不同 owner 的真实 UI 会话、隐藏恢复、退出码、后台任务、Ctrl+C、resize、输出边界、中文输入及既有原生终端测试。
- 运行时：几十个模拟模块的注册、按需初始化、扫描去重/缓存失效、状态调度、退出竞态、真实取消和进程回收。
- UI：原版视觉和现有 PoC 回归，主题、主题色、中英文、配置草稿和用户偏好保持；不为了架构调整 UI。
- 工程质量：`python3 scripts/check-architecture.py`、`--self-test`、`cargo fmt --all -- --check`、`cargo check --workspace --locked`、适用的 `cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、NSH check/实际适用的 AppKit 测试及构建、ohmyrust doctor/audit/deps/gate。按项目实际命令和工具版本执行，并保存退出码。opt-in 测试明确列出运行条件及结果。

性能：同一设备、相同 Release 构建模式和业务范围，对比 A6 与 A7 的启动、扫描次数、缓存命中、空闲请求、CPU、RSS/physical footprint、终端及日志等。特别记录之前 A6 报告的高低 RSS 档位现象；不要无证据归因于重构，也不要求本轮解决 Native Shell 内存根因。若明显退化，应定位或明确风险。测试无真实数据时不要估算冒充实测。

平台：以当前 macOS arm64 为主要实际环境；Windows/Linux 构建、测试和 GUI 实机结果分别记录，不把编译通过当成实机成功。实际 brew 修改系统、候选窗定位、系统剪贴板往返等此前未验项继续明确区分，不因 A7 完成自动变为通过。

**验收**：所有 P1 均已修复或有证据证明无需修改；原有功能无回归；每项 P2 达成约定范围或明确剩余风险。输出 `GATE-A7.7.md`、最终报告和测试证据。

---

## 6. 最终交付与验收标准

### 6.1 代码及规范

- 在现有工程基础上的实际可运行增量修改，保持 Native Shell + Rust 架构。
- 永久的 `flyenv-migration` Skill 及 references，更新 `AGENTS.md`、`docs/DEVELOPMENT.md`、`docs/architecture/ADDING-A-MODULE.md` 与文档索引；必要时更新 module-boundaries，但保持职责清晰。
- 原版测试语义迁移后的新增测试、扩展后的门禁及负例、基础 CI 配置或可复现的 CI 阻塞说明。
- 现有 Nginx 与 Redis 验证入口、旧数据及兼容路由保留；不要额外引入生产验证 fixture。

### 6.2 文档目录

建议在现有文档结构下新增：

```text
docs/architecture/a7/
├── README.md
├── BASELINE.md
├── LEGACY-ALIGNMENT.md
├── GATE-A7.0.md
├── GATE-A7.1.md
├── GATE-A7.2.md
├── GATE-A7.3.md
├── GATE-A7.4.md
├── GATE-A7.5.md
├── GATE-A7.6.md
├── GATE-A7.7.md
├── REGRESSION-REPORT.md
├── FINAL-REPORT.md
└── evidence/
    ├── A7.0/
    ├── A7.1/
    └── ...
```

可按项目现有约定调整具体文件位置，但必须有统一索引及对应证据，不覆盖 A0–A6 历史。每个子 Gate 记录实际修改、原版对应、设计决定、测试命令及退出码、结果、已知问题、未验证范围、相关 commit。不要提交用户私有路径、令牌或大型无关生成物；证据脱敏但保留可复现性。

### 6.3 FINAL-REPORT 必须逐项回答

1. 此前 Review 的哪些问题确实存在？哪些已经解决或不适用？
2. 原版分别如何解决？有哪些原版源码、历史修复及测试被继承？哪些没有对应实现？
3. 能力划分、模块专属 API 和元数据如何覆盖未来不同业务类型，而不是只适配 Nginx/Redis？
4. 大规模模块注册的实际初始化/扫描/轮询数据是什么？缓存失效是否验证？
5. 两个模块使用相同终端 key 是否在真实前端和后台都隔离？
6. 退出的请求准入、真实取消、有界等待、迟到启动及资源回收有何证据？
7. 契约、架构门禁、CI 能否自动发现新增模块及真实违规？
8. 原版与新技术栈之间有哪些刻意保留的差异，为什么？
9. Nginx、Redis 和现有 UI/数据行为有无回归？性能及 ohmyrust 实测结果如何？
10. 哪些产品化问题仍待验证（Helper、插件、平台、内存等）？是否存在阻碍下一模块迁移的实际问题？

### 6.4 最终结论等级

- **PASS**：P1 已修复或经证据证实不适用/已解决，P2 本轮验收项完成，核心回归及实际平台验证通过。此结论只针对 A7，不代表完整产品跨平台或插件就绪。
- **CONDITIONAL PASS**：有明确的剩余条件；说明影响、证据、责任边界、缓解方式以及是否允许下一类模块迁移。若某 P1 尚未解决，必须明确是否阻塞下一阶段，不得笼统宣布可以批量迁移。
- **FAIL**：关键身份/资源/生命周期/安全问题未解决，或已有核心功能回归、必要验证无法完成；给出准确原因及可执行后续建议。

额外要求：将本轮架构结论与 Native Shell 全产品选型的 CONDITIONAL GO 分开。A7 不要求完成所有跨平台、特权及插件工作，也不能据此自动提升产品选型结论。

## 7. 开始执行

现在在 FlyEnv-Rust 仓库中开始任务：

1. 检查两个仓库、现有 Skills 和工具链。
2. 从 A7.0 开始，以原版实际源码、调用链、历史测试和新版基线为依据建立迁移决策。
3. 完成 A7.1 的永久迁移 Skill，随后持续执行 A7.2–A7.7。
4. 每个子阶段完成实际代码、测试、文档和独立提交（如允许），无需常规阶段审批。
5. 仅在涉及危险系统操作、用户数据或不可安全解决的阻塞时停下相应工作；其余独立任务继续执行。
6. 最终提供实际代码变更、原版继承证据、验收结果、剩余问题和是否可以开始下一模块迁移的明确判断。

**本轮的价值不在于写更多新的框架代码，而在于让 FlyEnv-Rust 继承 FlyEnv 已经付出成本获得的成熟工程能力，并保证未来的每一次迁移都遵循这一原则。**
