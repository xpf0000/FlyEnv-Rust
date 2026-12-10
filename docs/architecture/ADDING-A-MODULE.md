# 接入一个 FlyEnv 模块

从能够独立验证的一项用户操作开始。例如 Nginx 服务启动的完成条件包含本实例持有的进程、前缀内的 PID 和实际 HTTP 响应。工具页只需声明它提供的能力。已有实现分别见 [Nginx 模块](../../src/modules/Nginx/Module.tsx)、[Setup 工具页](../../src/modules/Setup/Module.ts) 和 [Rust capability 契约](../../crates/module-api/src/module.rs)。

## 1. 对照原版和数据边界

先使用[迁移 Skill](../../.agents/skills/flyenv-migration/SKILL.md)定位相邻原版模块、历史修复和回归测试，将迁移决定写入当前任务记录。

从原版 `src/render/components/<软件>/Module.ts` 找到菜单、标签和入口，沿 ServiceManager、VersionManager 或 Conf 的事件走到 `src/fork/module/<软件>/`。记录可执行文件识别、真实参数、配置/日志路径、停止规则、保存格式和数据保护。Nginx 使用 `-t` 及自己的 prefix；Redis 需要考虑持久化数据和其自己的停止语义。原版路径和行为来源见[源码映射](LEGACY-MAPPING.md)。

确定哪些输入由用户选择，哪些资源归当前模块所有。使用 `FLYENV_POC_HOME` 的独立绝对路径，隔离测试的配置、日志和安装目录。启动前核验扫描结果与可执行文件身份，在临时回环端口探测实际服务。卸载前检查归属、运行状态和确认结果。

## 2. 选定 ID、类型与生命周期

令前端 `ModuleDefinition.typeFlag` 和后端 `ModuleManifest.type_flag` 使用同一稳定 ID。列出这次接入会实现的能力和页面。把私有选项、翻译、路径选择、首选版本和真实状态的所有者写下来。公共设置集中在应用；模块数据由自身对象或偏好 provider 持有。[模块定义](../../src/core/AppModules.ts) · [数据根所有权](../../crates/shared/src/managed.rs)

每个长任务写一份可测试的操作契约。至少回答谁拥有工作，何时能启动，输入如何固定，哪个 ID 用于跟踪，进度从哪来，什么表示成功，取消在何时生效，重复点击、刷新失败、离开再进入及退出应用如何处理。例如下载通过 `verifying` 后还须校验布局、核对二进制并发布安装；Homebrew 程序退出成功后，刷新版本列表可以单独失败。[静态包 Controller](../../src/core/Module/ModuleStaticItem.ts) · [包管理会话](../../src/components/VersionManager/brew/Controller.ts)

## 3. 实现 Rust provider

在 `crates/modules/<id>/` 实现 `SoftwareModule`，导出 manifest 及接收应用根的构造入口。按实际功能实现 `ServiceProvider`、`ConfigProvider`、`LogProvider`、`VersionProvider` 或偏好接口。可选能力保持缺省，调用层通过 capability 判断支持范围。[Nginx 实例](../../crates/modules/nginx/src/lib.rs) · [Nginx provider](../../crates/modules/nginx/src/module.rs)

| 业务 | 复用实现 | 模块提供 |
|---|---|---|
| 扫描与服务 | [版本探测和进程](../../crates/platform/src/process.rs)、[子进程状态](../../crates/core/src/service.rs) | 候选来源、版本解析、命令参数、启动检查、停止策略及隔离目录 |
| 配置与日志 | [公共文件操作](../../crates/core/src/files.rs) | 可访问的文档、日志名及路径归属。配置保存携带原 revision；增量读取传回 cursor。 |
| 下载与安装 | [下载与发布](../../crates/core/src/download/mod.rs)、[安全解包](../../crates/shared/src/archive.rs) | 允许的发布源、校验依据、签名、包布局、可执行文件判断与卸载规则 |
| 包管理与终端 | [Homebrew provider](../../crates/core/src/package_manager/homebrew.rs)、[通用 PTY](../../crates/terminal/src/lib.rs) | 允许的 formula 或受控命令、确认结果、会话所有者、退出后的刷新策略 |

Rust 能力返回具体类型和 `flyenv_shared::Result`。应用路由负责协议解码和 JSON 编码，原生扩展在宿主工作线程调用应用。保持公共 crate 的依赖指向契约与基础层。[应用路由](../../crates/application/src/routes.rs) · [NSH 适配层](../../ext/flyenv-native/src/lib.rs)

## 4. 组装 TSX 页面

在 `src/modules/<软件>/` 放置 Module、页面、API、领域状态和模块词典。API 经公共 bridge 请求后端，前端 provider 把状态和命令交给公共组件。把专属文案注册为模块命名空间；公共词典负责通用控件和回退。模块独有的表单或参数由页面组合进去。[Nginx 页面](../../src/modules/Nginx/Index.tsx) · [私有 API](../../src/modules/Nginx/Api.ts) · [Nginx 词典](../../src/modules/Nginx/lang.ts)

服务行通过安装项领域对象协调启停。配置编辑器的文档 controller 持有 revision、dirty 和外部变更冲突。终端恢复使用模块和任务对应的 key，输入及关闭使用宿主返回的 session id。模块的 initialize、dispose、stopForExit 以及 Rust 的 shutdown 负责收拢对应资源。[服务安装项](../../src/core/Module/ModuleInstalledItem.ts) · [文档状态](../../src/core/Module/DocumentController.ts) · [终端会话集合](../../src/components/Terminal/Sessions.ts)

## 5. 验证并注册

先测试 provider 的成功、失败和清理，再从 `AppContext::request` 检验真实协议。设置相同的临时根时，第二个实例应能检测已有所有权。使用两个独立模块或实例验证状态、文件、任务及 PTY key 的隔离。UI fixture 应挂载实际公共组件；进程测试另行检查真实 PID、响应和端口回收。[应用工作流测试](../../crates/application/tests/workflow.rs) · [公共组件测试](../../tests/architecture/BusinessProviders.test.tsx)

最终在 Rust 的 application composition 注册 manifest 和创建实例的闭包，在 TSX composition 注册定义。变更 workspace 成员、Cargo 依赖及 NSH runner 锁文件时使用实际构建验证。侧栏根据模块注册信息导航；仅作占位的条目保留其迁移状态。[Rust 注册](../../crates/application/src/composition.rs) · [TSX 注册](../../src/app/Composition.ts)

Redis 提供了第二种接入范例。它声明 service、config、logs、terminal，默认注册并按主版本管理数据。显式设置 `FLYENV_ARCH_REDIS=1` 时，同一模块使用旧验证实例。测试专用 AppKit 入口组合 Redis 与 Nginx 模块；验证脚本创建临时根，使用两个不同回环端口，并通过 RESP PING、CONFIG GET 和 Nginx HTTP 请求检查真实结果。已有 redis-server 和 nginx 时，可在 macOS 上运行 `python3 scripts/verify-redis.py --screenshots-dir "$(mktemp -d)"`。[Redis provider](../../crates/modules/redis/src/lib.rs) · [Redis 页面](../../src/modules/Redis/Module.tsx) · [AppKit harness](../../tests/architecture/redis/RedisHarness.tsx) · [实测范围](SECOND-MODULE-VALIDATION.md)

运行 `python3 scripts/check-architecture.py` 及其 `--self-test` 负例、`cargo test --workspace --locked`、`nsh check` 和受影响的桌面、真实服务及 ohmyrust 检查。记下平台与未验条件，连同操作契约、真实输出、失败处理和截图放入对应 Gate。完整命令见[开发手册](../DEVELOPMENT.md#按改动选择验证)。

## 验证新能力与协议

安装项发现、服务控制、可选配置检查独立声明。对模块独有的调用，在模块导出的 operations 表中注册严格反序列化的参数，由 ext 路由进入。跨桥变更要提供实际返回样本，模块的 contract.json 与 Wire.ts 同目录。运行 check-wire.py --self-test、check-architecture.py --runtime 和 --self-test。新增验证模块应在自己的 AppKit harness 启用。

## 接入版本查询

先记录原版该软件的安装来源、命令实际读取的文件、可接受的输出与排序。实现 InstallationProvider 并声明 installations 能力；普通工具也可以仅提供该能力。复用平台候选枚举与探测缓存，由模块指定二进制名、搜索名、解析规则版本和 validator。改动参数或解析语义时更换规则标识。软件特有的 SDKMAN/GVM 等来源由该模块补充。配置和日志字段沿用模块返回的安装行。

模块从组合根取得所属应用数据根的 VersionCache 和包管理器 DiscoveryEnvironment，通过 scan_in_batch 复用本次请求的 DirectoryBatch。包管理器命令由应用环境 owner 统一执行。新安装或卸载在文件发布或移除时推进 installation_revision；通过 ModuleClient 和 application.installed 读取共享列表。按需激活使用 load，缓存只读使用 cached，用户刷新及外部操作完成后使用 refresh。将查询的剩余预算传给候选枚举、获取许可和实际子命令。服务操作所需的二进制资格仍由模块独立核实。

按 [查询契约](a8/VERSION-DISCOVERY-CONTRACT.md) 用真实路由验证空表、失败、来源变化、迟到结果与独立进程重启。模块若有特殊 stdout/stderr 或结构化结果，要覆盖校验失败后再次探测。
