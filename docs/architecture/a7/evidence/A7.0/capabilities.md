# A7.0 能力、模块协议与自动检查的迁移依据

调查基线为原版 master 的 c39c72df 和 Rust 的 6c971095。下文 src/render、src/fork、src/main、src/shared、src/helper-go、原版 scripts/test 路径相对于原版 checkout。新版路径相对于本仓库。判定截至改动前，仅最后一节列出的原版用例在这次调查中执行过。

## 一个安装版本可以关联哪些工作

- **标准守护进程。** Nginx/Redis 的 components/<模块>/Index.vue 都挂载 ServiceManager/index.vue 和 VersionManager/index.vue。前者在具体安装行调用 serviceDo('start'/'stop'/'restart', row)，后者展示来源。src/render/core/Module/Module.ts 的 fetchInstalled 发 app-fork:version/allInstalledVersions，按 typeFlag 接收结果，依据路径和版本重用安装行、恢复用户选中的版本。src/fork/module/Version/index.ts 按请求的 flag 调对应模块的 allInstalledVersions，聚合后给每条结果标记 typeFlag。某模块失败时原版记录错误、为该模块填空数组，其余仍返回。**ADAPT** 单个失败要让调用方区分探测失败和成功的空结果；保留其他模块已成功的结果。
- **语言运行时与用户项目。** Nodejs、GoLang、Rust、PHP 的 Module.ts 均为 language、isService=true、isTray=true。其 Index.vue 使用 ServiceManager/base.vue 展示安装项/环境操作，另有项目页。Node 使用自身 projects/index.vue，GoLang/Rust/PHP 组合 LanguageProjects/index.vue。LanguageProjects/ProjectItem.ts 以项目传给 language-project 通道，src/fork/module/LanguageProject/index.ts 的 startService 捕获本次 PID、启动身份，stopService 依据登记身份收回进程；StartupGroup/class/StartupGroup.ts 用模块和项目 ID 区分启动项。PHP 的 Php/index.ts 还独立提供 PHP-FPM startService。历史 96a8f0bf 涉及项目停止身份。**ADAPT** 将侧栏展示、运行时发现、项目级进程和标准服务视作不同维度，一种语言可同时具备多个维度。本轮不迁移语言启动器。
- **只有安装发现也成立。** MkCert/Module.ts 的 isService、isTray 都为 false；Version.allInstalledVersions 的 mkcert 分支调用 MkCertBase.allInstalledVersions，读取 setup.mkcert.dirs，按 Windows 的 mkcert.exe 或 Unix 的 mkcert 查候选，去重、经 TaskQueue 运行 --version，并保留每项探测结果。test/mkcert-batch.test.ts 还断言签发失败的站点保留旧证书密钥、只为成功站点启用 SSL。**REUSE** 版本发现独立于启停，批处理拥有自己的完成事实。验收 fixture 仅模拟版本发现，无需签发或 Helper。
- **没有通用安装列表的工具。** Git/Module.ts 为 isService=false，Git/setup.ts 通过 app-fork:git/checkInstalled 与 check 调用 Git/index.ts 的工具环境检查。checkCommand 按路径检查存在、捕获进程输出并提供逐项状态。Git.allInstalledVersions 明确返回空数组。Cron/Module.ts 同样为 isService=false，但 Cron/index.ts 直接管理作业数据，listRunRecords 与 listSystemTasks 是不同类型的读取。**ADAPT** 用独立非服务工具 fixture 验证小型只读接口，不要求它实现发现、启停或在线安装。
- **新版差距与验收。** module-api 的 ServiceProvider 必须同时实现 scan/status/control/check。application/routes.rs 的 scan/check 先取 service()；ModuleInstalledItem.ts 的 InstalledController 需要状态、控制和检查，ServiceAction 也强制包含 check。Redis 实际实现 check，不能据此要求所有服务都实现它。**ADAPT** 将安装发现、在线版本源、服务控制、可选校验分别声明；用同一入口验证扫描型模块能返回安装列表，调用未声明服务操作得到明确错误，工具页只有支持的操作，真实 Nginx 与 opt-in Redis 的已有操作保留。

## 模块专有操作与导航

- PHP/Extension/Loaded/setup.ts 的 fetchLoadedExtensions 请求携带选定安装项，BaseManager.ts 的 doRun 执行目标的 exec，Php/index.ts 读取该 PHP 运行时的扩展；Php.win 有单独实现。修复 84a1a1f5 将 Windows 扩展配置、安装、加载与刷新失败拆开。scripts/php-loaded-extensions-test.ts 断言带空格路径使用正确二进制、cwd 和独立 argv，格式错误拒绝、并发重进共享读取、参数快照不可变。MySQL 独有 _initPassword、startGroupServer、getDatabasesWithUsers 等方法，是另一类能力。**ADAPT** 模块自己实现类型化业务方法；**REDESIGN** 原版可按字符串 exec 的派发，新版只登记允许的模块/操作和参数解码器。专属路由前缀不能遮住原来标准操作；未知操作/模块/非法参数失败，同名操作在不同模块分别授权，走统一关闭准入。禁止将该入口作为外部插件入口。
- 原版 src/render/core/AppModules.ts 汇入各组件 Module.ts、按 asideIndex 排序；plugin sync 发现同 flag 已有内置模块时跳过并告警，清除失效路由/商店记录。ModuleVisibility.ts 的可见性检查与模块服务实现相互独立。同名 guard 的旧注销函数不会移除新的 guard。c3afd872 加入插件集成。新版 AppModules.ts 的 buildNavigation 在展开 feature 后重新赋 typeFlag/moduleType/label/icon/isService/platforms/asideIndex；因此修改已迁移定义无法可靠更新导航。**ADAPT** 实现模块自己提供完整导航、页面与能力，placeholder 继续提供未迁移模块；保持原顺序及平台筛选。注册重复与前后端能力不匹配应有明确错误，fixture 覆盖自定义 ID、独立图标/组、平台不可见、首选页与默认选择。

## 契约、门禁、CI 与未来插件

- src/helper-go/contract/helper-contract.json 与 scripts/helper-contract-check.ts 比较每个 Helper.send 的名称、可选尾参数/数量、可静态判断的字面量类型、TS 联合类型和 Go 各系统分派。335beab3 涉及契约变更；README 区分保留登记的 legacy-disabled 方法与平台实际权限。**ADAPT** 建立对双方生产入口的自动检查。当前 src/bridge/index.ts 仅 JSON.parse(result) as T，ModuleClient.watchTransfer 也断言类型，NSH 的字符串桥接声明无法验证其中的 JSON 内容。A7.6 应对服务、安装、下载、配置、日志、终端、manifest、错误和专属请求的序列化值做双边校验；用空值、未知 enum、缺字段、旧请求与不安全整数构造负例。当前 LogCursor.offset、Opened.id 是 u64，在 JS 的安全整数上限两侧都要给出接收/拒绝或无损传输证据。
- scripts/check-architecture.py 已用 Cargo 依赖边与导入路径检查公共代码，但模块专属行为的正则显式列出 nginx/redis。现有 self-test 涵盖改名依赖、循环、私有及 alias 导入。**ADAPT** 模块目录/注册清单驱动 ID，第三个任意 ID 也应触发相同违规；正例保留一般词典和明确限定的旧兼容路由，不用名称匹配代替编译、注册与 wire 测试。原版 scripts/renderer-operation-boundaries-test.ts 与各领域测试分别验证代码位置和用户操作。
- 原版 .github/workflows 下是 macOS/Linux/Windows 版本构建与标签发布。以 macos-version-build.yml 为例，push 限定 build/macos.build.yml 路径；release.yml 仅版本标签触发。**REDESIGN** 新版基线没有跟踪 .github/workflows，应新增只读、普通 push/PR 触发的工程验证，区分可移植锁文件/契约/架构/Rust 检查和有 GUI/工具/独立端口前提的本地实测。原版的打包触发条件不能充当新版 PR 验证；本地文件检查没有证明远端 workflow 已运行。
- src/shared/plugin/PluginManifest.ts 的 validatePluginManifest 检查版本及入口，PluginLoader.load 只读当前插件清单、核对 dedicated/runtime，按入口版本/mtime 缓存加载 promise，失败清缓存。PluginWorkerRegistry 负责同一 owner 并发打开、ready、截获代次、close/reopen/closeAll。9082a1d4 加固失败恢复。test/plugin-worker-lifecycle.test.ts 断言清理失败保留 lease、并发 UI/MCP 开启共享 owner、过期 capture 被拒、真实 child exit 前不能宣告完成、发往 owner 前重新核对授权。新版 AppModules.remove 仅调 dispose、移出数组并重选。**DEFERRED** 真正卸载必须先关闭准入、撤权并防止代次复用，对任务/文档/终端/服务逐项等到真实回收或保留失败及重试证据。本轮不安装 Helper、不引入动态加载，不把内置注册的信任级别扩展给插件。

## 本次实跑

在原版 checkout 使用其已安装的 node_modules/.bin/tsx 分别执行以下脚本，均退出 0。仅验证该 checkout 中测试覆盖的逻辑。

- scripts/language-project-ports-test.ts 验证端口边界、旧项目省略附加端口、表单往返与 PID 契约。
- scripts/php-loaded-extensions-test.ts 验证三套路径 fixture、JSON 解析、针对版本刷新、重进与失败重试。三平台路径 fixture 不代表三平台真实执行。
- scripts/helper-contract-check.ts 核对 39 项契约，输出 13 项当前无 TS 调用的方法警告；未连接特权服务。

原版签发、PluginWorkerRegistry 和发布 workflow 的断言来自源码阅读。本文件记录的新版验收项交各后续 Gate 运行。
