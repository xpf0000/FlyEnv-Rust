# FlyEnv-Rust — Architecture Foundation

## 本地 Codex 执行任务：从 PoC 到正式工程底座

**任务类型：工程架构重构（保持现有行为）**  
**目标技术栈：Native Shell TSX + Rust**  
**目标仓库：FlyEnv-Rust**  
**架构参考：原版 FlyEnv（Electron + Vue + TypeScript + Node.js + Go Helper）**

---

## 0. 任务背景和最终目标

FlyEnv-Rust 已完成第一轮 Native Shell + Rust PoC。现有 Nginx 模块已经具备真实的服务管理、版本扫描及下载安装、Homebrew 终端交互、配置文件编辑、日志查看、主题及中英文切换等能力，并已在 macOS arm64 上进行实际验证。

原技术选型结论为 **CONDITIONAL GO**。本轮不是重新做技术选型，也不是重新开发 Nginx，更不是开始全面迁移其他软件模块。

当前需要解决的问题：PoC 的代码以 Nginx 为中心组织，许多本应由整个应用共享的 UI、业务模型、下载、文件、进程、终端和包管理能力与 Nginx 耦合。若继续照此增加几十个模块，必然产生复制代码、全局入口膨胀、状态所有权混乱等问题。

原版 FlyEnv 已有多年迭代形成的模块体系、公共业务组件、领域模型、后台基础设施、插件协议、特权 Helper 及工程规范。**必须以原版架构为蓝本，在 Rust/NSH 中继承其有效的领域设计和业务边界，而不是自由设计一套与 FlyEnv 无关的通用架构。**

本轮最终目标：

1. 将当前 PoC 重构成可以持续迁移原版 FlyEnv 数十个模块的正式工程底座。
2. 使 Nginx 成为公共业务能力的使用者，而不是公共业务能力的拥有者。
3. 继承原版模块注册、公共 UI、领域对象、操作 Controller、后台模块、状态所有权和插件设计。
4. 保持现有 UI、交互、数据格式、安全边界以及已验证的 Nginx 功能，不发生非必要的行为变化。
5. 建立可执行的架构约束和回归测试，避免后续 AI 开发再次破坏模块边界。
6. 使用最小第二模块验证可复用性，而非仅仅整理目录。

**最终判断标准：新增一个服务模块时，除模块自身代码、资源及正常的注册/构建配置外，不需要修改通用应用框架、通用业务组件或复制公共后台实现。**

---

## 1. 工作环境与参考资料

### 1.1 仓库

- 目标仓库：https://github.com/xpf0000/FlyEnv-Rust
- 原版仓库：https://github.com/xpf0000/FlyEnv
- 本次 Review 参考提交：
  - FlyEnv-Rust：`679d43e76334b5a41e18682ae73b8e6fc83e3aa7`
  - FlyEnv：`c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`

参考提交用于定位此前 Review 的证据，不要求将当前工作树回退到这些版本。以当前本地源码为实际执行依据，记录两个仓库的 HEAD、分支和未提交修改；发现差异时重新核对实际实现。不得覆盖用户已有修改，不得修改原版 FlyEnv 仓库。

默认从 FlyEnv-Rust 根目录执行，优先读取相邻目录 `../FlyEnv`。若原版不在此位置，先检查本地工作区并使用已存在的副本；仍不存在时，可以按需获取公开原版源码到独立参考目录，不得覆盖任何现有目录。

### 1.2 必读：FlyEnv-Rust

- `AGENTS.md`、`README.md`、`docs/DEVELOPMENT.md`、`nsh.json`、`Cargo.toml`
- `docs/FINAL-REPORT.md`、`docs/TECHNICAL-DESIGN.md`、`docs/FEATURE-MAPPING.md`
- `docs/GATE-0.md` 至 `docs/GATE-6.md`
- `docs/TERMINAL-FEASIBILITY.md`、`docs/PLUGIN-FEASIBILITY.md`、`docs/PLATFORM-COMPATIBILITY.md`、`docs/PERFORMANCE-REPORT.md`
- `docs/backend-evidence.md`、现有测试、验证脚本、截图与证据
- `.agents/skills/nsh/SKILL.md`、`.agents/skills/nsh-design-guides/SKILL.md`、`.agents/skills/ohmyrust/SKILL.md` 及所需 references

### 1.3 必读：原版 FlyEnv（重点，不可只阅读目录）

| 设计领域 | 原版参考路径 |
|---|---|
| 工程原则 | `AGENTS.md`、`.codex/skills/flyenv-module-boundaries/SKILL.md`、`docs/skills/flyenv-failure-boundaries/` |
| 模块注册 | `src/render/core/AppModules.ts`、`src/render/core/type.ts`、`src/render/core/Module.ts`、`src/render/core/ASide.ts`、`src/render/router/` |
| Nginx 页面 | `src/render/components/Nginx/{Module.ts,Index.vue,aside.vue,Config.vue,Logs.vue}` |
| 对照模块 | `src/render/components/Redis/`、`Apache/`、`Mysql/`、`PHP/`、`PHPFPM/`、`Nodejs/`（按需阅读，至少对照一个服务和一个非服务模块） |
| 公共业务 UI | `src/render/components/ServiceManager/`、`VersionManager/`、`Conf/`、`Log/`、`Aside/ServiceSwitch.vue`、`XTermExecDialog/` |
| 领域模型 | `src/render/core/Module/{Module.ts,ModuleInstalledItem.ts,ModuleStaticItem.ts,ModuleHomebrewItem.ts,ModuleMacportsItem.ts,ModuleSdkmanItem.ts}` |
| 长任务 Controller | `src/render/components/VersionManager/brew/{Controller.ts,UpgradeController.ts}`、`ServiceManager/VersionDeleteController.ts` |
| 后台模块 | `src/fork/module/{Base,Nginx,Redis,Brew,Version}/`、`src/fork/BaseManager.ts` |
| 后台公共能力 | `src/fork/util/`、`src/fork/TaskQueue.ts`、`src/shared/{ForkPromise.ts,Process.ts,ServiceProcessIdentity.ts,ServiceStop.ts,TaskQueue.ts}` |
| 应用生命周期 | `src/main/core/{ServiceLifecycle.ts,ServiceProcess.ts,ServerManager.ts,NodePTY.ts,HomebrewOperationCoordinator.ts,ManagedVersionDirectory.ts}` |
| 插件 | `plugins/kafka/`、`plugins/llamacpp/`、`src/shared/plugin/`、`src/fork/PluginLoader.ts`、`src/main/core/PluginWorkerRegistry.ts`、`src/main/plugins/PluginManager.ts` |
| 特权接口 | `src/helper-go/contract/{README.md,helper-contract.json}`、`src/fork/Helper.ts`、`src/helper-go/` |
| 持久化/语言/主题 | `src/render/util/{Storage.ts,Theme.ts}`、`src/render/store/`、`src/lang/` |

阅读这些文件的目的不是复制每一行代码，而是识别已经成熟的业务模型、所有权、扩展点、异常路径和复用方式。原版历史实现与最新工程规范冲突时，优先继承最新规范和经验证的行为，而非复制历史债务。将差异记入架构决策文档。

---

## 2. 工作范围与不可突破的边界

### 本轮必须完成

- 前端模块化、应用 Shell、公共 UI 和公共业务组件。
- 前端领域模型、模块状态与长任务 Controller。
- Rust 公共基础设施与业务层抽取、模块接口与注册、Native Shell Adapter 瘦身。
- Nginx 全功能回归、测试迁移、最小第二模块复用验证、架构检查、开发文档及 Skill。

### 本轮不做

- 不全面迁移 PHP、MySQL、Redis 等其他业务模块；Redis 仅作为后文的最小架构验证切片。
- 不开发完整插件市场，不实现任意第三方代码加载，不宣称现有 Vue/Node 插件可直接运行。
- 不重写或安装现有 Go Helper，不接管原版特权服务；只设计边界与迁移契约。
- 不要求本轮完成 Windows/Linux 全部实际功能或实机验证，已有平台代码必须保留，未验证项如实记录。
- 不重新设计产品 UI，不无故改变现有交互、应用标识、数据根、目录布局、语言文案或发行版本。
- 不引入 Electron、WebView、DOM、Node.js 应用运行时或替代 Native Shell 的 GUI 框架。
- 不为追求目录形式创建空 crate、空文件、占位服务或没有真实消费者的复杂抽象。

### 行为与安全约束

现有 PoC 不是可任意删除的实验代码，它是已经通过验证的回归基线。任何重构都必须保留其安全机制、错误处理、状态语义和真实操作链路。

尤其保留 `FLYENV_POC_HOME` 隔离、目录实例锁、路径归属及符号链接检查、进程所有权、下载校验及取消、暂存发布与清理、配置 revision 冲突及编码处理、日志有界读取、终端恢复及资源回收、Homebrew 危险操作确认。具体以当前源码和历史测试为准。

不得修改真实原版 FlyEnv 数据、许可证、系统配置、正在运行的服务、用户已有 Homebrew 软件。测试使用独立临时数据根、非特权回环端口和本次测试创建的进程。不得无条件 sudo、以 root 启动 UI、使用广泛的 killall/pkill、擅自卸载软件或降低安全校验。需要外部授权的操作单独报告，不能绕过授权来完成 Gate。

---

## 3. 工具与执行纪律（必须使用 ohmyrust）

### 3.1 Native Shell

使用仓库已安装的 NSH Coding Skill 和 Design Skill。先确认 `nsh` 实际版本、`nsh.lock`、Rust toolchain、生成的 `.nsh/` runner 和 TS 类型，阅读当前版本实际 API；禁止臆造组件、生命周期、响应式或 native module API。

当前 PoC 已实际使用 `nsh/base` 的 Terminal、Editor 等组件，重构优先复用现有可运行实现，不重新寻找终端模拟器或换技术栈。

保留 `App.tsx`、`nsh.json`、`ext/` 等 NSH 工具要求的入口；调整 theme 路径、Cargo workspace 成员或资源路径时同步修改相关配置。不要将生成的 runner 或类型文件当作手写业务源码。根 `Cargo.lock` 与已跟踪的 `.nsh/rust/Cargo.lock` 必须保持可重建和一致的依赖约束。

### 3.2 ohmyrust

必须实际使用 `.agents/skills/ohmyrust/SKILL.md`，不能仅在文档中声称使用。

首先执行 `ohmyrust --help`、相关子命令的 `--help` 并读取本地 Skill。若 CLI 未安装，按照该 Skill 或官方说明安全安装；不擅自覆盖用户全局配置。以下命令是执行意图，参数以本地版本为准：

```bash
ohmyrust doctor --cwd "$PWD" --json
ohmyrust audit --cwd "$PWD" --json
ohmyrust gate --cwd "$PWD" --strict --json
ohmyrust deps --cwd "$PWD" --json
```

必要时使用 port 分析原版和 init --dry-run 检查工程配置；本仓库已经初始化，不得重新套模板或引入 Rune。按需使用构建缓存能力，不能重复叠加 RUSTC_WRAPPER。

Gate A0 保存基线 doctor/audit/gate 证据。Rust 改动阶段执行适用的增量质量检查，最终执行完整严格 gate 和依赖检查。第三方依赖、NSH 生成 runner、环境缺失造成的历史告警应与手写源码问题区分，记录实际输出，不得通过放宽 lint、吞掉失败或删除测试伪造通过。

### 3.3 Git 与执行节奏

- 先 `git status --short --branch`、`git rev-parse HEAD`；有未提交工作时保护它，不能 reset/clean/stash 用户改动或擅自切换破坏工作树的分支。
- 建立独立重构分支或使用用户指定分支；如环境不适合切换，则在现有分支有序提交，说明原因。
- 每个 Gate 分小步重构，先移动并保持行为，再抽取职责和调整依赖；每个 Gate 必须保持可构建、可回归。
- Gate 验收通过后可以创建独立本地 commit，禁止擅自 push、force push 或合并远程分支。
- 不要在 Gate 之间无意义地等待确认；持续执行，除非需要真实系统变更授权或遇到无法安全继续的阻塞。
- 文档记录实际命令、退出码、平台、测试覆盖、未执行项和当前 commit。失败应明确标记，不得把编译通过当作实机通过。

---

## 4. 目标架构与目录

采用 **模块化单体（Modular Monolith）+ Cargo Workspace + 模块化 TSX UI**。继承原版 FlyEnv 职责分层，但不复制 Electron 的 Main/Renderer/Fork 多进程形态。

| 原版 | FlyEnv-Rust 目标 |
|---|---|
| render/components 中的业务模块 | `src/modules/` |
| render/components 中的通用业务组件 | `src/components/` |
| render/core、store | `src/core/`、`src/store/` |
| main/core | `crates/application/` 与公共业务层 `crates/core/` |
| fork/module、Base | `crates/modules/`、`crates/core/`、`crates/module-api/` |
| shared、fork/util | `crates/shared/`、`crates/platform/` |
| IPC、ForkPromise | `src/bridge/`、`ext/flyenv-native/`，类型化接口和任务事件 |
| NodePTY、XTerm | `crates/terminal/`、NSH Terminal 公共组件 |
| helper-go | 现有 Helper 的协议边界，未来 Rust Client 接入 |
| plugins | 未来插件 manifest、模块注册及受控 Host API |

### 4.1 建议目录

以下为目标结构和职责约定，不是必须一次创建的文件清单。路径可随实际 NSH 工具约束小幅调整，但必须写明原因，不得改变依赖方向。文件命名沿用原版熟悉的 TSX 模块命名及 Rust snake_case 规范。

```text
FlyEnv-Rust/
├── App.tsx                       # NSH 入口，窗口与宿主生命周期接线
├── nsh.json / nsh.lock
├── Cargo.toml / Cargo.lock
├── src/
│   ├── app/                      # 应用组装、Shell、Bootstrap、Lifecycle、Router
│   │   └── layout/               # Aside、TitleBar、Main 等
│   ├── components/
│   │   ├── UI/                   # Button、Switch、Select、Dialog、Icon 等
│   │   ├── ModulePage/           # 通用模块布局及 Tabs
│   │   ├── ServiceManager/       # 通用服务与已安装版本 UI
│   │   ├── VersionManager/       # 通用版本管理，static/、brew/ 按需组织
│   │   ├── Conf/                 # 公共配置编辑器与通用表单
│   │   ├── Log/                  # 公共日志查看
│   │   └── Terminal/             # NSH Terminal 视图与会话 Controller
│   ├── modules/
│   │   ├── Nginx/                # Module.ts、Index.tsx、Aside.tsx（如需）、Config、Logs、Api、Store
│   │   └── Setup/                # 主题、语言等设置模块
│   ├── core/
│   │   ├── AppModules.ts         # 响应式模块注册表
│   │   ├── Module/               # 模块、安装版本、静态包、Homebrew 等领域对象
│   │   └── Notification.ts       # 公共通知能力
│   ├── store/                    # 应用级共享状态，不是模块状态仓库
│   ├── bridge/                   # 类型化 client、error、events、公共协议
│   ├── lang/                     # 公共中英文词典、注册/回退
│   ├── theme/                    # NSH theme、token、accent
│   └── util/                     # 小型、明确的通用工具
├── crates/
│   ├── application/              # AppContext、组装、registry、生命周期、settings
│   ├── core/                     # service、version、download、install、package_manager、task、config、logging
│   ├── shared/                   # 通用 error、types、archive、filesystem、network、checksum
│   ├── platform/                 # process、paths、environment、平台适配
│   ├── terminal/                 # 通用 PTY/session/manager/command/output
│   ├── module-api/               # manifest、capability、模块接口、公共业务契约
│   └── modules/
│       └── nginx/                # Nginx 特有逻辑、资源、测试
├── ext/flyenv-native/             # NSH 适配、桥接分发、回调、Editor 语言注册
├── assets/                       # 保留现有图标和视觉资源
├── scripts/ / tests/ / docs/
└── .agents/skills/
```

建议 crate 名为 `flyenv-application`、`flyenv-core`、`flyenv-shared`、`flyenv-platform`、`flyenv-terminal`、`flyenv-module-api`、`flyenv-nginx`。保留已有 crate 的 package name 以减少测试命令变化。模块 crate 放在 `crates/modules/`，避免未来几十个模块平铺根目录。

Workspace 显式包含实际存在的公共 crate 和 `crates/modules/*`（不要保留会误匹配目录的旧 `crates/*`）；检查 NSH runner 的路径依赖及 Cargo metadata。若某个边界尚无独立 crate 的必要，可先以清晰 Rust 子模块实现，说明合并理由，不能用此作为继续把通用能力留在 Nginx 中的借口。

### 4.2 依赖规则（强制）

箭头表示允许的源码依赖方向，不表示每个 crate 都必须依赖其全部下游：

```text
ext/flyenv-native ──> application ──> modules/nginx
                           │                │
                           ├──> core <───────┤
                           ├──> terminal     │
                           └──> module-api <─┘
                                  │
core ──> module-api / terminal / platform / shared
terminal ──> platform / shared（如需）
platform ──> shared（如需）
module-api ──> shared（仅基础类型，如需）
shared ──> 无其他 FlyEnv crate
```

- `application` 是组合根及应用运行时，不是所有业务代码的容器；实际模块注册可在唯一组装文件中完成。
- `module-api` 只包含业务契约，不依赖 `core` 实现、`application`、具体软件或 NSH。
- 任何通用 crate 不得反向依赖 `modules/nginx` 或其他软件 crate；软件模块不直接依赖其他具体软件模块，跨模块协作经过应用级接口。
- Rust 业务 crate 不依赖 `nsh-*`；NSH 专属高亮、控件与 bridge 调度保留在适配层。
- 前端 `app` 可以在唯一组装/注册入口导入模块；通用布局、组件、领域模型、bridge、store 不得导入具体模块实现。
- `src/modules/*` 只使用公共组件、领域契约、bridge 和自身资源；不得将其他模块私有类型或业务导入当前模块。
- 不机械地把 `util`、`shared`、`common` 变成杂物目录。通用业务行为放 core，基础技术操作放 shared，OS 能力放 platform，应用组装放 application。

---

## 5. 关键设计要求

### 5.1 模块体系：继承 AppModuleItem、Module.ts 和 AppModules

参考原版 `AppModuleItem`、Nginx `Module.ts`、`AppModules.ts`。

优先延续已有领域术语：`typeFlag`（稳定模块 ID）、`moduleType`、`label`、`icon`、`asideIndex`、`isService`、`isTray`、平台限制、页面及可选自定义侧栏。不要创造多个彼此含义重复的 ID 或 registry。

模块定义应能表达服务型模块、语言型模块、工具模块、设置页面以及未来插件。可按能力组合 Service、Version、Config、Logs 等，而非强制所有模块实现全部接口。

以下为概念示例，按实际 NSH 类型实现：

```ts
export const nginxModule = {
  typeFlag: 'nginx',
  moduleType: 'webServer',
  label: 'Nginx',
  icon: 'nginx',
  asideIndex: 2,
  isService: true,
  isTray: true,
  index: NginxPage,
  capabilities: ['service', 'versions', 'config', 'logs'],
}
```

- 保留当前 71 个已映射导航项的现有顺序、图标、分类、平台过滤和未迁移提示（具体数量以当前源码为准）。未迁移项明确不可用，不提供假服务状态。
- 已迁移模块以独立定义注册，应用 Sidebar、路由、主内容、通用服务开关根据 registry 和能力渲染。不得在 Shell 出现 `id === 'nginx'` 或 `activePage === 'nginx'` 等业务分支。初始导航默认 Nginx 可以是配置，而非应用框架特例。
- 不要求 NSH 支持 Vite `import.meta.glob`。如果不支持，使用单一显式注册文件或可验证的构建时生成机制。
- 注册重复 ID、未知模块、平台不可用、移除当前模块等必须有确定行为。未实现第三方动态加载时不要暴露伪装的插件安装能力。
- 前后台模块清单要有一致性检查，允许导航占位项与真实后台能力有明确区别。

### 5.2 公共业务 UI：恢复原版的复用能力

原版 `Nginx/Index.vue` 仅组装 ServiceManager、VersionManager、Config、Logs。新版应该达到同样效果，而不是用 Nginx 名称包装一个仍然硬编码的通用组件。

```tsx
// 目标意图，不是 NSH 已存在 API：
<ModulePage module={module}>
  <ServiceManager module={module} />
  <VersionManager module={module} />
  <NginxConfig />
  <NginxLogs kind="error" />
  <NginxLogs kind="access" />
</ModulePage>
```

- `ServiceManager`：通用已安装列表、选择、刷新、操作、备注、扫描目录和状态交互。模块特殊操作使用明确的扩展点/回调/slot，不添加模块 ID 分支。
- `VersionManager`：根据模块支持的安装来源展示 Static/Homebrew；下载进度、取消、卸载、刷新等由领域对象和 Controller 驱动。MacPorts、SDKMAN 等未来适配来源本轮不必实现。
- `Conf`：通用 Native Shell Editor、行号、查找替换、保存、冲突、未保存状态。Nginx 指令解析、常用配置表单及语言 ID 放模块侧；提供文件操作接口和可选通用表单组件。
- `Log`：通用日志视图、滚动、搜索、增量游标、清空确认和错误处理；Nginx 日志类型及路径策略由模块提供。
- `Terminal`：通用 PTY session 视图、输出、输入、resize、隐藏和恢复；不负责选择 Homebrew 软件包或拼接 Nginx 命令。
- `UI`：拆分现有 `ui.tsx` 中真实需要复用的控件，保留已验证样式、testID、可访问性及交互。无需逐个包装所有 NSH 控件，也不要建立第二套与 NSH 冲突的设计系统。
- 主题 Token 和公共语言切换继续全局即时生效；模块私有文案可随模块组织并接入公共 i18n。保留当前词典和翻译回退行为。

### 5.3 前端领域模型与状态所有权

参考原版 `core/Module/Module.ts`、`ModuleInstalledItem.ts`、`ModuleStaticItem.ts`、`ModuleHomebrewItem.ts`。保留这些领域概念和共享业务流程；实现可采用 TS class、组合对象、普通函数 + NSH signal，禁止机械移植 Vue/Pinia 或浏览器 API。

- `Module` 管理模块自身的已安装版本、在线版本、安装来源及相关操作入口。
- `ModuleInstalledItem` 或等价领域对象统一 start/stop/restart/check 的前端业务协调；公共流程只实现一份。模块专属参数由模块注册的 typed provider/extension 提供，相当于原版 startExtParam/stopExtParam。
- Static/Homebrew 等安装来源各自有领域对象及 Controller；有实际需求再扩展其他来源。
- UI 领域对象不复制 Rust 的进程、安装、文件、权限等真实业务逻辑。

| 状态 | 所有者 | 典型例子 |
|---|---|---|
| View State | 挂载的 TSX Component | dialog、hover、过滤、输入控件 |
| Domain State | 对应模块或共享领域对象 | 模块选中版本、扫描目录、已安装列表 |
| Operation State | 模块局部或公共业务能力专属 Controller | 下载、安装、删除、终端任务协调 |
| Process State | Rust runtime/manager | PID、端口、PTY、下载任务最终状态 |
| App State | 应用级 store/service | 主题、语言、当前路由、通知 |
| Document State | 文档 Controller，生命周期明确 | 配置草稿、revision、dirty、外部冲突 |

严格继承原版 `flyenv-module-boundaries`：**状态按生命周期分配所有者，而不是按首次触发它的页面。**

禁止新建一个包揽所有模块私有状态的全局 store；禁止用全局 loading map 代替实际操作 Controller。后台工作可以统一由 Rust 管理，前端仍由具体领域 Controller 持有其操作状态、订阅、通知和清理责任。通知中心可以统一接收通知，但不负责拥有操作。

每个长任务在计划中填写操作契约：owner、启动条件、不可变请求快照、任务/会话 ID、进度事件、终态、取消、重复调用、页面离开/重进、错误重试、应用退出、资源回收、对应测试。必须明确下载完成不等于安装成功；隐藏终端不等于关闭 PTY；命令成功而刷新失败是可表达的部分成功，而非虚报整个操作成功或失败。

### 5.4 Rust 公共业务与基础设施

参考原版 Fork/Base、Fork/util、Shared、Main/Core。采用 Rust Trait + Composition，不建立一个包揽所有职责的 `Base` 巨型 trait，也不要求每个模块都实现不支持的能力。

| 当前 PoC 代码 | 通用部分迁移方向 | 留在 Nginx 的部分 |
|---|---|---|
| `crates/nginx/src/download.rs` | HTTP 下载、进度、取消、任务管理、安装暂存/事务原语 | Nginx catalog 参数、URL 约束、版本目录、安装校验及规则 |
| `archive.rs` | 安全解压、路径校验、限制及清理 | 具体归档格式选择、布局、可执行文件权限策略 |
| `github.rs` | 仅抽取确实通用的 HTTP/GitHub metadata 客户端及校验原语 | Nginx 发布源、资产选择、sidecar/历史 hash 策略 |
| `files.rs` | 编码、revision、原子写入、有界日志读取及轮转原语 | Nginx 配置与日志定位、允许路径和特有策略 |
| `scan.rs` | PATH/目录扫描、命令探测、通用去重工具 | nginx 版本解析、候选位置、安装识别规则 |
| `service.rs` | 进程所有权、受控启动/停止、状态、超时、退出/回收公共能力 | nginx -t、启动参数、daemon/pid 配置、Nginx 停止策略 |
| `lib.rs` | AppContext、目录/实例管理公共原语、模块注册与错误边界 | Nginx 数据根及 module 实例、专属资源、私有状态 |

抽取过程先阅读并理解现有安全逻辑，不为了通用化丢弃限制。公共下载器不是任意 URL 安装执行器，公共文件服务不是任意路径读写 API，通用进程管理器不是任意 root 命令执行接口。软件模块提供安全策略、所有权信息、安装规则和结构化参数；公共服务执行明确契约。

- `shared`：不依赖具体软件的基础能力。
- `platform`：OS 路径、环境变量、进程及权限差异。软件专有平台分支允许留在模块。
- `core`：可跨模块使用的下载、安装、版本、服务、配置、日志和包管理流程。
- `module-api`：定义实际需要的 Manifest、Capability、Service/Version 等强类型接口。
- `application`：显式组合依赖，管理服务实例、模块注册、设置和退出生命周期；避免 `global.Server` 式隐式全局和无法测试的单例。

接口按需设计。例如 ServiceProvider 可提供进程启动规格、停止策略、预检查，实际执行由通用管理器完成。不是要求所有软件均能使用同一种启动策略：MySQL 等特殊停止逻辑应有可扩展接口。只对已知稳定的共性抽象，并使用原版其他软件作为反例检查。

内部使用 typed struct/enum/Result；不得让 Rust 业务层普遍接收 `serde_json::Value`、字符串 method 后再解析。JSON 可保留为 NSH transport/插件协议及磁盘序列化格式，不要求更换已经验证的传输机制。

### 5.5 终端、Homebrew 与任务生命周期

当前 `crates/terminal/src/command.rs` 和 `brew.sh`、`src/Terminal.tsx` 均有 Nginx/Homebrew 专属逻辑，`FlyEnv.tsx` 跟踪隐藏安装会话。这是本轮必须实际拆除的耦合，不是简单移动目录。

目标：

```text
Nginx module / VersionManager Controller
          -> PackageManager / Homebrew Provider
          -> 受验证的结构化 CommandSpec + 会话所有者
          -> TerminalManager / portable-pty
          <-> NSH Terminal view
```

- Terminal 仅管理通用 PTY、会话 ID、owner/key、输入输出缓冲、resize、结束状态、关闭和清理；不认识 nginx、brew、install/uninstall 业务含义。
- Homebrew provider 负责登录 Shell PATH、可信 brew 路径、formula 及操作参数、确认要求、任务互斥、结果与刷新。现有固定命令安全语义必须保留，不得将用户输入直接拼接进 shell 字符串。
- 终端前端接收会话引用和显示标题；不能从 `action` 自行构造 `brew ... nginx`。多模块安装任务/session key 不可相互覆盖。
- 会话对象与视图生命周期解耦，保留当前隐藏/恢复、输入顺序、终端输出游标、退出码、Ctrl+C、输出上限和已验证 IME 行为。
- Rust 后台任务提供稳定任务 ID 或等价身份、快照、取消和终态。允许使用现有适当频率的轮询或事件桥，不强制引入全局 EventBus/复杂异步框架；订阅必须有所有者和清理路径。高频终端字节流不经过低频通用通知系统。
- 不因前端页销毁自动取消安装或丢失进度；重进页面恢复同一任务状态。对真正结束会话与应用退出采用明确资源策略。
- 避免在全局 registry 锁持有期间执行阻塞 I/O 或长时间 wait，逐步验证竞态、任务互斥、关闭/重开与回收顺序。

### 5.6 Native Shell Bridge：薄适配层

当前 `ext/flyenv-native/src/lib.rs` 同时持有 Nginx Backend、Nginx 路由、设置、进度轮询、NSH 注册，且 `nginx::Backend::dispatch` 再次解析 JSON。

目标：

- `src/bridge` 提供通用传输 client、结构化 BackendError、订阅工具；Nginx 专用类型及 API 放在 `src/modules/Nginx/` 或其领域契约中。
- Rust 原生扩展负责 NSH 注册、序列化/反序列化、调用 context、工作线程/异步调度、回调调度、取消订阅、Editor 语言适配。
- 业务方法直接使用类型化参数。保留 `FlyEnv.request(route, body)` 等已验证的 transport 亦可，但 route 到 typed command 的转换应在应用入口/协议边界，不能穿透所有业务层。
- 业务路由按模块/能力注册或分组，禁止扩展入口随着每个模块不断增长专用分支。允许唯一组合根显式装配具体模块，不允许通用 bridge 自身包含 Nginx 状态或业务。
- 现有错误码、数据形状、进度及终态兼容；需要改变接口时，前后台、测试、脚本和文档必须同步，并记录兼容策略，不保留两套独立业务实现。
- 继续使用经验证的 `CallCx` 调度与 worker 边界，不能把历史已经修复的同步方法启动响应式任务问题重新引入。

### 5.7 应用设置、数据与平台边界

- 原有 `settings.json`、`nginx-preferences.json`、Nginx 安装根及现有配置、日志、PID 等数据布局保持可读取；移动代码不等于迁移数据。若确需变更，先做兼容读取、版本化迁移与回退测试，不擅自执行真实用户数据迁移。
- 全局 theme/locale/accent 属于 application；Nginx 自定义扫描目录、备注、选中版本属于模块。原子写入、序列化、路径校验可共享。
- AppContext 明确数据根、平台能力和公共 manager 的拥有者。维持实例锁及原有路径保护，避免拆分后锁生命周期过早结束。
- App 退出流程由应用 Lifecycle 协调 dirty 文档、服务、下载、终端及订阅，不能直接停止一个硬编码 Nginx 服务；保留现有退出确认与服务停止语义，明确错误和退出取消后的状态。
- 原版 Helper-Go 的 `helper-contract.json` 及已存在的安全认证、白名单、权限限制是未来对接依据。本轮只记录 Rust client 计划、协议版本、身份/数据根兼容性与拒绝越权策略；不实现可任意调用的 privileged API，不接管原版 helper。

### 5.8 插件准备

参考原版 `PluginManifest.ts`、`PluginRuntime.ts`、Kafka/llamacpp 插件、`PluginWorkerRegistry.ts`。

继承 stable module ID、manifest/version/platform、可选能力、模块注册和资源生命周期。内置模块可以用静态注册；未来插件进入相同领域 registry，但使用独立身份、授权、版本兼容及隔离。原版 API v1/v2 的 manifest 字段可作为设计参考，不承诺新运行时的二进制或 API 兼容性。

本轮仅完成内部模块边界，并记录 future Host API/插件加载的决策及风险。禁止将可信内置页的 `FlyEnv.request` 直接暴露给不可信插件，禁止将签名等同于权限隔离。Native Shell TSX 动态包与 Rust 原生扩展动态加载是两回事，需后续独立实机验证。

---

## 6. 分阶段执行计划：Gate A0–A6

各 Gate 均须交付真实代码（A0 为分析基线）、回归结果及独立文档。优先做保持行为的渐进式重构，不允许一次性删除现有实现再从零写一个替代项目。允许因依赖顺序微调单个小步骤，但不得跳过验收或将未完成项视为通过。

### Gate A0 — Architecture Audit & Baseline

目标：先建立原版架构映射、现有实现地图、可重现的回归基线，再修改代码。

1. 检查 Git 状态、NSH/Rust/ohmyrust 版本、依赖和生成 runner。确认旧项目源码位置与实际提交。
2. 阅读第 1 节原版源码，并至少追踪三条完整业务链路：服务启停、静态下载、Homebrew 安装任务；另追踪配置保存、日志和终端恢复。
3. 对现有 PoC 建立文件职责表、调用关系图、Cargo 依赖图、跨页状态及后台任务所有权表、数据目录和路由契约表。
4. 记录已确认的重点耦合：`src/FlyEnv.tsx` 的 Nginx 分支及全局退出，`src/store.ts` 的通知/模块状态混合，`src/Files.tsx` 的通用与专属职责混合，`src/Versions.tsx` 和 `src/Terminal.tsx` 的 Nginx 耦合，`crates/nginx` 中公共能力，terminal 中 `brew.sh` 的 nginx 硬编码，native extension 与 Nginx 的双层 dispatch。若当前分支已改善，按实际状态更新清单。
5. 使用现有测试命令建立基线。保存关键截图、现有 UI testID、实际运行的 Nginx 工作流结果、数据样本以及 ohmyrust 检查结果。性能基线使用同等 Nginx 功能切片，不与原版完整应用做简单比例推断。
6. 记录历史未解决项与本轮范围。制定实际迁移顺序、依赖边界、接口草案和每个长任务的 operation contract。

交付：

- `docs/architecture/ARCHITECTURE-AUDIT.md`
- `docs/architecture/LEGACY-MAPPING.md`
- `docs/architecture/TARGET-ARCHITECTURE.md`（依赖图、目录、职责、关键决策、状态所有权、接口契约）
- `docs/architecture/BASELINE.md`
- `docs/architecture/GATE-A0.md`

验收：每个目标抽象都有现有代码或原版多模块场景作为依据；所有关键旧行为可定位到源码与测试；已知基线失败清楚区分。尚未完成基线时不得大范围重写。完成后继续 Gate A1，不需要等待人工批准。

### Gate A1 — Application Shell & Module Registry

目标：继承原版 `AppModules` / `Module.ts`，先消除 AppShell 与 Nginx 的直接耦合。

1. 保持 NSH 根入口，拆分 AppShell、布局、Aside、TitleBar、Main、Router、Bootstrap、Lifecycle；不要改视觉设计。
2. 建立 `ModuleDefinition`（或沿用 `AppModuleItem` 命名）与响应式注册表，统一渲染真实模块和未迁移模块。保留 71 项导航映射（实际数量以本地源码为准）。
3. 将 Nginx 自身的 Tabs、页面组装、模块专属操作移入 `src/modules/Nginx/`；将设置移入 Setup 模块。将原有侧栏开关接入通用 service capability。
4. 将全局通知与 Nginx store 分开；将模块初始化、状态刷新及退出注册从 Shell 中移出。可先通过显式适配接口包装现有实现，后续 Gate 再逐步替换。
5. 主题、语言、导航选择、侧栏折叠、窗口尺寸及退出确认均保持行为。保留实际 NSH 响应式 API 和 testID；不引入 Web 框架。
6. 测试重复注册、未知模块、平台过滤、排序、未迁移项、非服务型模块以及应用退出/取消。

验收：AppShell、Aside、TitleBar、Router、Lifecycle 不导入 Nginx 实现，也不出现 Nginx 专属分支；只允许唯一组合根进行显式模块注册。新增一个简单无服务测试模块不修改通用框架。现有 Nginx 与 Setup 可正常打开，UI 关键截图保持一致。

输出 `docs/architecture/GATE-A1.md`。

### Gate A2 — Shared Business Components

目标：恢复原版 ServiceManager、VersionManager、Conf、Log、Terminal 公共组件体系。

1. 按第 5.2 节将 `NginxService.tsx`、`Versions.tsx`、`Files.tsx`、`Terminal.tsx`、`ui.tsx` 分拆，真实抽取通用行为和可复用组件。
2. Nginx 页面成为简单组装层；模块特定指令、配置表单、日志路径、来源描述保留在模块。
3. 公共组件通过明确 provider/领域接口接收业务，不通过 import Nginx store、全局当前 Nginx 或模块名称判断实现功能。
4. Static 和 Homebrew 页面使用通用来源模型；若后台仍是旧路由，本 Gate 可先由 Nginx adapter 包装，不复制第二份业务逻辑。
5. Terminal 视图与会话 Controller 分离；将 Nginx/Homebrew 标题及安装任务逻辑迁离通用终端。完整 Rust 终端解耦在 A4 完成。
6. 抽取主题、公共词典和模块词典接线，验证深浅色、主题色、中英文、原生编辑器和终端样式。

验收：ServiceManager、VersionManager、Conf、Log、Terminal 公共组件可以接受独立 provider；使用第二个测试 provider 验证数据、状态、操作隔离。现有 Nginx 页面布局、按钮、弹窗、Editor、日志与终端交互回归通过。不因抽象增加大量重复 UI 或无必要 wrapper。

输出 `docs/architecture/GATE-A2.md`。

### Gate A3 — Domain Models & Operation Controllers

目标：继承原版前端领域模型和状态所有权规范，解决跨页面任务、模块私有状态混合。

1. 建立实际被 Nginx 使用的 Module、InstalledItem、StaticItem、HomebrewItem 或等价对象；将通用启停与版本操作集中实现一次。
2. 拆分 `src/store.ts`、`src/bridge.ts` 的模块类型、偏好、服务状态、全局通知、通用通信。将模块私有持久化留在模块，避免新的全局大 store。
3. 将下载、Homebrew 安装、终端会话协调、文档草稿等各自放入正确 Controller；明确 Controller 的 owner 和释放时机，页面只绑定状态及触发操作。
4. 从 `FlyEnv.tsx`/AppShell 删除后台 Homebrew 会话追踪和 Nginx 状态轮询的业务实现。应用级生命周期只协调注册的资源提供者，不拥有各模块业务。
5. 为长任务实现重复调用、终态、进度、重进页面恢复、取消、失败重试、部分成功等契约。底层 Rust 暂时仍使用旧传输方式可接受，但不能留下两套竞争的事实来源。
6. 新增 Controller 测试：页面卸载不丢任务；终态清理订阅；不同模块不会串数据；过期异步回调不覆盖新状态；真实失败不显示成功；退出取消后状态恢复。

验收：任意页面卸载、重进不会破坏下载或安装的真实状态；无通用 loading map；不以 UI 开关值代表真实 PID 状态；模块专属 state 不能污染公共对象；现有测试通过。

输出 `docs/architecture/GATE-A3.md`，包含每项长任务的契约及测试链接。

### Gate A4 — Rust Shared Core & Platform Infrastructure

目标：将 Nginx crate 中的通用基础设施真正抽离，并彻底去除 terminal 对具体软件/包管理器的依赖。

按小步垂直迁移，建议顺序：

1. 公共错误及基础类型、数据路径和原子写入；保留现有错误语义与数据兼容。
2. 安全 archive、checksum、HTTP 下载、进度及取消；保留 URL/资产约束与 Nginx 专属校验策略。
3. 有界配置读写、revision 冲突、日志游标、轮转；保留模块路径策略和所有权校验。
4. 通用进程启动/监督/停止、版本探测及平台适配；不能将 Nginx 专属信号、命令、目录规则变成所有服务的默认行为。
5. 从 terminal 移走 Homebrew Action、brew.sh 及安装互斥业务，将其接入通用 CommandSpec/Session API。由 Homebrew provider 选择 formula，保持固定命令及参数约束。
6. 使用 typed API 代替公共服务中的 `serde_json::Value`；逐个将已有 Nginx 调用切换到抽取后的真实实现，删除已失去调用者的旧实现。
7. 调整 workspace、NSH runner path/lock、测试路径和 `cargo test -p ...` 指引，保持所有适用测试仍可运行。

验收：

- shared/platform/core/terminal 中不存在以具体软件 ID 分支的业务实现或 `brew install nginx` 这样的硬编码；通用协议中的兼容值或测试 fixture 如有例外需说明。
- 不依赖具体模块 crate，也不依赖 NSH。
- Nginx 仍调用原先同等安全级别的真实下载、解包、进程、文件能力。
- 每个抽取的公共能力都有独立测试，不只是从 Nginx 删除测试。
- 测试安全解包路径穿越/链接/重复文件、校验失败、取消和网络中断、文件冲突、日志轮转、进程身份与会话回收等历史覆盖。
- Rust fmt/check/clippy/test 和适用 ohmyrust audit/gate 执行并记录。

输出 `docs/architecture/GATE-A4.md`。

### Gate A5 — Rust Module API, Application Runtime & Bridge

目标：建立正式的 Rust 模块边界、组合根及生命周期，使 Nginx 不再由 Native Shell adapter 特别管理。

1. 将 Nginx crate 移入 `crates/modules/nginx/`（保持 package name），按 module/service/version/config/preferences 等职责组织。
2. 定义实际需要的 capability traits、typed DTO、ModuleManifest；验证服务、非服务、工具等模块不被强制实现全部接口。
3. 建立显式 AppContext、Module Registry、服务/任务/终端资源所有者、设置持久化及退出协调。避免在 `lib.rs` 重新堆积全局 `static`、字符串分发和业务细节。
4. 将 NSH native extension 的 Nginx 单例初始化、专属 download watcher、settings 业务等迁移到对应所有者；仅保留桥接、调度、注册及 NSH Editor 高亮适配。
5. 将 route 解析集中到协议边界，Rust 实际业务方法强类型化。新增接口/事件应通过实际模块注册或明确 router 分组接入；禁止双层 JSON 业务分发继续扩散。
6. 将前后台契约同步，测试合法/非法参数、未知路由、未知模块、重复注册、订阅注销、后台异常、并发请求和退出失败。
7. 整理未来 Go Helper client 与 Plugin Host API 的边界文档；本轮不实现特权操作和不可信插件执行。

验收：除明确的组合根和 NSH 专属语言注册外，adapter 不包含 Nginx 专有业务；模块依赖方向通过检查；后台可以不启动 NSH 即独立测试。前后台真实链路、当前持久化、关闭窗口和退出资源回收保持正确。没有以全局通用调度器名义构造新的巨型 Backend。

输出 `docs/architecture/GATE-A5.md`。

### Gate A6 — Architecture Validation & Regression

目标：证明新架构能够复用，而不只是目录漂亮。

#### A6.1 Nginx 完整回归

按第 7 节重新运行现有 PoC 的有效测试和实际工作流，补充重构引入的边界及生命周期测试；进行相同窗口尺寸、主题与语言的截图对比。现有功能不减少，历史已知问题不被误判为新通过项。

#### A6.2 第二模块最小验证（Redis）

选择原版 Redis 作为对照，证明 Nginx 之外的服务可以接入同一模块体系。**这是最小纵向验证，不是完整 Redis 模块迁移。**

- 阅读原版 Redis `Module.ts`、页面、fork 实现和数据安全约束。
- 建立独立 module definition、专属 provider 与隔离的数据目录、翻译和必要资源；不依赖 Nginx crate/module。
- 实际复用 ServiceManager、模块版本模型、配置编辑器、Log 和公共 Terminal；实际 Redis 二进制可用时，验证扫描、启动、状态、停止、配置读写和日志（使用独立配置、回环高端口、隔离的数据根）。下载器/解压器、Homebrew 等复用可通过通用 fixture 和已有 Nginx 实测证明，不要求 Redis 再进行完整二进制下载或包管理器安装。
- 不自动下载/安装未获授权的系统软件。当前无 Redis 或环境不允许真实运行时，保留实际架构接入与可重复的隔离测试，明确标记 Redis 实机验收 BLOCKED；不能用 fake service 状态冒充真实 Redis。
- 建议作为测试目标、开发专用 feature 或单独验收 harness，不改变正式发行 UI 的未迁移状态；如明确保留最小 Redis 页面，必须标明验证范围，不能伪装为完整模块。
- 证明不同模块使用独立 service/installation/session/task identity，Nginx 和 Redis 的状态、任务、文件不串扰。
- 新增模块只允许正常注册/构建/资源接线，不允许修改 AppShell、Sidebar、通用业务组件为 Redis 特判，也不允许复制 Nginx 通用下载、进程、配置、日志、终端实现。

若第二模块暴露设计缺口，先记录缺口及原版对应场景，修复通用契约，再完成验证；禁止为通过测试硬编码 Redis 分支。用测试证明第三个非服务模块可注册，不要求实际实现该模块。

#### A6.3 自动化架构门禁

新增一个可在 CI/本地运行的架构检查命令，例如 `scripts/check-architecture.py`（具体语言不限，优先利用已有工具）：

- 使用 `cargo metadata --no-deps` 或适当的 manifest/metadata 检查 crate 依赖方向、禁止环依赖和通用 crate 依赖具体模块、禁止业务 crate 引入 NSH。
- 对 TSX/TS import 建立边界检查（能处理相对路径及项目实际 alias，至少覆盖直接导入）；通用 UI/bridge/store 不导入业务模块，具体模块不互相导入私有实现。唯一组合根可注册模块。
- 检查通用组件/终端/后台基础设施的已知业务硬编码回归。明确区分测试、文档、资源和真实生产代码，避免简单全文搜索导致大量误报。
- 对前后台注册 ID 和 capability 对应关系进行可执行的契约校验；占位导航要单独处理。
- 运行所有适用测试和质量检查；增加至少一个负面测试，证明禁止依赖或非法模块引用会使架构门禁失败。

架构门禁不是单纯检查目录是否存在或文件行数。可以报告复杂度和大文件作为 Review 提示，但不使用机械行数上限替代职责设计。

输出 `docs/architecture/GATE-A6.md`、`REGRESSION-REPORT.md`、`SECOND-MODULE-VALIDATION.md`、`ARCHITECTURE-REPORT.md`。

---

## 7. 回归测试与最终验收

### 7.1 已有测试保护

首先阅读现有 `docs/DEVELOPMENT.md`，以下命令来自当前 PoC 已有验证流程。移动代码后按实际路径修正命令和脚本，保留原本的断言、失败覆盖及 ignored 测试含义。不要删除测试、减少断言、伪造快照或将新失败改为 ignored 以通过重构。

```bash
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

cargo test -p flyenv-nginx --locked --test workflow -- --include-ignored --nocapture
cargo test -p flyenv-terminal --locked -- --include-ignored --nocapture

nsh check
nsh test tests/Gate0.test.tsx --target macos
nsh test tests/ui/Appearance.test.tsx --target macos
nsh test tests/ui/EditorCommands.test.tsx --target macos
nsh test crates/terminal/tests/terminal.test.tsx --target macos

python3 scripts/verify-workflow.py
```

上述测试路径及 NSH CLI 参数以本地实际版本为准；若测试移至新目录，明确列出新路径。真实环境相关 ignored 测试须检查前提与副作用后单独执行。无法执行某项时记录具体原因、已执行替代测试及残余风险，不宣称通过。运行 UI 用例前确认隔离环境；E2E 脚本自身使用独立数据目录时保留该行为。

最终还需执行：

- 架构门禁及其负例测试。
- ohmyrust doctor/audit/gate strict/deps（实际版本支持的参数）。
- Native Shell Release 构建/打包（按 README 和本地版本；无需擅自签名、公证、发布）。
- Git diff 检查，确认无无关代码改动、生成缓存和用户数据。

### 7.2 必须复测的实际行为

| 领域 | 核心验收 |
|---|---|
| 基础 UI | 主窗口、侧栏、排序、折叠、Tabs、Switch、Dialog、控件样式、窗口缩放、未迁移提示 |
| 服务管理 | 真实扫描、版本选择与备注、启停/重启、配置检查、HTTP 访问、状态更新、异常退出、端口冲突、安全回收 |
| 版本管理 | 在线列表、真实流式下载、未知总量、进度、取消、校验、解包、安装、卸载确认、失败重试及临时目录清理 |
| Homebrew | 登录环境、brew 版本查询、PTY 交互、安装/卸载授权、退出码、后台任务刷新；真实修改系统的用例需授权，否则待验 |
| 终端 | Shell、ANSI、输入、Ctrl+C、resize、隐藏恢复、缓冲、会话结束、后台退出、输入法/剪贴板已覆盖部分不得退化 |
| 配置 | 读取、编辑、高亮、搜索替换、快捷键、保存、revision 冲突、编码、换行、权限和 Nginx -t |
| 日志 | Access/Error、增量读取、滚动、搜索、复制、清空确认、缺失、增长、截断/轮转、内存有界 |
| 设置 | 中英文、主题、主题色、跟随系统、重启持久化、旧数据格式可读取 |
| 生命周期 | 跨页长任务、重复调用、订阅清理、应用退出确认、退出取消、服务/PTY 安全回收 |
| 多模块 | 独立注册、无硬编码、状态和资源身份隔离、公共 UI 及 Rust 能力可复用 |
| 安全 | 数据目录隔离、实例锁、目录/文件归属、路径安全、进程所有权、下载完整性、危险操作确认均保留 |

### 7.3 性能与平台

- 使用同一设备、同一构建模式、同一数据和同一 Nginx 切片对比重构前后；记录包体积、冷启动、空闲 RSS/CPU、服务页、终端、编辑器和长时间日志等现有可复现指标。统计口径应相同，排除被管理服务本身。
- 目标是不产生明显且无法解释的性能退化；异常结果先复测、分析，再决定是否修复。不要设置没有基线依据的绝对数字或伪造测试值。
- 本轮实机基线为 macOS arm64（如实际开发环境不同，按真实平台记录）。Windows/Linux 有条件时运行验证，没条件则明确写未测。编译通过、平台代码存在、单元测试通过和实际 GUI/PTY/服务通过必须分别记录。
- 原报告提到的 Windows ConPTY、进程树、UAC、文件占用、Linux GTK/glibc、Wayland/X11、macOS Helper/签名公证、IME 候选窗/系统剪贴板及插件宿主仍属于正式选型的独立后续条件。本轮不可将这些未知项标记为已解决。

### 7.4 最终架构验收清单

- [ ] Nginx 只是模块；Shell/Aside/Router/Lifecycle 没有 Nginx 专属业务。
- [ ] 公共 UI 和领域对象由 Nginx 实际使用，非摆设或重复实现。
- [ ] 新模块正常注册即可显示和调用能力，不改通用 Shell。
- [ ] 下载、解包、通用配置文件和日志读取、进程/平台能力不依赖 Nginx。
- [ ] Terminal 与 Homebrew、Nginx 完全分离；PTY 及会话生命周期明确。
- [ ] 前端长任务 Controller、Rust 真实状态和订阅清理有明确边界及测试。
- [ ] 模块私有状态、偏好和业务类型不污染全局 store 或公共接口。
- [ ] 业务 Rust API 强类型，NSH Adapter 足够薄，不重复实现业务。
- [ ] Cargo workspace 和前端 import 边界有自动化门禁，依赖无环。
- [ ] 原 PoC Nginx 真实业务和 UI 行为无非必要退化。
- [ ] 第二模块验证有真实代码及证据，未执行的实机项明确标记。
- [ ] Go Helper 与插件未来的身份、权限及 API 边界记录清楚，但无假实现。
- [ ] 原版项目、真实用户数据和运行服务未被修改。
- [ ] ohmyrust 已实际执行，质量门结果和历史例外有据可查。
- [ ] 文档、Skill、测试、脚本、依赖 lock 与最终源码一致。

---

## 8. 更新项目工程规范（防止后续 Codex 破坏架构）

必须更新目标仓库 `AGENTS.md`，并增加 `.agents/skills/flyenv-module-boundaries/SKILL.md`（按本地 Codex 的 Skill 发现机制确认路径）。以原版 `.codex/skills/flyenv-module-boundaries/SKILL.md` 和 AGENTS.md 的 Module Boundaries / Failure Boundaries 为蓝本，调整为 NSH + Rust 术语。

不要机械复制 Vue、Pinia、IPC、Fork 的实现限制，要保留其业务与工程意图。现有 NSH 与 ohmyrust Skills 继续生效。

至少写入并可检查下列规则：

1. AppShell 只负责应用组装及展示，不能包含具体软件业务。
2. 每个模块独立定义、注册、组织页面、API、配置及私有状态。
3. 新模块首先复用公共 ServiceManager、VersionManager、Conf、Log、Terminal 和领域对象；不允许直接复制 Nginx 代码实现通用功能。
4. 模块私有属性、策略、类型、方法、文案不得进入公共接口、共享模型和全局配置。
5. 模块状态默认由模块自身持有；禁止把模块私有状态散入全局 store。
6. 跨页操作必须由 Controller 拥有完整生命周期；页面只绑定状态及调用命令。真实进程/任务状态以 Rust 为准。
7. 所有长任务必须先写 operation contract，明确进度、终态、取消、重复调用、失败/部分成功、页面重进和清理测试。
8. 通用业务能力和基础设施不能反向依赖任何具体模块。Rust 业务 crate 不能依赖 NSH。
9. 通用服务启停、下载、终端等只实现一份；模块特殊行为通过 provider/capability/策略组合表达。
10. Native Shell extension 只做适配；Rust 业务强类型化。平台分支按职责归属，不复制历史技术栈实现。
11. 系统操作与安全边界不可为方便测试或开发而放宽。特权操作必须遵循受控 Helper 契约。
12. 新抽象必须有已知需求和测试依据；不为了统一而强制所有模块拥有相同 UI、能力或生命周期。
13. 修改架构或增加模块时执行对应架构门禁、NSH 测试、Rust 测试与 ohmyrust 检查。
14. 未经验证的能力不标记已实现；历史失败、已知限制与新回归分别记录。

`AGENTS.md` 保持简明，详细约定、架构依赖图、参考源码和新增模块步骤放入 Skill/架构文档，避免每个开发任务重复阅读大量历史 Gate 报告。

新增 `docs/architecture/ADDING-A-MODULE.md`，提供一个从原版模块定位 → manifest/能力 → Rust provider → TSX module → 公共组件 → 测试 → 注册的完整开发手册。它应与实际源码相符，而非理想化示例。

---

## 9. 最终交付物

### 9.1 代码与工程产物

- 完整可运行的重构后 FlyEnv-Rust 源码。
- 原版领域架构映射及正式 TSX/Rust 模块边界。
- 通用业务 UI、领域模型、Controller、Rust 公共业务层、通用 Terminal、Module Registry 及薄 Native Shell Adapter。
- Nginx 完整回归、最小第二模块验证、可重复的架构门禁与测试。
- 更新的 Cargo workspace/lock、NSH 配置、README、开发手册、AGENTS.md 与 Skill。
- 当前平台可重建的 Release 产物（仅在环境允许时实际构建；不要自动发布）。

### 9.2 文档组织

保留旧 `docs/GATE-0.md` 至 `GATE-6.md`、`FINAL-REPORT.md` 等为第一轮 PoC 的历史证据，不覆盖或篡改其结论。新增独立架构目录：

```text
docs/architecture/
├── README.md                     # 文档索引及当前架构入口
├── ARCHITECTURE-AUDIT.md
├── LEGACY-MAPPING.md
├── TARGET-ARCHITECTURE.md
├── BASELINE.md
├── GATE-A0.md
├── GATE-A1.md
├── GATE-A2.md
├── GATE-A3.md
├── GATE-A4.md
├── GATE-A5.md
├── GATE-A6.md
├── REGRESSION-REPORT.md
├── SECOND-MODULE-VALIDATION.md
├── ARCHITECTURE-REPORT.md
├── ADDING-A-MODULE.md
└── evidence/                     # 精简且可复现的日志、截图、检查结果
```

同步更新根 README、`docs/DEVELOPMENT.md`、文档索引及测试命令，使新开发者可以准确找到当前实现。历史文档中指向旧路径的内容可以保留为历史记录，但应有清晰的当前源码映射和入口。

每个 Gate 文档必须记录：起止提交、实现范围、关键文件、调整决策与理由、实际执行命令及结果、已有回归与新测试、截图/证据链接、未解决风险和结论（PASS / CONDITIONAL / BLOCKED / FAIL）。没有真实证据不能填 PASS。

### 9.3 ARCHITECTURE-REPORT.md 必须回答

1. 原版哪些领域设计与规范被继承？哪些技术实现被替换，原因是什么？
2. 当前实际目录和依赖图是什么？与目标方案有哪些调整？
3. Nginx 模块还拥有哪些职责，哪些已由公共层真实承担？列出原文件 → 新文件映射。
4. 新增第二模块实际改了哪些文件？是否修改公共框架、复制公共能力？
5. 下载、服务、Homebrew、终端、文档草稿的所有者和资源生命周期是什么？
6. 哪些 PoC 行为已回归？哪些未测或有退化？提供证据。
7. 安全机制、错误码、数据格式和目录是否发生变化？若发生如何兼容？
8. Rust/NSH/ohmyrust/架构检查的实际结果是什么？
9. 新旧同功能切片的性能差异如何？哪些指标无法测量？
10. Windows/Linux、Go Helper、插件、未迁移模块仍有哪些明确阻塞与后续工作？

最终结论须区分两件事：

- **架构重构是否验收通过**（PASS / CONDITIONAL / FAIL）。
- **Native Shell + Rust 是否可以作为全产品底座**（维持原 PoC CONDITIONAL GO，除非新增证据确实满足历史全部采用条件；不能因为整理代码便升级为 GO）。

---

## 10. 开始执行

现在从 Gate A0 开始：检查两个仓库和工作树，阅读原版工程规范、公共业务组件与领域对象，读取现有 PoC 报告和实际代码，使用 ohmyrust 建立基线，输出架构映射与执行计划。随后持续完成 A1–A6，每一步保留可运行状态与回归证据。

遇到技术问题时，优先查阅当前版本的 Native Shell Skill、源码及实际运行证据；遇到业务规则不明确时，以原版当前源码和最新工程规范为参考；遇到抽象边界不清时，用第二个真实模块的场景验证，而不是新增更多空层。

不得以仅输出计划、创建目录、重命名文件或写报告结束任务。必须实际实施重构，保留已有真实功能，完成可执行的测试与架构验证。

**本轮最重要的成果不是一个看上去很漂亮的文件树，而是一套延续 FlyEnv 多年工程经验、能够持续迁移和长期维护几十个模块的原生工程底座。**
