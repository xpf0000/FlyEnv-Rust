# R-Nacos 独立前审

**APPROVED**。审查人 `/root/rnacos_pre`。范围为 macOS 的 R-Nacos 普通服务、版本来源和关联消费者。原版 FlyEnv 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，独立核对时 FlyEnv-Rust 基线为 `15e1cc209aafd242467efb33078e20b410fedf00`。

先从原版源码、历史和断言独立提取 R1–R8，发送给主审，再与[主清单](../modules/rnacos.md)对照。主审采纳以下处置，包括控制台端口与两份配置文件冲突的处理、首份配置与恢复默认的模板差别，以及原版仅有的两个 macOS 版本来源。批准按此范围开始实现。真实服务、软件安装、界面和系统验证仍需独立后审。以下源码路径相对原版 `src/`，模板和脚本路径相对原版仓库根。

## 服务、文件与消费者

- **R1 · REUSE · 普通入口。** `render/components/Rnacos/{Module.ts,aside.vue,Index.vue}` 在服务治理以 asideIndex 4 注册 `rnacos`，标签 R-Nacos，路径 `/rnacos`，服务和托盘标志均开启。侧栏、启动组依赖 `render/core/ASide.ts` 的可见性、当前目标、忙态和交互意图。`89f834c4` 区分加载、忙、需选版本、需安装的开关提示。服务、版本管理、配置、日志四页按序显示。`render/core/Module.ts` 在模块会话内记忆页签，无当前版本时转版本管理。没有已装版本仍可进入配置。无单独的目录选择或账号管理面板。
- **R2 · REUSE · 安装发现和选择。** `fork/module/Version/index.ts` → `fork/module/Rnacos/index.ts` → `fork/util/Version.ts`。查找程序名 `rnacos`，匹配 Cellar 目录用 `r-nacos`。系统和自定义目录、which 结果、应用安装根及匹配的 Cellar 子树分别按原版深度扫描，检查目录本身、bin、sbin。按真实程序去重，同版不同路径分别保留。运行 `--version`，不区分大小写匹配 rnacos、空白、可选 v 和 2–5 段数字。保留数值降序、失败行诊断、共享目录批次和按文件身份复用成功探测。验证跨进程热缓存、换包失效、失败重试。当前路径与版本失效时回退首个有效项。服务表支持自定义目录、刷新、路径、备注、环境和别名。`ServiceManager/index.vue` 的版本文字只发事件，R-Nacos 未订阅。macOS 更多菜单的操作为 PATH 与别名，受管删除从 Static 进入。
- **R3 · REUSE / ADAPT · 配置。** `Rnacos/Config.vue`、`Conf/{index.vue,setup.ts}` 与 fork 的 `initConfig` 共用 `BaseDir/rnacos/rnacos.env`。打开配置时仅缺文件才初始化，保留已有内容。首次模板按当前语言给出带注释的实际 data 路径，恢复默认优先读取 `static/tmpl/rnacos.env` 或 `static/tmpl/rnacos.zh.env`，其中数据目录示例留空，读取失败有内嵌模板。`494c7bfa` 同步 fork 语言。只显示 INI 源码，底部定位、保存、默认、导入、另存和[配置文档](https://r-nacos.github.io/docs/env_config/)。核对 ⌘S、5 MiB 导入上限、另存 env、默认与导入只改草稿、外部修改冲突、跨页和应用重开。运行实例保存变更后原版延迟约 800 ms 重启，分别报告保存结果与重启失败，避免旧回调重启另一目标。
- **R4 · ADAPT · 启动和数据。** `fork/module/Rnacos/index.ts::_startServer` 建模块根，未直接调用 initConfig，实测须覆盖首次从服务页直接启动。原版逐行 trim，跳过空行及整行 # 注释，以首个等号分隔非空键和值，后出现的同名键覆盖前值，保留值中其余等号。运行程序时传 `-e <rnacos.env>` 并传入环境，强制 `RNACOS_DATA_DIR` 指向模块根的 data，各版本共用。需用实际发行程序验证文件和环境的优先级，禁止写入用户原有数据或在异常配置下误建新库。默认示例为 HTTP 8848、gRPC 9848、控制台 10848。原版 `fork/util/ServiceStart.ts` 使用程序父目录作为 cwd，等待 1500 ms 后登记 rnacos.pid，并由 Base 维护应用 PID。保留原生前台监管，用实际 PID、监听、服务请求和数据重开判定结果。分别覆盖端口冲突、候选失败、过期请求和跨版本数据兼容。`8a7d6544` 的启动日志对环境脱敏，错误仅附当前 stderr 增量。
- **R5 · ADAPT · 控制和回收。** `render/core/Module/{Module,ModuleInstalledItem}.ts` 的独占模块合并在途启动，切换先停旧目标，失败或意图过期不继续。普通页、具名启动、组控、托盘和关机应共享所有者和终态。原版 `fork/module/Base/index.ts` 读取应用、模块、版本 PID，另用 rnacos 名称找候选，仍核验本版本 bin 或路径及所属子树。macOS 发送 SIGINT，等待上限 10 秒。核实退出和端口释放后清对应记录，列表查询失败、身份不明、超时需保留仍存活的登记。原生沿用已有监管模式，保护同名无关进程。Base 的异步 Homebrew unlink 与强制 link 涉及系统链接，归公共授权操作，禁止隐式变更。
- **R6 · ADAPT · 控制台、日志和公共消费者。** `Rnacos/Index.vue` 仅在有行运行时显示绿色 20 px Web 图标，点击时重读端口，打开 `http://127.0.0.1:<port>/rnacos/`。历史 `b303f14f` 与 `shared/ServiceWebAddress.ts` 取 `rnacos.conf` 中首个匹配的 RNACOS_HTTP_CONSOLE_PORT，接受单引号、双引号和空白，整数范围 1–65535，缺失、不可读或非法回退 10848。配置编辑和启动实际走 `rnacos.env`，原版模块没有写入 .conf 的路径。保留历史解析和回退，遇两份文件不一致时优先核实运行实例的实际控制台监听，防止打开其他服务。验收 .env 单独存在、.conf 兼容、双文件冲突、端口变更、停止隐藏。`Rnacos/Logs.vue` 按当前完整版本去空格选择 `rnacos-<version>-start-out.log` 与 `rnacos-<version>-start-error.log`，默认 out，无当前版本时路径为空。定位、刷新、跟随、清空、轮转及离页释放须按实际文件核验。`c9264299` 的 getLogFiles 另枚举所有 rnacos-*.log，getConfigFiles 始终列出 R-Nacos Env。`main/core/{mcpToolMetadata,MCPTools}.ts` 注册生命周期、查询和安装，文件查询返回路径与存在标记。指定版本安装须重查清单、拒绝缺失目标，安装后刷新和通知前端。各消费入口单列验证。

## 版本来源

- **R7 · ADAPT · Static。** `render/components/VersionManager/{index.vue,setup.ts,static}` 首选 Static，之后沿用模块会话选择，官网打开 [R-Nacos Releases](https://github.com/r-nacos/r-nacos/releases)。Base 按代理设置向 `https://api.one-env.com/api/version/fetch` 发送 30 秒超时的 POST，app 为 r-nacos，os 为 mac，架构 arm 或 x86。按返回 URL 显示 R-Nacos-<版本>，缓存 `Cache/rnacos-<version>.tgz`，原版目标 `AppDir/rnacos/<version>/rnacos`。`render/util/Brew.ts` 仅缓存非空目录一小时，命中时重核归档、目标程序，避免把外部同版误标为已安装。空列表重入可重试。`fork/util/Zip.ts` 用 tar 解包 tgz，`416f6c7b` 的 macOS 安装后处理调用 binXattrFix，作用对象为本次安装的目标程序。仅接纳可信预编译归档，核验版本和程序，保护未知内容。核对复制 URL、进度、损坏缓存重试、跨页、取消、终态和刷新。两层删除对话框要求精确 Force Delete，停服前及移除前复核同一身份。保留数据、配置、归档、无关备注，移除提交后的清理告警和刷新失败独立处理。
- **R8 · ADAPT · Homebrew。** `Rnacos.brewinfo` 先检查 tap，原版缺少时自动执行 `brew tap r-nacos/r-nacos`。原生采用显式确认，取消或失败不误报，添加后重新查询。只调用单公式 `brew info r-nacos --json --formula`，取 full_name、versions.stable 和 installed 数组，原版单公式异常可回空。验证管理器缺失、查询失败、复制短命令、实际确认参数、Cellar 准入、PTY 的隐藏重入与取消、退出结果和失败刷新。升级清理归公共包管理操作。原版明确关闭 MacPorts，未开启 SDKMAN。第三方软件构建由集成管理器负责。

## 核对方法和未验项

在两个仓库核对 git 状态和提交，使用原版 `git log -- <path>`、`git log -S 'RNACOS_HTTP_CONSOLE_PORT' --all -- src scripts static`、`git show` 和 `git grep` 交叉追溯。读取当前 `scripts/service-start-diagnostics-test.ts` 的新旧错误隔离、退出码和实际 PID 断言，及 `scripts/version-delete-test.ts` 的确认、身份与跨页合并断言。

已删除的测试以 `885e2c2b` 前一提交 `043533fa` 为准。读取 `scripts/service-web-panel-test.ts`，其中 R-Nacos 只断言 .conf 文件名、读取键、解析函数和没有写死地址，未证明服务端监听匹配。另核对 `module-lifecycle-single-flight-test.ts` 的单次启动及终态释放、`bin-version-cache-test.ts` 的文件指纹、`version-manager-online-cache-test.ts` 和 `version-manager-static-installed-sync-test.ts` 的缓存命中重核与单行失败隔离。后两项对应公共能力和 `a9fe07d5`。本次为独立源码前审，未运行上述测试、下载、部署服务、执行管理器或改变系统环境。后审须补原版与原生同尺寸、语言、主题、数据和运行状态的截图，检查键鼠、焦点、剪贴板、长路径和终态反馈。
