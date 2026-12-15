# RoadRunner 独立盲前审，macOS

基准 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，master 干净。Rust 59ed1ab8c0def4488ede8b3ba62bf19e29f12845 有进行中的改动。未读主清单或新版实现。范围为源码、历史 diff 和隔离探针，未启动 GUI、安装、运行服务或验收视觉。

## 原版入口和实际边界

- RR01 src/render/components/RoadRunner/Module.ts、aside.vue、Index.vue、src/render/core/Module.ts。language，roadrunner，RoadRunner，asideIndex 7，isTray/isService，注册图标 padding 4，侧栏实际 28×28 无 padding，受 showItem 控制。/roadrunner 高亮，开关阻止导航。soft-index-panel main-right-panel 下 mt-3 分段、main-block。按 RoadRunner + 本地化项目、服务、版本管理排列，首次项目，AppModuleTab 内存保持。src/render/style/index.scss:226,244,2642 右侧 8px 14px 0，14px，分段 gap 2 / padding 4 / 按钮 28px，主题变量。验收中英文深浅主题、主窗 800 起及典型宽度。对照实际 Vue 节点和事件顺序。
- RR02 服务页 ServiceManager/base.vue 配 fetch-data-when-create，版本目录、刷新、加载态、版本 140、路径含失败和打开目录、备注双击/图标编辑失焦或 Enter 提交 Esc 取消、环境 100、别名 120、操作 100。EXT/index.vue 在 macOS 只有加入 PATH、设置别名。没有单独全局服务启停列、配置或日志 tab。侧栏 LanguageProjects/ASide.vue 注册 AppServiceModule，按 isService 项目聚合，任一运行视为开，未初始化、无项目、忙禁用，加载/忙/添加提示。批量开对未运行项目按主端口去重，关只停运行项，等待汇总错误。托盘、启动组和 MCP 状态要按共享路径接入。
- RR03 VersionManager/index.vue 仅静态包，隐藏 Brew、Port、SDKMAN。GitHub roadrunner-server/roadrunner/releases 为外链。963af8ee 已将旧 GitHub API 换成 src/fork/module/Base/index.ts:715 POST https://api.one-env.com/api/version/fetch app=roadrunner os=mac arch=x86 或 arm，30s 和代理。src/fork/module/RoadRunner/index.ts 按 URL basename 缓存，AppDir/roadrunner/<version>/rr，RoadRunner-<version>，分别检测下载和安装，源失败原版返回 []。继承公共下载/解包，提升单子目录、0755、macOS xattr；保留新版安全安装和取消机制，不能自建第三方构建流程。
- RR04 Version/index.ts → RoadRunner.allInstalledVersions，versionLocalFetch(setup.roadrunner.dirs, 'rr', 'roadrunner')，去重、队列、排序。cwd 为 bin 父目录，先 --version 再 version，合并 stdout/stderr，大小写 rr 或 roadrunner + 可选 version/v 或首行裸 v?，2–4 段。失败禁用且记录错误，不缓存失败。b437993d 引入 withBinVersionCache，src/fork/util/BinVersionCache.ts 实路径、mtimeMs、size，非空版本才读写，替换后重探。不要弱化已有缓存。
- RR05 区分独立后端与项目。BaseManager、Base/index.ts rr 映射，src/main/core/mcpToolMetadata.ts 能力名单。RoadRunner.initConfig 按缺失分别建 BaseDir/roadrunner/index.html（RoadRunner is running）、.rr.yaml 和 .rr.yaml.default，均为 fileserver 模板 8080，不覆盖已有。_startServer 用该根目录、roadrunner.pid，rr serve -c <绝对配置> -w <根>，2000ms。c9264299 补 getConfigFiles 两项及按版本删除空格的 roadrunner-<version>-start-{out,error}.log，无版本无日志。此后端接口不能替代项目专属日志或额外扩 UI。

## 项目专属生命周期

- RR06 ProjectEdit.vue 600px host-edit-drawer，外点不关闭，关闭销毁，无默认头。nav 左关+新增/编辑，右保存忙禁用。滚动 main-wapper p-3，各 main p-5。依次备注可空、路径输入/目录含隐藏和创建、RoadRunner 系统或 version-bin、small 五预设 PHP Worker / Existing Config / Laravel Octane / Fileserver / Custom、条件 PHP 选择器（只 Worker 和 Octane，phpBin ?? path/bin/php）、TCP 端口、条件配置路径加号和隐藏文件选择（只 Worker Existing Fileserver）、启动命令 textarea、环境无/指定文本/文件、sudo。无额外端口编辑、脚本选择或 pid 输入。默认 Worker、3000、受管、系统版本、无环境、无 sudo。版本改变更新 binVersion/binPath，PHP 改变更新 roadRunnerPHPVersion 和命令。保存刷新生成值后检查非空路径/命令及正整数，错误随修改清除，写失败提示、保持编辑。提交固定 isService、command、runFile 空。保存五项 roadRunnerPreset/ConfigPath/ConfigManaged/PHPBin/PHPVersion。
- RR07 project.ts 及 ProjectEdit.vue。路径变更按 .rr.yaml、.rr.yml、rr.yaml、rr.yml、rr.json 顺序首个存在，新增切 Existing 非受管，编辑保留预设。挂载、换目录、选配置读首个符合 YAML 单行 address 的正端口，含引号和空白后注释，JSON 文件能发现但无 JSON 端口解析。主配置优先显式、configPath 名 RoadRunner、候选后缀、默认目录/.rr.yaml，Octane 和 Custom 无默认。按完整路径去重并前插，切换无需配置预设移除对应名称或当前路径。旧项目加载补空命令和配置，变更回存。infer 看显式、octane:start、rr serve、末尾 Worker，编辑默认 merge 会先填 Worker，须区分 helper 与实页。换路径异步读需防旧结果覆盖和误写旧目录。
- RR08 Worker/Existing/Fileserver 生成 rr serve -c <目录内相对或外部绝对配置> -w .，Octane 用选定 PHP 或 php artisan octane:start --server=roadrunner --host=127.0.0.1 --port=<port>，Custom 保留文本。shellQuote 转义双引号、反斜线、美元、反引号，YAML 单引号加倍。加号即写，保存也写。缺文件只生成 Worker/Fileserver，Existing 缺失跳过。Worker version "3"，server.command 为 PHP -d display_startup_errors=0 -d display_errors=stderr worker.php，relay pipes，http 127.0.0.1，pool 2/64。不生成 worker.php。Fileserver 同后端模板，root "."，etag、stream_request_body、bytes_range 开，weak/compress 关，cache_duration/max_age 10。已有文件即使非受管也替换首个 address 端口，保留旁文，只有受管 Worker 替换首条 command，内容相同不写。配置路径改变按预设更新受管。setDirEnv 对既有主配置再同步端口，不重写命令。

## 共享链路与风险

- RR09 LanguageProjects/index.vue、ports.ts、sort.vue、config.vue、ConfigViewer.vue、LogViewer.vue。标题、清除搜索按路径/备注/版本过滤、未激活已有三项时授权锁。路径/链接300/端口100/版本160/备注/服务110/操作110。主及附加端口仅有效数字 1–65535 去重，本地 HTTP 链接，坏存储告警。双击快编端口/版本/备注，外点校验，变更均重设目录环境，运行时版本或端口变更重启。打开目录、编辑、终端运行（运行或忙禁用）、.flyenv 编辑、复制目录、日志、配置非空可见、打开 Terminal/VSCode/PhpStorm/WebStorm/Sublime、排序、确认删除。配置/日志抽屉 75%，按路径切换，日志 BaseDir/module-customer/<id>-out.log 和 -error.log 加自定义，配置按扩展名加载。按 id 处理筛选后操作，防原版按索引或路径误选。
- RR10 LanguageProjects/Project.ts、setup.ts。flyenv-roadrunner-projects 共用载入 Promise，准备旧项目。新增须 setDirEnv 成功才前插。42dce943 顺序和分步耗时为数据目录就绪、同步 RR 配置端口、.flyenv 保留其他内容并按 #FlyEnv-ID-<id> 更新存在的根/bin/sbin PATH、保存 flyenv-projects-dirs、同步允许目录、初始化 Shell hook，后两步失败回滚新目录。删除需先停成功才移行和目录，保留用户文件。编辑原版回调停成功才合并、保存、重设、按原运行态重启，但抽屉在回调之前已写配置，快编也未等 setDirEnv 且 stop 失败仍 then start。建议遵守当前监管，先确认停止再依赖写入，失败不误报或重复启动，独立加号写入单列副作用。
- RR11 LanguageProjects/ProjectItem.ts、src/fork/module/LanguageProject/index.ts 和 util/MacTerminal.ts。跨页同一项目启停去重，反向请求等待终态，正 PID 才运行，停止按登记身份，失败保留 PID 和重试，MCP pending/revision。用户命令、cwd、binBin、环境文本/文件 export KEY= 或 KEY=，无 Swoole 专用 PHP 环境。96a8f0bf macOS sudo 交互转 Terminal，后台拒绝，启动前清旧 pidPath，未配置 PID 的终端打开不算受管成功。注意取消、进程退出、启动组和部分失败。

## 证据

- 在 ../FlyEnv 用 node ../FlyEnv-Rust/docs/v1/evidence/macos/original/roadrunner/original-assertions.cjs 通过。读取固定提交的 project.ts 和 ProjectEdit.vue 脚本，经 TypeScript 转译并模拟响应式、内存文件和回调，验证五预设、首项发现、非受管写端口、受管命令、引号、配置清理、JSON 边界。未模拟真实 DOM 和 watcher。
- node --experimental-strip-types scripts/language-project-ports-test.ts 通过（bae40f9f）。renderer-operation-boundaries-test.ts 直接 node 缺扩展名导入失败，按原版 node_modules/.bin/tsx scripts/renderer-operation-boundaries-test.ts 通过 430–456 的项目断言，813 行 plugins/ntp-server/render/aside.vue 的 el-switch 断言失败，整套不计通过。
- 885e2c2b 删除前最后版本 043533fa 的 scripts/bin-version-cache-test.ts:382、site-data-directory-test.ts:39、macos-custom-terminal-test.ts:159 等断言读过，未整套运行。核对 withBinVersionCache、就绪先于端口写、终端 cwd/引号/临时文件回收。未改原仓库或 Rust 代码，没有重跑 Nginx/Redis。
# RoadRunner macOS 前审交叉复核

基于 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，先独立提交 roadrunner-pre.md 与原版可执行探针，再读 roadrunner-main.md。以下处置补充主清单，覆盖关键差异后可进入实现，未对新版结果作结论。

1. RR1 对应 RR01/02/09。Vue 服务页只给自定义目录、刷新、版本/路径/备注/环境/别名/操作，macOS EXT 仅 PATH 和别名。项目组开关和项目行启停分别保留。Aside/Index.vue:559,615,789,807 由 AppServiceModule 合成托盘并通过 switchChange 回到 LanguageProjects/ASide.vue。StartupGroup/class/StartupGroupRuntime.ts:125,154 排除 language 的 service-version 候选，按 module、projectId、projectPath、主端口收集 isService 项目。
2. RR2 对应 RR04，补 b437993d 引入的版本缓存断言，保留现有成功缓存和失败重探。RR3 对应 RR03，区分 GitHub releases 外链及 963af8ee 改用的 one-env 目录。原版静态包直接解包，digest、收据、暂存为新版增强，缺 digest 情况要记录真实可用性。无 Brew/Port/SDKMAN 入口，无第三方软件自建。
3. RR4 对应 RR06/07/08/09。保留 600px 专属抽屉节点顺序，显隐、切换、手填命令只在 Custom 保留、PHP 独立路径、选择隐藏文件、加号立即写配置、保存忙和失败态。主配置按显式路径、名称、后缀、默认值依序恢复。JSON 候选只发现，不扩写解析器。原版 helper 的旧数据推断和抽屉 merge 默认 Worker 有差异，建议按显式预设优先再用命令推断，标记适配。预设模板、路径引号及首项修改由 roadrunner-pre.cjs 实测。
4. RR5 对应 RR07/08/10/11。纠正“原版启动前 setDirEnv 再同步端口”。LanguageProjects/Project.ts:207,287 和 index.vue:607 的调用仅发生在编辑、新增和快编，并非每次 start。独立点击启动时不应无条件改写外部配置。专属抽屉加号和保存调用 createConfigFile，已有文件即使非受管也会替换首条匹配 address，受管 Worker 才替换 command。setDirEnv 数据目录就绪后还会对存在的主配置同步端口，再处理 .flyenv、目录和 shell。编辑和快编应防止停失败仍启动、未确认停先写旧项目、迟到配置读取覆盖、写失败误报，保留已完成的显式加号写入。原版缺少的安全保证沿现有监管和授权适配。共享列表、日志和 .flyenv、删除和终端失败边界见 RR09–11。
5. RR6 对应 RR05/11。已追证 src/main/core/mcpToolMetadata.ts:30,79,141 将 roadrunner 同列 lifecycle、queryable、installable，MCPServer.ts:368 → MCPTools.ts:532,588 调用选定版本 fork.startService，注册服务身份。MCPTools.ts:730 起经 listLogFiles、listConfigFiles 返回路径及存在状态，listOnlineVersions 也调 fork。这是可达独立 8080 服务能力，应保留后端及共享 MCP 接入，不向项目页新增 tab 或启动组版本候选。c9264299 补的版本启动日志与项目 id 日志各自独立。主清单中 .default 指 .rr.yaml.default。
6. 885e2c2b 删除前 043533fa 的 bin-version-cache-test.ts、site-data-directory-test.ts、macos-custom-terminal-test.ts 断言和 42dce943、96a8f0bf、bae40f9f 补入回归。已有 renderer-operation-boundaries-test.ts:448 覆盖步骤名称，不代表每次启动必写。NTP 插件处原版套件失败独立登记。只按变更影响复测关联契约与真实 RoadRunner 行为。

以上为前审认定，UI 视觉、真实包、启停换端口、重启恢复、失败传播、MCP 及共享集成尚待实现和后审分别核实。

独立审查人 roadrunner_pre。主线接受 RR1 至 RR6 的补充、限制与端口同步更正。
