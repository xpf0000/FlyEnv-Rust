# IN_PROGRESS

2026-12-31 [原版 Consul、R-Nacos 与共享编辑器](evidence/macos/service-governance/existing.md)复验用户报告的启动、配置和日志问题。macOS arm64 从正式窗口首次接续和重开均能读回同一业务值。已单独取得本机 Consul 目录权限与一次性离线恢复授权，保留旧元数据备份，产品继续拒绝过期节点。五项共 27 对配置和日志缩略图同宽，配置不可用和恢复保持底栏位置。[Linux arm64](evidence/linux/service-governance-existing.md)离线实跑五轮，含 R-Nacos 0.7.10 的健康路由和切换。Windows 仅交叉检查，仍需在真实 Windows 桌面用隔离原库复验锁、启动、切换与停止。私有 R-Nacos 业务请求曾一次 404，全套复跑和定向三次均通过，复现入口见上述记录。

本轮最后在本机预览核对 Consul 和 R-Nacos 正常运行，两个控制台均为 HTTP 200。1200×800 的 etcd、R-Nacos、Consul 配置与日志实测均为 x=1084、宽 85、底栏 y=729。[五个治理模块后审](reviews/governance-existing-post.md)及[共享入口后审](reviews/governance-shared-editor-post.md)均已完成。五个治理目标和另 20 个共享目标逐个通过 57 项自检。全仓检查仍首先停在 Apache 旧后审，按相同逻辑逐项比对 410 个行为，原有 130 条未通过记录无新增或丢失。后续需按所属模块补验旧后审及 PostgreSQL 声明。

2026-12-31 [服务治理旧数据回归](evidence/macos/service-governance/legacy.md)补验两个用户报错。macOS arm64 已用旧版默认布局的 etcd 3.7.1、3.6.14 原址重开并读回原键，首次归属不明、锁定、截断、换包或换库均拒绝。Temporal 1.31.2 复用了同根的 UI 2.52.1，断网重复打开未请求 GitHub。缺包失败文案及红态与固定原版中英文相符。旧 UI 在 Chrome 159 有上游白屏问题，按用户选择保留 2.52.1 并使用 Safari。[Linux arm64 离线来宾](evidence/linux/service-governance-legacy.md)也已验证两版旧库、WAL 占用、清日志重开和本地 UI 2.52.1 的工作流接口。Windows x64 本轮仅交叉编译，下一次在独立原版运行根按[开发手册](../DEVELOPMENT.md#验证服务治理)重放启停、回执、占用及面板场景。

2026-12-31 [服务治理](evidence/macos/service-governance/README.md)覆盖 Consul、etcd、R-Nacos、Temporal 与 Temporal CLI。五项各从正式入口核对，共 36 项双向行为、174 个场景、25 项可测效果和 46 个公共探针。macOS arm64 核对 135 对原版和新版整窗、真实客户端数据重开、安装失败重试、启动组、托盘动作和 MCP 调度。保留已监管服务的显隐规则、进程和数据归属检查、受限监听与公共网页按钮尺寸。逐项差异见[独立前审](reviews/governance-pre.md)和[模块对照](../FEATURE-MAPPING.md#服务治理)。

五项目标的 `--target --self-test` 均通过，每次含 57 项回归。[共享后审](reviews/governance-shared-post.md)所列 21 个已有目标也逐一通过。共用验收文档的 TM4 仍由 Temporal CLI 独立举证，见[归属复核](reviews/governance-binding-post.md)。默认全库检查仍在 Apache 的旧签章处失败。按同一验证器对比起点的 374 项和当前 410 项，失败的 130 个 ID 和原因类别相同，其中 129 项为签章问题，1 项为沿用既有消费者的依据不成立。新增 36 项均通过。复验时先运行 `python3 -B scripts/check-migration.py`，历史审批由各原工作包结合实测逐项补审。

macOS 通过模块及共享库常规 Rust 测试、定向 Clippy、改动文件 rustfmt、架构运行时和反例、104 项 DTO 与枚举和 682 个模块方法的协议检查。NSH 构建、类型检查、注册表、Gate0、编辑器命令和外观测试通过。全库 `cargo fmt --all --check` 仍有插件清单、Caddy 测试、AI CLI 和 PHP 四处既有差异。全量 Clippy 仍报 llama-cpp 和工具模块等旧问题。ohmyrust 扫描从 1186 个文件增至 1197 个，358 项发现中含 87 个错误，按文件、规则、级别和消息比对无增减。

另跑历史私有目录的四个 macOS 窗口脚本。Consul 2.1.1 和 etcd 3.6.14、3.7.1 的 KV 重开、运行时替换程序及原进程回收通过。两模块 `static_packages` 的四项真实归档用例也通过。R-Nacos 0.8.6 读回原数据，安装及删除 0.8.9 后保留缓存和配置。Temporal Server 1.32.3 与 CLI 1.10.4 从英文窗口切换到中文窗口重开，工作流首条事件均保持，运行中逐个卸载后验证三份数据库。此轮直接检查 CLI 的本机 Web API，没有打开系统浏览器。

[Linux arm64](evidence/linux/service-governance.md) 已在离线 Debian 来宾跑 GTK 中英文窗口及安装、启停、卸载。下一步在[真实 Windows 桌面](evidence/windows/service-governance.md)以隔离 HOME 复跑五个官方包、进程和 ACL 场景。当前 Windows 只有 x86_64 GNU 交叉编译、真实归档和模拟条件验证。Intel Mac、Linux x86_64、Wayland、签名发行包和对系统包管理器的真实写入也未验。复现命令和测试边界见[开发手册](../DEVELOPMENT.md#验证服务治理)。

2026-12-31 [Linux arm64 搜索归档与桥接](evidence/linux/search-archive.md)已通过工作区全目标交叉检查及隔离来宾 101 项测试。三个已注册的搜索模块可用 `cargo test --locked -p flyenv-application --test wire -- search::registered_search_routes --exact` 单独复验。Linux 完整桥接仍停在站点样本的 `hosts.ext.siteQr`。未验 Linux 桌面和真实 JVM。

2026-12-31 [macOS arm64 本地归档](evidence/macos/search-preview.md#本地归档)两轮冷启动核对六个内置安装。复验用 `python3 -B tests/ui/verify-existing-search.py --app "$APP"`。五个模块的导航和选中项由开发宿主验证。锁屏时未完成归档窗口交互，Developer ID 公证、Intel 和其他平台仍待验证。

2026-12-31 [搜索引擎和公共组件复核](evidence/macos/search-preview.md)已通过 5 个搜索目标和 16 个关联语言目标的单目标验收。全库仍有起点相同的 130 条失败。桌面首次读取[等待系统授权](evidence/macos/plugin-desktop-late.md)时，市场查找仍按原期限结束，迟到的有效结果只供当前桌面注册。复验用 `node --experimental-transform-types tests/ui/verify-plugin-market-controller.mjs`。

2026-12-31 [文件工具栏和服务面板](evidence/macos/file-tools-and-panels.md)在 macOS arm64 核对 34 处配置入口和 36 处日志入口。四个内置搜索引擎的 24 组窗口和 20 个目标的 180 个公共用例通过。参照[启动复测](evidence/macos/search-startup.md)用隔离实例重放 Typesense 两版已有文档、OpenSearch 3.9.0 的带空格路径与失败提示。用户原索引仅做只读检查。Homebrew node@22 的动态库缺失仍在，面板联调用已有 fnm Node 22。其他平台和无法确认最后写入版本的索引未验收。

2026-12-31 [旧版插件和搜索安装原地接续](evidence/macos/plugin-desktop.md)已在 macOS arm64 开发宿主验证。原版 c39c72df，Rust 起点 5ec12a2d。正式入口直接识别五个搜索模块七个版本，旧版退出后读取浏览器偏好。复验用 `python3 -B tests/ui/verify-existing-search.py`。签名发行包、Intel、Windows、Linux、自选根的系统保护身份与 v1 记录仍待验。此项只确认安装发现与打开，不代表引擎启动成功。

2026-12-30 [搜索引擎分类](evidence/macos/search-engines/README.md)按原版 c39c72df 核对四个内置模块和启用的 OpenSearch 插件。macOS arm64 的服务、版本源、配置、日志、托盘和启动组可从正式窗口复验。原版三种宽度下的内置模块共 102 帧，其中 90 帧用于布局核对，另有菜单和错误行 12 帧，OpenSearch 四组窗口另列。Elasticsearch 关闭 JVM 的实测时间可超过 30 秒，保留 60 秒等待。失效程序路径可保留在启动组，避免停错有效服务。界面保留 NSH 原生外框、文件选择器及编辑器，数据和进程保护差异逐项记录在各模块 parity.md。五个目标的双向记录和独立后审已更新。

五个搜索目标的 `--target <库存 ID> --self-test` 分别通过 56 项自检。受公共控件和服务逻辑影响的 16 个语言目标复核后也通过逐目标检查。全库 `python3 -B scripts/check-migration.py` 仍先在 Apache 的 `apache.foreground-service` 停下。逐条对照任务起点和本轮结果，后审已失效的 130 个行为 ID 集合相同。`cargo test --workspace --locked --offline --no-run` 编译通过 223 个测试目标。实际运行范围见[代码检查](evidence/macos/search-engines/README.md#代码检查)。`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` 在 `crates/modules/tools/src/json_converter.rs` 停下，四处报错均在起点单独复现。用 `cargo clippy --all-targets --workspace --locked --offline --no-deps --keep-going --message-format=json` 检查所有目标，告警主位置均在本轮未改动的文件中。

下一步在 Intel Mac 上使用 x86_64 官方包复验。Windows、Linux、外部集群和系统包管理器实际写入未执行。准备隔离数据目录后，按[复现步骤](evidence/macos/search-engines/README.md)运行五个目标的窗口脚本和对应的 `python3 -B scripts/check-migration.py --target <库存 ID> --self-test`。跨版本共用真实用户索引的破坏性操作不在本次验证中。

2026-12-30 [旧版目录和首次启动](modules/desktop-storage.md) 已接入正式 AppContext。以 c39c72df 的窗口、路径、配置、Storage.ts 和各业务调用点为准。保留旧用户目录、安装和 server，首次启动按来源和业务键转换 file: 窗口的 IndexedDB 和 localStorage。原版占用时保留未完成项，关闭旧版后下次启动重试。未实现消费端的值仅作私有保留，原生目录确认和执行授权继续生效。[macOS 测试](evidence/macos/desktop-storage/checks.md)使用合成 Electron 数据，已验证原库不变、重启不覆盖、分项失败和旧站点。复测先运行 `python3 -B tests/parity/desktop-storage/run.py` 和 `python3 -B tests/ui/verify-runtime-appdir.py --desktop-storage`。[Windows x64](evidence/windows/desktop-storage/checks.md) 和 [Linux arm64](evidence/linux/desktop-storage/checks.md) 仅交叉编译通过，仍待实机升级、权限、锁和便携目录测试。本机临时签名的 macOS arm64 包解压后在三套临时 HOME 共启动九次，覆盖两个库分开解锁和用户后续编辑。未做公证，未在用户真实数据库上做替换安装。

[语言运行时补查](evidence/macos/language-runtime/app-dir/checks.md) 覆盖原安装目录的多版本、Node 真实失败提示和用户级 .npmrc，排除 PHP 与 PHP-FPM。旧版 Homebrew node@22 缺失 libsimdjson.34.dylib 的本机安装保持不变。本次对照后的 16 个语言目标分别通过 `python3 -B scripts/check-migration.py --target module.<名称> --self-test`。全库验收在这次修改前已因 Apache 的独立后审记录过期失败，未据此关闭全库 V1。[应用回归和静态检查](evidence/macos/desktop-storage/checks.md#应用层回归)列出四个可在起点复现的包管理测试失败、全库格式与 Clippy 的存量问题，以及 OpenSearch 缓存新增的一个布尔参数告警。复测可先运行其中四个应用层测试目标，核对模拟包管理操作的实际派发时机。

2026-12-29 [语言和运行时](modules/language-runtime.md)按固定原版 c39c72df 对齐。除 PHP 和 PHP-FPM 外，16 个库存目标已在 macOS arm64 分别通过 `check-migration.py --target module.<名称> --self-test`，Maven 在 Java 下验收。199 条行为、555 个检查和 148 份公共探针结果见[逐目标索引](evidence/macos/language-runtime/README.md)。实测覆盖 48 个主窗口组合、15 组项目配置与日志、17 个已装入口两次启动的备注与命令解析。另核对实际发行、官方管理器、临时包管理器和回环服务。原版冲突、获准差异和隔离数据范围见[复现步骤](evidence/macos/language-runtime/measurements.md)。

本轮不扩大到 Windows、Linux、真实 Android 设备或日用系统包写入。下次在临时数据根按 [运行步骤](evidence/macos/language-runtime/measurements.md)重放目标，特别是上游发行变化后的安装、取消、重开和删除。全库迁移检查仍停在起点即存在的 `module.apache/apache.foreground-service` 后审过期。ohmyrust audit 的文件与规则计数无新增，扩大到 application 全部测试的 Clippy 另有两处起点告警。该组的复核结果只适用于上述目标，未关闭全库 V1。

2026-12-29 [设置 → 通用](modules/settings-base.md) 已接入正式窗口。对照 c39c72df 和 Rust a8715b64 加既有工作区。macOS 46 组中英文深浅色窗口对照、语言别名、Finder 打开语言目录和私有 Redis 组启停验证通过，见[证据及命令](evidence/macos/settings-base.md)。[本地 ad hoc 包](evidence/macos/settings-base/packaged.md)实测常规启动、隐藏、两种托盘恢复、菜单 15 项边界、退出取消与 7 种回环更新情形。开发宿主同进程切换样式和语言通过，另测面板失焦关闭。现代托盘次键和双击仍有平台差异。未配置原生发布源，未打开发行链接。[Windows](evidence/windows/settings-base.md) 与 [Linux](evidence/linux/settings-base.md) 的平台控件夹具及 Windows x64、Linux arm64 两个 Rust 库交叉检查通过。两端真实桌面、登录项、镜像提权安装、发行包前台交互及完整 AI 任务未签结。通用页已去掉额外的导入按钮，版本导入只保留实现与隔离用例。下次先按证据页运行 `verify-settings-base.py` 与 `verify-general-layout.py`，在受控机器补齐系统操作，再运行 `python3 -B scripts/check-migration.py --target settings.base --self-test`。目前单目标缺少最终验收文件，全局检查在起点与本次工作区均因 Apache 的后审记录过期失败。

2026-12-29 [站点启动、系统 Hosts 与 FlyEnv DNS](modules/hosts-startup-editor-dns.md) 本轮在 macOS 15.0.1 arm64 验证。有效站点启动会尝试同步，确定 Helper 不可用时进入安装确认。取消、手工读写边界、刷新图标、安装状态和访达选中文件见[实窗与受控验证](evidence/macos/hosts-startup-editor-dns/README.md)。再次复核先在帮助程序不可用的隔离环境运行 `python3 -B tests/ui/verify-site-startup-helper.py --screenshots-dir "$D/window" --finder`。测试前提见[开发手册](../DEVELOPMENT.md#站点与常驻-helper)。真实安装后的同根补写、不同根拒绝及系统清理须在已授权的可恢复环境复核。Windows 和 Linux 本次未做真机验收。

[启动后审](reviews/hosts-startup-helper-post.md)及[抽屉后审](reviews/hosts-editor-dns-post.md)已签收，本轮三项单独通过 `migration_parity.verify`。重新运行 ConfigActionsReview、ConfigScrollbar 和 LogReader 已通过并更新[探针回执](evidence/macos/module.hosts-probes.json)。`python3 scripts/check-migration.py --target module.hosts --self-test` 仍在旧的 hosts.apache-sites 停止。按本轮前的文件快照对照 130 个文件，站点既有十项签收摘要当时已与工作区不符。全局检查仍在 module.apache 的 apache.foreground-service 停止。下次完整验收应先按各自前审独立复核历史变更和测试，保留本次单项结论的范围。全库 Clippy 和 ohmyrust 的既有问题见上方实测记录。

2026-12-28 发布验证沿用 0.1.0 和原团队 Developer ID。新包单独存放在本地 dist，名称带 Hosts-DNS-Compact-Notarized。应用附票后 47,755,032 字节，较上一份缩减 55.71%。两种归档的内容和执行权限一致，均已检查签名、公证、Gatekeeper、首窗、启动确认和插件进程。使用 `sh scripts/package-macos-compact.sh` 可构建精简的本地包，正式签名、公证与分发仍分别办理。

2026-12-28 [帮助程序工作包](modules/helper.md) 进行中。原版 c39c72df，新版起点 a8715b64 加当时工作区。已跑 [macOS 实窗和平台夹具](evidence/macos/helper.md) 及 [ARM64 Linux 隔离系统](evidence/linux/helper.md)。[Windows](evidence/windows/helper.md) 已交叉检查，系统身份、UAC、计划任务、权限、实际注册表及桌面包仍待隔离真机。macOS 未替换日用系统里的 Helper。下次先在独立数据目录运行 `python3 -B tests/ui/verify-helper.py --screenshots-dir "$D/helper"`，按各平台清单复测。[三端复核表](evidence/helper-checks.md)列出 13 个 Linux 桌面场景、101 张实窗图、独立后审及未通过的检查。三个库存目标仍缺正式验收，保留 IN_PROGRESS。全量迁移检查另被既有 Apache 记录阻断。

本轮同时核对端口、启动组、登录项、Windows 系统环境与版本命令、项目 Shell、站点和 Tomcat 证书、PHP 配置与日志。按 [六项行为记录](modules/helper.md#所有者与终态) 查原版来源、实现和平台验证。Windows 授权与文件 API 的模拟结果只覆盖分支和传输。Linux 隔离验证分别重建系统信任，覆盖保存、连带补签和启动修复的真实 Tomcat HTTPS。macOS 已实测双安装、手工证书和重启归属。Windows 已注册已装 Tomcat，下一步按[跨账号和文件轮换](evidence/windows/helper.md#已装-tomcat-和文件恢复)复查。正式应用未覆盖的入口及保护差异见[工作包末尾](modules/helper.md#平台差异与复测入口)。全库旧签收摘要与当前工作区不一致，仍需按各自范围复核。

2026-12-26 [Homebrew 来源冲突图标](modules/php-package-catalog.md#2026-12-26-homebrew-来源冲突图标) macOS arm64 浅色实窗通过，深色可用 verify-php-versions.py --brew-repair-fixture --theme dark --screenshots-dir /tmp/brew-warn-dark 复测。check-migration 仍报 ConfigActionsReview。

2026-12-26 [Homebrew 全部扩展使用绝对路径](modules/php-extension.md#2026-12-26-homebrew-全部扩展使用绝对路径) 已在 macOS arm64 验证普通扩展加载和 Xdebug 配置往返。真实 Xdebug 待在相应 PHP 版本启用后查看已加载列表。check-migration 仍报 ConfigActionsReview。

2026-12-26 [PHP 8.6 Redis](modules/php-extension.md#2026-12-26-homebrew-php-86-redis-加载路径) 和 [Homebrew 目录提示](modules/php-package-catalog.md#2026-12-26-homebrew-目录格式提示) 已在 macOS arm64 复测。自定义前缀待复测开关后搜索 redis。check-migration 仍报 ConfigActionsReview。

2026-12-26 [PHP 扩展分列与 Redis](modules/php-extension.md#2026-12-26-安装与启用分列及-redis-依赖) macOS arm64 Homebrew PHP 8.7 实窗通过。其他系列待按启用、搜索 redis、停用复测。check-migration 仍报 ConfigActionsReview。

2026-12-26 [共享包终端结果展示](modules/homebrew-upgrade.md#bu7-共享包终端结果展示)已在 macOS arm64 实窗复测。复测用 `python3 -B tests/ui/verify-php-versions.py --package-state-fixture --screenshots-dir "$OUT"`。Windows 和 Linux 未验。

2026-12-26 [PHP 开发版扫描](modules/php-fpm.md#homebrew-php-开发版扫描)在 macOS arm64 的 php.scan 回归通过。复测用 `cargo test --locked -p flyenv-application --test php_fpm scan_extracts_numeric`。Windows 和 Linux 未验。

2026-12-26 [MacPorts 交互终端](modules/php-package-catalog.md#phb6-系统-macports-密码提示和退出)已在 macOS arm64 验证真实 sudo 提示、取消重试和退出。复测用 `cargo test --locked -p flyenv-core --lib port_password_prompt -- --ignored`。未执行提权安装，Windows 和 Linux 不适用此 macOS 分支。

2026-12-25 [刷新图标](evidence/macos/php-versions.md#刷新图标)已在 macOS arm64 验证浅色、深色、手动刷新和切换来源。Windows、Linux 和系统减少动态效果设置待验。复测用 `python3 -B tests/ui/verify-php-versions.py --brew-repair-fixture --screenshots-dir "$OUT"`。全局迁移检查仍提示其他目标的 ConfigActionsReview 回执过期，PHP 目标另需复核 php.fpm-owner 的历史后审签章。

2026-12-24 [旧版静态安装](evidence/macos/module.nginx/original-installations.md)沿用 FlyEnv 标准路径和卸载入口，无需补写新版收据。

2026-12-23 macOS arm64 [全局 Toast 图标居中](evidence/macos/module.nginx/toast-icons.md)已验证单行、多行和任务消息。

2026-12-23 macOS arm64 [Nginx 配置工具栏](evidence/macos/module.nginx/config-toolbar.md)已移除右侧三个按钮，保留快捷搜索。

2026-12-23 macOS arm64 已验。[保存与全局 Toast](evidence/macos/module.nginx/global-toast.md)统一主窗与抽屉提示。Windows、Linux 未验。

2026-12-23 macOS arm64 已验。[MacPorts 版本页](evidence/macos/module.nginx/port-notice.md)隐藏索引超过两周的提醒，保留其他诊断。

2026-12-23 [Nginx Homebrew 版本页](evidence/macos/module.nginx/brew-footer.md)移除旧常驻底栏。macOS arm64 目录行和安装引导已验，其他平台未验。

2026-12-23 [Nginx 公共顶部提示动画](evidence/macos/module.nginx/toast-motion.md)已在 macOS arm64 调试窗口验证。可用 `python3 -B tests/ui/verify-nginx-log-errors.py --motion` 复测四次进出过渡。减少动态效果分支未切换系统设置实测，Windows 和 Linux 未测。

2026-12-23 [双向迁移门禁](reviews/bidirectional-gate.md)已完成，40 项自测通过，历史目标等级和业务迁移检查点不变。

2026-12-19 按用户要求暂停持续 Goal，并保存当前工具箱检查点。下一会话从 [交接文档](GOAL-HANDOFF.md) 复接。当前源码尚未生成发行候选包。

本次 V1 只实现并验收 macOS，以固定原版在 macOS 的实际行为为准。第三方系统软件构建由原版已集成的包管理器处理。Windows 和 Linux 的既有证据保留为历史记录。[任务边界](GOAL.md)

固定原版 c39c72d，开发起点 A8.6。注册清单核对 174 个入口（含 71 个内置模块、38 个工具和 14 条插件目录记录）。其中 71 个内置模块已有普通入口及部分 macOS 实测，完整行为和平台状态按迁移清单逐项追踪。W1 的 Static 固定列及 Service 横滚已在合法 800／960 点、英中与同态原版实测。共享 Configuration 的缩略图和源码视口保留已在正常 Nginx AppKit 复验。其余公共界面与系统交互按清单推进。已实跑 macOS arm64 打包预检，V1 候选尚待全范围验收。Release 硬条件见 RELEASE-CHECKLIST.md。

| 可恢复的工作 | 真实结果与待办 |
| --- | --- |
| [Nginx](modules/module.nginx.md) | COMPLETE — macOS V1 arm64，37/37 项、74 条双向断言通过，[34 项场景](acceptance/module.nginx.json) · [验收记录](evidence/macos/module.nginx/final.md) · [全局数据目录与双日志](evidence/macos/module.nginx/alignment.md)。 |
| [MongoDB](modules/mongodb.md) | COMPLETE — MongoDB macOS V1，arm64 5/5 行为、20/20 断言，[验收报告](evidence/macos/mongodb-goal/README.md)。 |
| 文件信息 | [tool.FileInfo](modules/file-info.md) macOS arm64 COMPLETE，5 项 VERIFIED，17/17 断言通过。 |
| SSL证书工具 | [tool.SSLMake](modules/sslmake.md) macOS arm64 COMPLETE，5 项 VERIFIED，15/15 断言通过。 |
| 正则测试 | [tool.regex-tester](modules/regex-tester.md) macOS arm64 COMPLETE，3 项 VERIFIED，11/11 断言通过。 |
| 环境变量 | [tool.SystemEnv](modules/system-env.md) macOS arm64 COMPLETE，6 项 VERIFIED，16/16 通过。 |
| JWT 编码/解码 | [tool.jwt-encoder-decoder](modules/jwt-encoder-decoder.md) macOS arm64 VERIFIED，3 项行为、13 条断言通过。 |
| RSA密钥对生成器 | [tool.rsa-key-generator](modules/rsa-key-generator.md) macOS arm64 VERIFIED，6 项行为、17 条断言通过。 |
| Base64 文件转换器 | [tool.base64-file-converter](modules/tools-base64-file-converter.md) macOS arm64 VERIFIED，6 项行为、18 条断言通过。 |
| Keycode信息 | [tool.keycode-info](modules/tools-keycode-info.md) macOS arm64 VERIFIED，1 项行为、11 条断言通过。 |
| WiFi二维码生成 | [tool.wifi-qr-code-generator](modules/tools-wifi-qr.md) macOS arm64 VERIFIED，4 项行为、14 条断言通过。 |
| 二维码生成 | [tool.qr-code-generator](modules/tools-qr.md) macOS arm64 VERIFIED，4 项行为、16 条断言通过。 |
| 屏幕截图 | [tool.Capturer](modules/tools-capturer.md) macOS arm64 VERIFIED，7 项行为、24 项断言通过。 |
| 旧版应用偏好 | [LPREF01–03](modules/legacy-data.md) 现保留首次引导入口。此前首次引导及设置页经系统选择器通过预览、取消、导入和重开。两个窗口、权限拒写、目录同步 EIO、恢复及 DNS 提交前读取已复测。签名包与其他旧数据所有者继续验收。 [证据](evidence/macos/legacy-preferences/README.md) · [后审](reviews/legacy-application-preferences-post.md) |
| 旧版软件版本偏好 | [LVER01–03](migration/legacy-data/version-preferences.json) 当前正式窗口没有该入口。对齐前原版 Electron 备份经生产桥接完成预览、取消、确认和重开。开发宿主通过四次 AppKit 选文件及实际窗口确认，两份同版本安装按路径正确区分，重开后选择和备注一致。目录失败、迟到的自动选择及 Apple／Homebrew Apache 包装器已独立复验。[实测](evidence/macos/legacy-versions/README.md) · [后审](reviews/legacy-version-preferences-post.md) |
| 软件版本偏好预检包 | macOS arm64 `c32cd62b` 从干净检出完成归档。解包签名、arm64、实际 LaunchServices 启动及包内备注导出器已独立验证。签名包的系统文件选择和导入界面待解锁后验证。[归档与证据](evidence/macos/release-preflight-c32cd62b.md) |
| 旧版站点登记 | [LHOST01–03](migration/legacy-data/site-registry.json) 明文和编码副本经生产路由预览、取消、确认及重复检查。当前不支持的自定义 rewrite 现会保留并待审核。原版配置旁车、AppKit 与签名包待验。[实测](evidence/macos/legacy-sites.md) · [后审](reviews/legacy-site-registry-post.md) |
| 应用偏好预检包 | macOS arm64 `0e9e0c92` 从干净检出构建。解包、校验和及应用与 worker 的本地签名已复验。锁屏使正常引导及导入窗口的系统操作待实测。 [包与独立尝试](evidence/macos/release-preflight-0e9e0c92.md) |
| Homebrew 更新 | [BU2–4、6–7](evidence/macos/homebrew-upgrade.md) 已在 MariaDB 中文实窗验证同版隐藏更新、MySQL 冲突预览与取消。真实修改仅用隔离替身，Windows/Linux 未验。可用 `python3 -B tests/ui/verify-mariadb-brew-preview.py OUTPUT` 在相同本机包状态下复拍。 |
| 公共 Homebrew 安装入口 | [HBS01–10](modules/brew-setup.md) 的缺失页、取消和拒绝已在 OpenSearch 双语实窗复验。登录 PATH 顺序、统一入口和显式重检通过隔离测试，连续查询增加的 shell 和版本探测均为零。跨模块重挂、组合页及提权后的取消继续验收。 [实窗与登录检测](evidence/macos/brew-setup/) · [独立后审](reviews/brew-setup-post.md) |
| llama.cpp 插件 | [LCP01–33](modules/llamacpp-plugin.md) 五个正式页面已接入 macOS arm64。官方 0.2.11 插件包市场安装及同版本重装、主窗口双语已验。正常版本页冷装两个官方运行时，真实推理、切版和运行中卸载通过。原版 Electron 副本经生产 AppKit 选择器完成取消、导入和重开。55 项定向 Rust 回归通过。跨版本插件包更新、更多原版同态复拍和签名包内导入待验。 [运行时实测](evidence/macos/llama-runtime/README.md) · [旧数据副本](evidence/macos/llama-legacy/README.md) · [视觉后审](reviews/llamacpp-plugin-visual.md) |
| PHP macOS V1 | [PARTIAL](modules/module.php.md)。项目行、侧栏和两种托盘均有真实 sudo 回执，经典托盘启停、原生目录面板、失效安装行及 Nginx 通用 include 已取证。项目内 PID 已验证普通托管与 Terminal 启动、替换隔离和退出。侧栏停止态图标已对齐。在线 Laravel 四种组合成功，Composer 创建已改用普通交互式 PTY。系统包写入、宿主自动启动、签名产物与目标门禁仍开放。旧项目导入另立目标。[本轮实测](evidence/macos/php-goal-final/README.md) |
| PHP 项目 | [PHPJ1–5](modules/php-projects.md) 第一标签已接入。[实测](evidence/macos/php-projects.md)双 PHP HTTP、独立 FPM、侧栏启停、重开、快编换 CLI 和十组对照。[后审](reviews/php-projects-post.md)修正冷启动状态及 FPM 失败传播。终端授权、旧数据与托盘实点待验。外部 PID 不属于当前目标。 |
| PHP 新建项目 | [PHPN1–6](modules/php-create.md) 两个普通入口、跨页恢复、冲突重试、真实离线 Composer、站点保存和 Nginx/FPM [实测](evidence/macos/php-create.md)。[后审](reviews/php-create-post.md)补晚取消、回执丢失、受管 PHAR 副本、站点默认 PHP 与静态确认。正式向导原生目录选择及取消已验，代理设置和在线创建待验。|
| 项目编辑与运行中保存 | [LPE1–6](modules/language-project-editor.md) 已验证[双语三语言抽屉和两组运行中服务](evidence/macos/language-project-editor.md)。[复审](reviews/language-project-editor-post.md)后修正无权限文件及版本探测期间的并发修改，冲突保留原 PID。系统选择器、IME、sudo 与外部 PID 仍待验。 |
| .NET | [DNT1–5](modules/dotnet.md) 普通入口接入，双 SDK、运行时探测、官方缓存安装与离线删除、MacPorts 及 [双语实拍](evidence/macos/dotnet.md) 已测。已完成在线直连安装、缓存重装与卸载。 |
| Rust | [RST1–6](modules/rust.md) 四页已接入。两套真实编译器项目、双语窗口、1.100.1 官方 arm64 下载、1.48.0 官方 Intel 包经 Rosetta 安装卸载和私有 Rustup PTY 已[实测](evidence/macos/rust.md)。系统写入、桌面系统交互、MCP、旧数据和 Intel Mac 待验。[独立后审](reviews/rust-post.md) |
| ClickHouse | VERIFIED · macOS arm64 · [CH1–CH6](modules/clickhouse.md) · [33/33 断言](acceptance/module.clickhouse.json) · [实测与限制](evidence/macos/clickhouse/delta/README.md) · [后审](reviews/clickhouse-post.md) |
| Temporal 和 Temporal CLI | [TM1–7](modules/temporal.md) 两套原版四页已转写并接入。官方 CLI 冷网、Server 与 UI 缓存、两个服务并行、Web 打开、真实工作流重开和运行时卸载均已在 macOS arm64 实测。原版语言加载器实证中文空表并复拍三个受影响模块。[正式入口](evidence/macos/service-governance/temporal/checks.md)补验旧版路径、隐藏 CLI、MCP、托盘动作与切换。相对路径打开的三个 SQLite 库在重开和卸载后保留。[CLI](evidence/macos/service-governance/temporal-cli/checks.md) 独立留证。Intel Mac 待验。[双语正常窗口](evidence/macos/temporal.md) · [独立后审](reviews/temporal-post.md) |
| Neo4j | [COMPLETE · macOS arm64 V1](modules/neo4j.md) · NEO1–6 全部 VERIFIED，34 条断言通过。生产 2111be14。[验收报告](evidence/macos/neo4j/delta/README.md) · [独立后审](reviews/neo4j-post.md) |
| ZincSearch | [模块说明](modules/zincsearch.md) · [本轮验证](evidence/macos/search-engines/zincsearch/checks.md)。0.4.10 与 beta3 验证认证搜索、重开、共享环境文件、双日志、浏览器和回收。浏览器保留旧连接时可以重新启动，冲突监听仍失败。[此前双版验证](evidence/macos/zincsearch.md) |
| RustFS | VERIFIED · macOS arm64 · [RFS1–6](modules/rustfs.md) 32 项通过。[实机](evidence/macos/rustfs-delta.md) · [后审](reviews/rustfs-post.md) |
| Http Serve | macOS arm64 VERIFIED。HTP1–5 五项行为、20/20 目标断言通过。冻结宿主实测 Finder 拖放、Chrome、原生保存面板、二维码覆盖与失败恢复，六个真实监听从 loopback 和两条物理 IPv4 地址返回正确内容。未验另一台设备的入站访问。起点 `ff5dfd4f`，冻结 `39c7e6fb`。[行为验收](modules/http-serve.md) · [增量实测](evidence/macos/http-serve/delta.md) · [目标验收](acceptance/module.httpserver.json) · [后审](reviews/http-serve-post.md) |
| 公共日志卡 | Nginx 正常 Error Log 和 Log 通过真实文件缺失、空、增量、定位、刷新、取消与清空。三个默认动作及 Cmd+F 已按原版工具顺序复测。软折行缩略图拖动与单行内点击通过，长行字宽、标尺及项目抽屉继续验收。[独立后审](reviews/log-overview-post.md)[实机](evidence/macos/log-toolbar/README.md) · [前审](reviews/log-toolbar-pre.md) |
| Flutter | [FLT1–6](modules/flutter.md) 五页已接入。官方 arm64 SDK 缓存安装和移除、真实项目创建与编辑、pub.dev、双语窗口、隔离环境修复已有[证据](evidence/macos/flutter.md)。原生抽屉创建、注册及保存已过，真机与[后审](reviews/flutter-post.md)待跟进。 |
| DNS Server | [DNS1–5](modules/dns.md) 服务及配置已接入。[实测](evidence/macos/dns.md)双语窗口、UDP 高端口重启、通配符和回退。正式 UDP 53 权限拒绝，运行中界面与托盘待验。[后审](reviews/dns-post.md) |
| Numa | [NUM1–5](modules/numa.md) 四页接入。官方 0.25.4 缓存安装、重开、双语 DNS 查询、HTTP 页面、运行中卸载和数据留存[已验](evidence/macos/numa.md)。Homebrew、托盘、切版及 Intel 待验。[后审](reviews/numa-post.md) |
| Ollama | [OLL1–6](modules/ollama.md) 五页接入。0.35.1 缓存安装、官方模型缓存 pull、重开、rm 和活卸载[已验](evidence/macos/ollama.md)。冷下载遭上游客户端拒绝，代理、取消、全局 AI 浮钮等[待验](reviews/ollama-post.md)。 |
| Cloudflared | [CFD1–2](modules/cloudflared.md) [双语窗口](evidence/macos/cloudflared.md) 已验官方 arm64 安装、重开与卸载，Homebrew 实装待验。 |
| Cloudflare Tunnel | [CFT1–3](modules/cloudflared.md) [双语窗口与隔离监管](evidence/macos/cloudflare-tunnel.md) 已验本地编辑、延迟停止和重试。未连接真实账户，待授权隔离验收及旧数据迁移。 |
| ftp-srv | [FTS1–3](modules/ftp.md) [内建监听与双语窗口](evidence/macos/ftp-srv.md) 已测回环被动传输、账户编辑与删除，默认端口与外部客户端未验。 |
| AI 编码 | [AIC01–23](modules/ai-cli.md) 六个普通入口和专属页已接入。[130 张双语原生窗口](evidence/macos/ai-cli.md)、44 项 Rust 与 13 项 NSH 测试通过。[后审](reviews/ai-cli-post.md)已修复同 ID 删除、登录 PATH、配置竞争及深色视觉问题。真实客户端、应用内代理、系统终端、旧资料和发行包仍待验。 |
| n8n | [N8N1–17](modules/n8n.md) 五页已接入。[双语窗口和 2.13.2 隔离实测](evidence/macos/n8n.md) 验证同库重启、健康检查、回收和 WAL 重置。待补真实 npm 变更、代理、MCP 及首次账户联调。 |
| CLIProxyAPI | [CPA1–11](modules/cliproxyapi.md) 五页已接入。[7.2.113 回环与 8.1.28 在线安装](evidence/macos/cliproxyapi.md) 已验，待 Homebrew 实际变更、托盘和 MCP 联调。 |
| Hermes | [HERM1–18](modules/hermes.md) 五页已接入。[隔离命令与 macOS 实测](evidence/macos/hermes.md) 覆盖会话、网关、终端与技能。待应用代理、托盘聚合及真实上游环境验证。 |
| OpenClaw | [OCL1–16](modules/openclaw.md) 服务与配置页已接入。[隔离命令与 macOS 实测](evidence/macos/openclaw.md) 覆盖安装、更新、网关与配置。应用代理和真实外部状态待验。 |
| Podman | [POD1–31](modules/podman.md) 已接入机器、Compose、镜像和容器。见[双语窗口、26 项模板、隔离终端及真实 CLI 探测](evidence/macos/podman.md)。真实虚拟机与引擎变更待验。 |
| MCP | [MCP1–31](modules/mcp.md) 四页、内置目录和本机传输接入。已验证[双语原生窗口、真实回环审批与服务互斥](evidence/macos/mcp.md)。[后审](reviews/mcp-post.md)仍有各软件实际安装、项目服务、动态插件和私有审计待办。 |
| 插件宿主 | [PH01–26](modules/plugin-host.md) 已完成独立核差。[市场和安装实测](evidence/macos/plugin-market.md)覆盖 32 项 Rust 断言、双语窗口、隔离许可与更新回滚。[后审](reviews/plugin-market-post.md)尚待复验。[PH19–20、AM01–11](evidence/macos/ai-memory-engine.md)已实测本地官方包、专属进程、原版回执互读及模拟归档。[AI Memory](modules/ai-memory.md) 已完成备份双向恢复、重连与规则安装的隔离测试，[维护后审](reviews/ai-memory-maintenance-post.md)已复验三项修正。[普通入口和 PH21–25](evidence/macos/ai-memory.md)有 58 张双语实窗、五工具真实回环和跨代授权复验。PH26 记录了独立插件源目录与静态宿主适配器的边界，并补充 Command Shortcuts 的完整包流程复跑。仍需未知写入、图形降级和原生保存恢复面板。历史身份、代理与重启仍待验。 |
| 快捷命令 | [CS01–18](modules/command-shortcuts.md) 已接入原生入口和本地存储。[官方包、控制器和双语实窗](evidence/macos/command-shortcuts.md)及[后审修正](reviews/command-shortcuts-post.md)覆盖损坏重试、两级排序、停用和迟到结果。已完成[独立包读写、热更新与重装验证](evidence/macos/command-shortcuts.md#独立插件包)，并于 2026-12-19 复跑 macOS 构建、失败更新保护、成功更新、重启读回和卸载回收。正式应用保留静态注册。待隔离桌面验证 Finder 与 Terminal 交接及市场 UI 热切换。 |
| NTP Server 插件 | [NTP01–18](modules/ntp-plugin.md) 和 PH18 已接入。[官方包、三模式 UDP、停用重装和 40 张双语窗口](evidence/macos/ntp-plugin.md)实测通过。[后审](reviews/ntp-plugin-post.md)已复验目录替换和热撤销。[视觉复核](reviews/ntp-plugin-visual.md)已复拍中文七列。整体状态损坏后停止已实测。待复跑未固定摘要窗口。 |
| Kafka 插件 | [KAF01–21](modules/kafka-plugin.md) 接入。Apache 4.4.0 安装与缓存重装、Java 25 真实生命周期、Java 21 两语言 48 张实窗、主题重读与配置隔离见[实测](evidence/macos/kafka-plugin.md)、[后审](reviews/kafka-plugin-post.md)和[视觉核差](reviews/kafka-plugin-visual.md)。同页手动刷新失败保留旧行、受管卸载完整窗口和全局交接仍待验证。 |
| FRP 插件 | [FRP01–17](modules/frp-plugin.md)已接入。官方 0.72.1 两端同包下载、缓存重装、真实回环、三次收发与过期代次、日志换链及 72 张双语实窗见[实测](evidence/macos/frp-plugin.md)、[后审](reviews/frp-plugin-post.md)与[视觉复核](reviews/frp-plugin-visual.md)。旧根迁移、环境模板范围、证书选择器、托盘及分组仍需跟进。 |
| OpenSearch 插件 | [模块说明](modules/opensearch-plugin.md) · [本轮验证](evidence/macos/search-engines/opensearch/checks.md)。官方 0.1.1 插件，3.9.0 JVM 与 Dashboards 真实复用、单停及联停。验证 Homebrew、旧目录、配置、临时 CA、本地 TLS、双语四组窗口 64 个状态。[此前实测](evidence/macos/opensearch-plugin.md) |
| Pure-FTPd | [PFT1–2](modules/ftp.md) [双语窗口、真实私有账户与模拟通信](evidence/macos/pure-ftpd.md) 已验版本和模板、账户文件、退出重试。待授权环境验证签名 Helper 和受管 job。 |
| MkCert | [MKC1–6](modules/mkcert.md) 已接入，官方单文件冷网、缓存及[双语原生窗口](evidence/macos/mkcert.md)实测通过，覆盖部分失败、重试、确认前换密钥和重开。系统信任安装、Finder 和 MCP 待验。 |
| RoadRunner | [RR1–6](modules/roadrunner.md) 已验证官方 arm64 冷下载和缓存、[双语窗口和真实 HTTP](evidence/macos/roadrunner.md)、运行换端口、重开、配置冲突与无变更重建、取消及确认卸载。[后审](reviews/roadrunner-post.md)记录跨文件失败、外部授权、PHP 框架与独立 MCP 服务待验。 |
| Swoole CLI | [SWC1–5](modules/swoole-cli.md) 固定原版命令与解析 14 项通过。macOS arm64 官方 5.1.8 实际可运行，6.2.5 因系统缺少 _strchrnul 加载失败。Rust 受管包下载及缓存命中、六文件和卸载通过。双语 AppKit 已启动实际 HTTP 项目，停止后释放端口。旧数据冷启动、坏文件隔离、双语抽屉复测通过。系统选择、实际提权和 MCP 待验。[实测](evidence/macos/swoole-cli.md) · [后审](reviews/swoole-cli-post.md) · [前审](reviews/swoole-cli-pre.md) |
| Git | [GT1–5](modules/git.md) 已按固定 Vue、Git worker、登录 shell 与旧 PTY 历史独立前审。14 张同状态原版窗口、真实只读诊断及隔离用户重读 .zprofile 已验证。已接入正常 TSX 入口，Rust 诊断、真实夹具 PTY、同前缀包保护和独立竞态复测通过，双语 AppKit 诊断、重新读取登录环境、截断提示、切页和终态已验证。系统安装、Xcode 提示和通用 MCP 消费待验。[实机](evidence/macos/git.md) · [后审](reviews/git-post.md) |
| Gradle | [GRD1–6](modules/gradle.md) 已接入两个标签、四个来源。[实机](evidence/macos/gradle.md)验证两版 Gradle、私有 GRADLE_HOME 与别名、真实包、无 Java 离线卸载及 SDKMAN 操作。[后审](reviews/gradle-post.md)后继续 [SDKMAN 首装](modules/sdkman-bootstrap.md)。 |
| SDKMAN 首装 | 原版 [Gradle 缺失页、运行与确认](evidence/macos/original/sdkman-missing/README.md) 已按组件对齐。通过[双语窗口、受管终端、跨页取消与重新检测](evidence/macos/sdkman-bootstrap.md)，实机包写操作与独立发行脚本待验证。 |
| Zig | [ZIG1–5](modules/zig.md) 已接入三页。两套官方预编译工具链通过[取消、缓存、项目、离线重开和删除](evidence/macos/zig.md)，[双语复审](reviews/zig-post.md)通过。旧目录兼容与 MCP 待联验。[.NET](modules/dotnet.md) 与 [Rust](modules/rust.md) 已按原版入口和实拍完成前审。 |
| Erlang | [ERL1–5](modules/erlang.md) 普通入口与[两版 ERTS、私有 PATH、别名、受控 PTY](evidence/macos/erlang.md)已跑通。[复审](reviews/erlang-post.md)后中英文六列一致。仍需系统选择器、托盘与旧数据联验。 |
| 语言项目列表 | [LPL1–5](modules/language-project-list.md) 完成中英 38 个[正式窗口状态与真实 Node/Python 双版本服务](evidence/macos/language-project-list.md)。已修复侧栏缺路径、异常 PID、快编字符串预览和成功提示挡住退出的问题。[独立复核](reviews/language-project-list-post.md)通过已验路径，鼠标双击和真实 IME 等待验。 |
| 语言新建项目 | [LCR1–7](modules/language-create.md) 三语言与站点已接。[实测](evidence/macos/language-create.md)正式 AppKit、42 组图、真实 PTY 和受控命令 36 模板、离线 Go。[后审](reviews/language-create-post.md)确认失败中断、终态和扫描修复。已补齐 Node 的五个页签入口。系统面板、Finder、应用代理联动和在线安装待验。 |
| Node 版本 | [NV1–6](modules/node-versions.md) 与[前审](reviews/node-versions-pre.md)、[原版 34 图](evidence/macos/original/node-versions/measurements.md)。已接入版本页、下载、命令环境和管理器终端。[真实归档与隔离工具验证](evidence/macos/node-versions.md)通过，中英文四个正式窗口及[后审](reviews/node-versions-post.md)验证真实下载安装、目录冲突保留、HTTP 失败、切换及终端重挂。管理器在线装卸、应用代理、历史设置导入待验。 |
| Node 依赖更新 | [NPD1–6](modules/node-package-updates.md) 已按原版模板迁移，通过[英中正式窗口和回环验证](evidence/macos/node-package-updates.md)，覆盖选择写入、阻止降级、冲突、迟到、失败保留及三类实际脚本。[后审](reviews/node-package-updates-post.md)记录修复。GitHub 标签、线上私有认证、代理和特殊范围待验。 |
| Node 用户配置 | [NCM1–4](modules/node-npmrc.md) 已接入，[8 个正式窗口](evidence/macos/node-npmrc.md)验证 56 个选项的代表性联动、立即保存、外改重载、重开、缺失和空文件。[后审](reviews/node-npmrc-post.md)确认冲突恢复与解析修复。待系统文件面板、旧偏好和运行中项目。 |
| PHP 扩展 | [实测](evidence/macos/php-extension.md)两版各 62 项、两来源只读目录、隔离 tap 重试和剪贴板通过。[PHE5](modules/php-extension.md) 的整仓信任与安装合并为一条命令，隔离测试通过，未在系统 tap 授信。PHP 8.7 实机确认 phpredis 按 redis.so 显示已安装。隔离 PHP 8.4 运行 verify-php-extensions.py 验证安装后自动刷新、复制 extension=redis.so 和删除恢复安装按钮。扩展抽屉的提示和 php.ini 开关已在隔离 Homebrew 验证，MacPorts 开关未实写。Homebrew 扩展在真实 PTY 和受控管理器上通过安装、升级、清理、缺库重挂及显式重试。[后审](reviews/php-extension-post.md)复验修订号、迟到预览和结果未知互斥。[PHE6](modules/php-extension.md) 私有 MacPorts 取消、失败和成功写入、两来源删除与 AppKit 重挂通过。未验 Finder、系统目录权限与系统包变更。 |
| PHP 双入口 | [实测](evidence/macos/php-entry.md)覆盖两池、指定行 php.ini 保存重启、17 项常用设置、禁用函数、三种日志和隐藏两个入口时的不同效果。[独立后审](reviews/php-entry-post.md)记录无效行、项目、新建和扩展的缺口。 |
| PHP 版本 | [实测](evidence/macos/php-versions.md)覆盖原版 API 与 8.4.23 双包下载、离线重装、跨页安装卸载及受控双来源。缺 tap、Core 查询失败与同 rack 来源缺行已回归。系统包写入、Intel Mac、全量旧数据及发行验收仍未完成。 |
| Homebrew 更新与清理 | [实测](evidence/macos/homebrew-upgrade.md)覆盖真实 Nginx 更新预览、两个 PHP-FPM 池精确停服、Composer 正常窗口和私有包命令。系统包未变更。[共享实现及已拍状态后审通过](reviews/homebrew-upgrade-post.md)，PHP 来源冲突、父页签与扩展消费另验。 |
| Homebrew 普通变更 | macOS 真实受管服务与隔离包命令通过同目录互斥、独立目录放行和旧客户端复验。已验项目拦截、已识别后代回收与关机等待，[独立后审](reviews/homebrew-mutation-post.md)通过。系统包写入未验。[记录](evidence/macos/homebrew-mutation.md) |
| 常用配置 | 九项与源码共享草稿。隔离文件逐字比对，仅目标指令改变。已实跑默认/导入等操作相关的 AppKit fixture、实际重开恢复模式及默认模板，已拍四列、两列与中文深色。macOS 已验证导入及另存面板取消、Finder 选中配置文件及实际另存的文件名和字节。正向导入与显式保存、原生覆盖取消与替换，以及新建导出目录均已实测。配置写后重启已集成到 main（6f6e71d）。实测 Nginx 新 PID 返回更新后的 HTTP 内容，Redis 新 PID 返回新的 timeout；关闭或手动停止可以撤销在途重启，见 [独立后审](reviews/conf-restart-post.md)；原版真实组件和新版的同数据对照见 evidence/macos/original/README.md。 |
| 静态版本 | 默认 Nginx 入口安装 1.28.0 与 1.27.4，确认 SHA 和两个实际可执行版本；取消/重试、重启、取消与确认卸载均已跑通。Homebrew/MacPorts 只读目录已合入 main（22001fa），Nginx/Redis 各两种来源在真实 macOS 窗口与系统剪贴板核对。失效回退、Homebrew 别名及环境复用均已修复。四次跨模块选择新增子进程 0 个，见[平台来源后审](reviews/version-sources-post.md)。 |
| 日志 | 两种实际文件、原生阅读器、轮转、缺失/空文件、清空确认及失败身份已核实。Nginx 完整实测 HTTP 200、配置、日志与偏好重开；与 Redis 双进程实测 RESP PONG、CONFIG GET、独立停止与三 PTY。缺失、零字节及非空的颜色、字号、行高已按原版实际 Monaco 回归，见 [视觉后审](reviews/log-parity-post.md)。包内 Finder 已核对访问与错误日志的实际选中项。[包内验收](evidence/macos/release-preflight-1044e6e.md) |
| 壳层及服务表 | 壳层首段在两类选中状态与 959/960/961 点宽度上通过 AppKit 验证，独立前后审见 reviews/shell-post.md。新增的 Settings→Module 已验证真实窗口、磁盘锁失败和重开。普通 Nginx 隐藏前后仍响应 HTTP，退出确认后原 PID 及端口回收。后审发现并修正初次加载可能提前构造隐藏模块，独立复验冷启动无 Nginx 页面或数据目录。首启八组预设、落盘失败重试及重开已在 AppKit 实测。修复读错重试的导航后，独立审查验证九个正常窗口，Apply/All 返回业务页，Custom 打开模块设置，见[首启后审](reviews/onboarding-post.md)。签名包已通过实际标题区拖动和两个日志标签间的系统方向键导航。安装表已接入模块目录操作及失败行，两个同版本独立路径的选择、备注、移除扫描目录和重开通过。macOS 发行包通过实际扫描目录面板取消、增加、替换与重开。签名包已独立核对 Finder 打开安装行的实际目标。[系统目录面板](evidence/macos/service-table.md#系统目录面板取消) |
| 后续产品 | 正式 Redis 前置调查见 reviews/redis-pre.md。正式入口已使用逐主版本文档及数据目录，保留原 harness 单独运行。真实 7.2.1、8.6.0 的 Rust 回归与 RDB/AOF 恢复通过，正式 App.tsx 已完成两版本配置填写、日志读取、启动/停机、RDB 恢复、未选行启动及重开，见[运行证据](evidence/macos/redis-product.md)。已有口令及轮换在两个主版本均通过真实 AUTH 与受管重启复查，见[认证实测](evidence/macos/redis-auth.md)。Commander 私有安装、认证 Redis 客户端、SSO 303、并发与回收已在 macOS 实测，正常 Redis 页的按钮和缺少 Node 提示通过。[面板记录](evidence/macos/redis-commander.md)。后审发现的包发布回滚和并发签发前复查均已修复并[独立复验](reviews/redis-commander-post.md)，系统浏览器跳转另验。显式选择已接入 Redis 私有偏好，新数据根、选择、重开及使用前再次校验见 [运行证据](evidence/macos/redis-selection.md)。Node 首段在正常应用实测两份 22.x、坏程序、目录与备注、跨页和重开，[安装表记录](evidence/macos/node-installed.md)。项目登记与 package.json 抽屉已在正常窗口实测，见[项目登记](evidence/macos/node-projects.md)及[依赖和脚本列表](evidence/macos/node-package.md)。Node 普通前台监管通过两套运行时的真实 HTTP 并发测试，正常窗口行开关、侧栏组控、失败隔离和退出回收也已通过[实测](evidence/macos/node-project-run.md)。运行中编辑与移除的服务重启顺序已在真实 HTTP 验证。MongoDB 7.0.34 与 8.2.9 已从正式 App.tsx 选择、填写配置并启动，真实 mongosh 分别写入同名集合并在应用重开后查回，见[数据库运行证据](evidence/macos/mongodb-owner.md)。DbGate 的真实认证、查询与父子回收，以及 MongoDB 的两个系统软件源和受控 PTY 已通过。系统浏览器、系统包写入和 YAML 专属选项仍待验。其余 W2–W9、Helper 和旧数据副本验证、全量性能与发行均待完成。 |
| 启动组 | 正式 Console 入口已接三步编辑器、卡片、默认组和组控。持久化与组成员独立于当前页面选择，两个 7 系服务在两个 8 系仍选中的情况下同时通过真实启动、错误目标停止拒绝、逆序释放。首轮正常窗口通过创建和两服务操作，原版实际拖动保存与双版本对照已独立验证。标题栏遇到单成员错误按组策略执行，损坏组文件保留并可重试，真实 PID 验证通过。签名 macOS 包通过 Classic 和 Modern 托盘的具名组精确启停。[执行记录](evidence/macos/startup-groups.md) |
| 托盘 | macOS 签名包通过真实系统状态栏测试。Classic 菜单和 Modern 面板均可在主窗隐藏时停止、重启 Redis，按组 ID 操作指定版本并恢复主窗口。Modern 在实际 AppKit 状态栏入口显示 270 × 435 点面板。四边、副屏和小工作区位置有定向回归，多显示器实际交互待验。[窗口与面板证据](evidence/macos/tray.md) · [既有独立后审](reviews/tray-post.md) |
| Python | 正常 AppKit 同时运行 Homebrew 3.14.6 与 MacPorts 3.13.3 项目，独立停止、跨页、错误退出和应用回收通过。换用私有启动器后，两套 venv 的实际包导入、子 Python 和普通权限 shebang 路径通过。正式版本库真实读取 Homebrew/MacPorts，受控终端以同一 argv 安装卸载解释器与 pip。已用两版 Python 复跑原版代表模板，发现终端默认结尾会遮蔽缺包失败，新建项目独立前审和接入继续。[运行与恢复](evidence/macos/python-projects.md) · [独立后审](reviews/python-project-run-post.md) · [模板调查](reviews/python-templates-pre.md) |
| Go | 普通窗口同时运行 Go 1.24.5 与 1.26.5，分别验证失效环境隔离、真实 HTTP、日志、独立回收和重开。正式 GVM 页用真实管理器安装 1.26.2 和 1.26.5，验证默认切换、坏 GOROOT 修复、精确卸载与线上目录。官方 Go 1.26.2 与 1.26.5 的静态下载安装、真实编译器、重开与受管卸载通过。原版首次 GVM 安装已复跑，正式窗口接入、项目模板和 GoLand 待验。[静态来源](evidence/macos/go-static.md) · [项目实测](evidence/macos/go-projects.md) · [GVM](evidence/macos/go-gvm.md) · [首次安装调查](reviews/go-gvm-bootstrap-pre.md) |
| Java | 两个正式窗口已同时运行真实 JDK 21.0.2 和 25.0.4.1。各用实际 JAVA_HOME、环境、目录和日志，验证 HTTP PID、独立停止和重开。Tomcat 的双发行 JSP 回归再次通过。Maven 的双版本安装表、选择重开和两个系统版本库已通过。Java 和 Maven SDKMAN 目录已核对真实当前及本地标记。SDKMAN 已实测 Maven 3.9.11 的确认、下载、默认切换、表格刷新、精确卸载和重开。Java SDKMAN 已实测 Corretto 8.512 的下载校验与编译运行、8.472 的精确卸载，以及列表刷新与重开。管理器自身的官方脚本已在临时根复跑；正式窗口引导、静态 JDK/Maven、IDE 和独立审查待完成。[SDKMAN 操作](evidence/macos/sdkman-actions.md) · [Maven](evidence/macos/maven-installed.md) · [SDKMAN](evidence/macos/sdkman-catalog.md) · [普通窗口](evidence/macos/java-projects.md) · [原版前审](reviews/java-pre.md) |
| PHP-FPM | PHP 和 PHP-FPM 可见入口共用安装表与进程所有者。两套真实 8.3.32/8.4.23 同时响应 FastCGI，行详情保存 8.4 的 ini 后只重启该行。签名包复验两入口共用状态、单行停止、正常退出回收及选择重开。独立 Nginx 的 HTTP、HTTPS 也已有真实后端测试。下一段为正式站点绑定及独立后审。[窗口](evidence/macos/php-fpm-window.md) · [后端](evidence/macos/php-fpm-services.md) |
| Site | VERIFIED · [站点 macOS V1](modules/module.hosts.md) · 10 个行为、41 条断言通过。[界面](evidence/macos/hosts-main/README.md) · [同名 Helper v51、系统 hosts 与分域 DNS](evidence/macos/hosts-main/network.md) · [四引擎 vhost 与双协议反代](evidence/macos/hosts-vhost/README.md) · [旧 Nginx 自动接入与默认 80、443 IPv4 通配监听](evidence/macos/hosts-nginx-include/README.md) · [站点变更重启与停服提示](evidence/macos/hosts-restart/README.md) · [自动 SSL 系统信任与 DNS 面板](evidence/macos/hosts-ssl-dns/README.md) · [独立后审](reviews/module.hosts-ssl-dns-post.md)。 |
| 系统 hosts | 正常 Site 页可只读打开固定系统文件，预览完整站点登记将产生的 FlyEnv 条目与合并结果。真实窗口已验证历史站点、别名、损坏登记重试，系统文件身份及内容一致。类型化写入的一次性确认、取消、冲突与退出清理已在独立 Unix 进程和临时文件验收。未注册的正常窗口仍可预览。签名 Helper 部署、真实系统写入和 DNS 刷新继续验收。[预览实测](evidence/macos/system-hosts-preview.md) · [写入夹具](evidence/macos/unix-hosts-writer.md) · [独立后审](reviews/unix-helper-hosts-writer-post.md) |
| 站点自动证书 | Nginx 1.27.5 和 Apache 2.4.66 已用普通窗口签发，真实 HTTPS 验证两个引擎、别名换代、删除和端口回收。签名包另用 Nginx 和 Caddy 验证同一私有 CA 下的签发、原生添加别名、握手证书一致和 macOS 只读查询。两个 Nginx 版本的后端另外验证同名复用和私钥错误保留既有 HTTPS。受信状态、旧 CA 显式导入与独立视觉后审继续。[窗口和实测](evidence/macos/site-auto-ssl.md) |
| 应用日志 | 标准服务动作已写入私有应用日志。真实 Redis 的 PID、停止回执和正常窗口重开通过；独立验证滚动跟随、外部轮换、并发记录及跨进程清空。包内 Finder 已核对选中私有 app.log。非标准事件继续验收。[实测](evidence/macos/app-log.md) · [独立后审](reviews/app-log-post.md) |
| PostgreSQL | [macOS arm64 已完成](modules/postgresql.md)，3 项行为、19 条断言。服务栏与单页日志已复验，双版本、外部目录、MCP、pgAdmin 和 pgvector 见[实测](evidence/macos/postgresql-goal/README.md)。 |
| MySQL 和 MariaDB | [MySQL macOS V1](modules/mysql.md) 已完成，用户排除具名群组。7 项行为、32 条断言通过，含 9.6 / 8.4 / 8.0 / 5.7 实机启动、可编辑 socket 与管理抽屉运行色、顶层错误提示、Homebrew 排序、内嵌终端和独立目录并发，另沿用普通服务。[MariaDB macOS V1](modules/mariadb.md) 已完成，11.8.8 与 12.3.2 实机验证，7 项行为、27 条断言通过。 |
| Apache | [PARTIAL · macOS arm64](modules/apache.md) 前台服务、双日志及原版完整默认文件已验，30/42 断言通过，导入确认失败，11 项未验。[实测与复现](evidence/macos/apache-delta/README.md) |
| Caddy | **COMPLETE — Caddy macOS V1**。三个行为、34 个断言通过。已对齐原版默认文件、恢复草稿和站点导入。两版本实测及独立后审通过。静态下载错误已接入全局提示，限流解除后损坏缓存及卸载复测通过。[报告](acceptance/module.caddy.json) · [证据](evidence/macos/caddy-delta.md) |
| Caddy 与 FrankenPHP Site | 正常窗口已登记独立 HTTP 端口并实际运行两种服务。两套组合验证 FPM、嵌入 SAPI、同端口不同域名、代理查询串、失败保留原 PID 和指定 ID 日志的重试清理。运行态逐站链接已通过两个普通窗口的冲突和重开验证。旧数值 PHP 版本按可信列表恢复唯一匹配，歧义保留原进程与旧记录，旧 FrankenPHP 端口表单继承通过实拍。两组真实引擎与两个普通窗口已验证 HTTPS、私有 CA、用户证书、别名、端口冲突和安全回滚。系统信任、低端口和自定义旧模板待验。[HTTP](evidence/macos/caddy-sites-http.md) · [HTTPS](evidence/macos/caddy-sites-tls.md) · [TLS 独立后审](reviews/caddy-sites-tls-post.md) |
| FrankenPHP | [PARTIAL · macOS arm64](modules/frankenphp-service.md) · 静态下载、两版实窗、配置换代、托盘和组控已测。1.12.2 偶发 139，实包安装卸载已测，卸载后刷新遇信任错误，启动保护和 Host 兼容未闭合。[证据](evidence/macos/frankenphp-native.md) |
| RabbitMQ | 4.3.5 正常窗口、四个私有监听、持久队列和重开已通过。独立复跑验证子进程退出原因、cookie 权限预检保留原 PID、日志同名轮转冲突和先停 BEAM 再回收 EPMD。冷扫需一对私有进程，热扫及应用重开均无新增进程。第二发行版和安装流程待验。[实测](evidence/macos/rabbitmq-service.md) · [独立后审](reviews/rabbitmq-service-post.md) |
| Mailpit | VERIFIED · macOS arm64，5 项行为、35 条断言通过。静态安装、Brew 隔离 PTY、服务与消费入口、配置交接和日志已验收。新配置沿用原版全接口绑定。[报告与边界](modules/mailpit-service.md) |
| Meilisearch | [模块说明](modules/meilisearch.md) · [本轮验证](evidence/macos/search-engines/meilisearch/checks.md)。1.24.0 与 1.51.0 验证双版索引、工作目录下次启动生效、共享 TOML、六组 28 项常用配置、Static、Homebrew 与 MCP 默认目录。[此前双版验证](evidence/macos/meilisearch-service.md) |
| Typesense | [模块说明](modules/typesense.md) · [本轮验证](evidence/macos/search-engines/typesense/checks.md)。29.1 和 30.2 验证认证搜索、API 与 peering 归属、失败恢复、共享 INI、Static 与 Homebrew 的 tap、授权和局部查询失败。[此前双版验证](evidence/macos/typesense-service.md) |
| Elasticsearch | [模块说明](modules/elasticsearch.md) · [本轮验证](evidence/macos/search-engines/elasticsearch/checks.md)。8.19.27 与 9.6.0 使用发行自带 JDK。验证 Static 安装移除、三份配置、认证与双 TLS、索引重开及 JVM 回收。[此前双版验证](evidence/macos/elasticsearch-service.md) |
| MinIO | VERIFIED · macOS arm64。本地单盘、版本源、配置、Console、日志和直接消费者，34 项目标断言通过。[报告](modules/minio.md) |
| 语言项目 | [公共表单后审](reviews/project-edit-post.md)已复核命令键入、滚动和分段。六个模块共用[项目许可检查](evidence/macos/project-license-authority.md)，已验证前三个项目、激活和失效。真实窗口验证[搜索和跳转](evidence/macos/project-license-window.md)。[许可后审](reviews/project-license-post.md)关闭及重载后关闭均通过。[项目环境](evidence/macos/project-environment.md)验证新增文件、手写行、共用目录、逐次启动及终端变量。已复跑四窗，核实完整表单恢复文件时进程未重启，见[运行环境后审](reviews/project-runtime-env-post.md)。[跨模块授权后审](reviews/project-shell-post.md)修复了换路径失败时的旧授权。临时 HOME 在正常窗口通过取消、确认和删除。可用 python3 tests/ui/verify-project-shell.py 重验。下一项先查原版 Ruby、Perl 的版本源和同态窗口。 |
| PATH 与别名 | [正常窗口](evidence/macos/path-alias.md)两种 shell 调用真实 Ruby，保留空参及特殊字符。重开、取消、改名、删除与部分 profile 失败后的修复通过。[独立后审](reviews/path-alias-post.md)确认修订。Composer 绑定实测见下行，旧版数据仅用副本。 |
| Composer | [实测](evidence/macos/composer.md)已验证真实 2.8.7、2.7.9 和 2.11.4、指定 PHP 和切回系统、空列表重入、下载与取消卸载再强删。Maven 两版重开和 MacPorts 读取通过。[后审](reviews/composer-post.md)保留 PHP 父页、备注键、Finder、代理、CP8/9。Nginx 全新下载遇 GitHub 连接超时，待复跑。接续 [BU1–8](modules/homebrew-upgrade.md)。 |
| 自定义版本路径 | [实拍和测试](evidence/macos/custom-path.md)与[后审](reviews/custom-path-post.md)已验证自动保存、关闭后刷新、卸载与重开、四模块真实偏好。新版签名包系统选择器仍需验收。 |
| Ruby 和 Perl | [实测](evidence/macos/ruby-perl.md)四个真实解释器通过项目 HTTP、重开、日志和独立回收。冷启动组与列表刷新同时触发的扫描互相取消已修复并独立复跑。包目录只做隔离查询，公共环境操作另核。 |
| Bun 和 Deno | [四窗口](evidence/macos/bun-deno-window.md)分别实测双项目、双版本 HTTP、独立停止、日志、跨页和重开。已修复仅改备注换 PID 和原路径换版无法重选。[Static](evidence/macos/bun-deno-static.md)已核对真实目录、摘要和取消，Homebrew 仅 Deno。[公共项目表](evidence/macos/project-rows.md)已恢复七列、悬停、快编、排序和操作菜单，接入现有 .flyenv 编辑与普通无 PID 的一次性终端派发。[新增和编辑](evidence/macos/project-editor.md)已实测右抽屉、损坏端口修复和命令原文保存。两个官方 ZIP 的窗口安装和确认卸载分别通过。继续核对授权跳转、目录环境合并、系统选择器与双击。真实用户环境、外部消费者与旧数据待验。 |
| Qdrant | [VERIFIED · macOS arm64](modules/qdrant.md) · [旧库登记、在线安装、MCP 与窗口验收](evidence/macos/qdrant-delta.md) |
| R-Nacos | [普通窗口](evidence/macos/rnacos-window.md)实测 0.8.6 读写、三监听和重开。0.8.9 已复验首启失败恢复、日志段改名及截短保护。[Static](evidence/macos/rnacos-static.md) 与隔离 Homebrew 的安装和卸载通过，[后审](reviews/rnacos-post.md)与[九组视觉对照](evidence/macos/original/rnacos/README.md)已复核。[正式入口](evidence/macos/service-governance/rnacos/checks.md)复验 0.8.10 官方包、配置持久化和 0.8.9 与 0.8.6 切换。0.7.10 旧版通配监听、真实用户跨版本库及系统包写入未验。 |
| Consul | 原版 1.22.7、2.1.1 和原生 2.0.3 均验证 Web、DNS、KV、重启与端口回收。普通窗口已验配置保存、日志和替换程序后保留旧成员。[三来源](evidence/macos/consul-sources.md)已通过私有包操作、真实 ZIP 和独立复审。已修复存储文件缺失导致的空库启动、切换恢复和版本回退，[服务复审](reviews/consul-post.md)通过。[正式入口](evidence/macos/service-governance/consul/checks.md)已复验原生文件面板和 2.1.1 官方包。[窗口](evidence/macos/consul-window.md) · [后端](evidence/macos/consul-backend.md) · [原版](reviews/consul-pre.md) |
| 关于页 | 普通设置已接本地构建版本、主页、仓库及支持链接。签名组件夹具两次实拍和独立复核已完成，[集成签名包](evidence/macos/release-preflight-6319a55.md)导航、三条链接及版本比对通过。更新和反馈能力另计。[实测](evidence/macos/settings-about-local.md) · [独立后审](reviews/settings-about-post.md) |
| etcd | macOS 已安装服务通过独立前审。固定原版 3.6.14 与 3.7.1 共八次真实启动。独立核对默认及相对数据路径均以所选安装目录为基准，双监听、SIGTERM 和 KV 重开通过。原生正常窗口已通过双版切换、配置、日志和 KV 重开。修复了旧安装被替换时的误停、重启前未识别数据库移走、回滚误入空库。独立复跑通过。既有服务签名窗口已通过。Static 3.7.4 已验证官方归档、安装、重开和删除。已验双版删除回退、过期确认保留 PID、私有 Homebrew 行和两层确认。[来源复审](reviews/etcd-sources-post.md)通过。[正式入口](evidence/macos/service-governance/etcd/checks.md)复验 3.7.5 官方包、双日志和同一受管库重开。无归属旧库继续保护，用户现场导入、代理与升级清理待验。[版本来源](evidence/macos/etcd-sources.md) · [实测](evidence/macos/etcd-service.md) · [独立后审](reviews/etcd-service-post.md) · [原版实测与裁决](reviews/etcd-pre.md) |
| Tomcat | COMPLETE — Tomcat macOS V1 · arm64。10 项行为、20 条双向断言、37 个目标场景通过，独立后审已签结。[NOW](modules/tomcat.md) · [证据](evidence/macos/tomcat-gate.md) |
| Memcached | 1.6.42 的正常窗口、配置检查、真实 TCP SET/GET、诊断日志与退出重开通过。外部占用候选端口时原缓存还可读取。已完成固定原版服务表的同状态对照，原版适用的 macOS 软件源继续迁移。[实测](evidence/macos/memcached-service.md) |
| Cron | 正常窗口创建、执行、重开及删除私有任务。真实退出码 7 的输出和错误均可查回，实际工作目录有回执。原版日历规则和表达式兼容已复验。Unix 调度从正常页面确认启用、停用和恢复刷新，使用私有 crontab 进程验证旧包装脚本、工作目录、失败回滚及回执丢失。真实 macOS crontab 和定时触发待验。[实测](evidence/macos/cron.md) · [调度夹具](evidence/macos/cron-unix-scheduler.md) |
| 现有插件目录 | 本地只读路由已按固定原版 13 个清单核对安装资格、重复记录、已知模块和 API/平台约束。正式设置页已通过本地列表、损坏存储时保留上次结果和修复后重试。市场和安装后续结果见上方插件宿主。任意第三方运行仍未开放。[夹具](evidence/macos/plugin-catalog.md) · [正常窗口](evidence/macos/setup-local.md) |
| 官方插件原版复跑 | Command Shortcuts 的 29 项及真实 API 1 包安装、禁用重开与卸载通过。AI Memory 的 226 项及真实 API 2 回环 MCP/渲染 IPC 和重开通过。两个原生适配的后续进展见上方。[快捷命令](reviews/plugin-command-shortcuts-pre.md) · [AI Memory](reviews/plugin-ai-memory-pre.md) |
| 离线许可证 | 使用原版发布公钥核对本机绑定。正式设置窗口验证拒绝无效代码、清空输入、重试及未知状态。合成隔离凭据使 Cron 与启动组第二项在重开后保留，目录锁故障同时传播至两模块。原版 user.json 的显式导入已通过私有副本，真实选择器、账号在线状态和其他消费者待验。[独立复验](reviews/license-offline-post.md) · [正常窗口](evidence/macos/setup-local.md) |
| 工具箱 | 正式窗口已验证反向搜索、Unicode Base64、URL 参数和 URI 编解码。收藏侧栏与原分类都可打开同一工具，关闭重开和取消收藏已通过双窗口实测。原版 JSON 核心已在 Chromium 隔离复跑七类输入，并记录清空旧输出、合法零值和 TOML 整数边界。原版自定义工具已复跑旧文件、按 ID 编辑与删除关联收藏。Hash Text 已在 macOS arm64 800×600 与 1200×600 实窗通过算法、编码、滚动和系统剪贴板测试。原版 Hash Text 同状态截图未能取得，仍标为 IMPLEMENTED，视觉像素对照待补。自定义链接在 macOS 1200×800 实窗已通过新增、首页卡片收藏/编辑/删除、详情页打开/收藏/编辑/删除及删除后重开。旧版 `server/app.tools.json` 副本导入已在 macOS 1200×800 通过 AppKit 选择、预览、取消、确认、重复导入和重启读回，Rust 额外覆盖源文件身份、目标修订、空目标及内置 ID 冲突。独立后审仍有内嵌预览、外部浏览器窗口证据和同状态视觉对照待验，保留 IN_PROGRESS。[自定义链接实测](evidence/macos/tools-custom-links.md) · [旧数据导入实测](evidence/macos/tools-legacy-import.md) · [自定义链接后审](reviews/tools-custom-links-post.md) · [窗口实测](evidence/macos/tools.md) · [Hash Text 实测](evidence/macos/tools-hash-text/README.md) · [Hash Text 后审](reviews/tools-hash-text-post.md) · [Hash Text 视觉审查](reviews/tools-hash-text-visual.md) · [独立后审](reviews/tools-converters-post.md) · [视觉后审](reviews/tools-converters-visual-post.md) · [收藏复测](evidence/macos/tools-favorites.md) · [JSON 调查](reviews/tools-json-pre.md) · [自定义工具调查](reviews/tools-custom-links-pre.md) |
| 其余工具 | [时间戳](migration/tools/timestamp.json)已接入普通窗口。1200 点纽约时区已实测日期浏览、键盘、滚动、空值取消和跨夏令时合并，800×600 中文深色已完成实机与视觉对照。历史秒级时区修订后纽约 1200 点全程通过，UTC 1200 点与中文深色 800 点也已复跑。系统双击剪贴板和弹层外点击待实测。[实测与续接](evidence/macos/tools-timestamp.md) · [工具箱行为基线](modules/tools.md) |
| JSON Parse | `tools.json-converter` 同格式输出、JavaScript 数字索引排序、720 点偏好重启读回、输出格式菜单主题样式及 JSON Minify 输出显示已通过 macOS arm64 验收和独立后审，状态 VERIFIED。[目标验收](modules/tools-json.md) · [证据](evidence/macos/tools-json.md) |
| EncryptDecryptText | macOS arm64 单工具 Goal 完成。八项行为 VERIFIED，四种 CryptoJS 4.2 口令算法通过 Unicode／NUL 固定盐向量、生产 wire round trip、正常 Tools 入口、失败提示及 800／1280 布局验收。原版固定于 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。[目标记录](modules/tools-encrypt-decrypt-text.md) · [行为矩阵](migration/tools-encrypt-decrypt-text/encrypt-decrypt-text.json) · [证据](evidence/macos/encrypt-decrypt-text/README.md) · [独立后审](reviews/tools-encrypt-decrypt-text-post.md) |
| 正则备忘录 | macOS arm64 单工具 Goal 完成，3 项行为 VERIFIED、10 项断言通过，包含正文表格、滚动、收藏重启、系统剪贴板和浏览器跳转。[目标记录](modules/tools-regex-cheatsheet.md) · [验收证据](evidence/macos/tools-regex-cheatsheet/README.md) · [独立后审](reviews/tools-regex-cheatsheet-post.md) |
| 共享 Markdown | Git 与正则备忘录已复验 macOS arm64 两档窗口，Git 代码块改为整块复制。Branching 列表按原版隐藏圆点、缩进 32 点并在代码块后留 24 点。Skills 与 AI Memory 预览已接入共享组件。其余平台和 VitePress 扩展的对照记录见[复验证据](evidence/macos/tools-references.md#共享-markdown-复验)。 |
| 图片压缩 | macOS arm64 VERIFIED，六页、逐项批量、备份覆盖、五类预览与重启已验。补验同目录自动另存、公共大图查看、手柄居中与选色。[目标记录](modules/tools-image-compress.md) |
| 工具箱范围 | 2026-12-19 用户明确移除代码图书馆、代码演练场及网站抓取，均记为 N/A。删除后的 Rust、wire、架构、迁移清单及实际 macOS 工具箱收藏回归通过，独立后审 PASS。[范围清单](migration/tools/excluded.json) · [回归证据](evidence/macos/tools-favorites.md#2026-12-19-撤项回归) |
| Node 项目工具 | 配置/日志抽屉、项目间同名文件、保存冲突和清空已[独立复查](reviews/node-project-files-post.md)。npm、Yarn、pnpm 经过两套真实 Node 的正常 AppKit 脚本执行、恢复相同 PID、非零退出与回收，[脚本后审](reviews/node-package-scripts-post.md)。 |

上一集成点实测 fmt、locked workspace check/test、Clippy、NSH、架构运行时和负例、wire、调度及完整性检查通过。ohmyrust strict 退出 2，42 条警告均来自生成的 .nsh runner；其 fmt、Clippy、test、deny 和 machete 分项通过。新增的目录探测计数回归已通过。首启引导的落盘、竞争提交与旧数据兼容已通过公开路由测试；首启显式释放文件锁后连续 100 轮 onboarding 路由测试通过，独立复跑 30 轮通过。正式 Redis 集成后 workspace test、Clippy、架构与 wire 门禁通过。

macOS arm64 集成预检 `eae1a62` 的历史 ZIP 目录为 `dist/v1-preflight-macos-eae1a62`。干净源码构建、校验、许可证和解包签名通过。包内通过真实 Nginx、原生目录选择与替换、配置面板取消及另存、Finder 选中配置和访问日志。PostgreSQL 17.10 与 18.4 的实际写入、重开读取、切换和回收通过。Redis 7.2.1 与 8.6.0 已通过同一签名包的 RDB 持久化、重开及退出回收。[集成验收](evidence/macos/release-preflight-eae1a62.md)

定向预检包 `9fcd5da` 用真实 Nginx 和 Redis 验证清空确认绑定原文件。轮转后确认保留替换日志，重新查看后 Nginx 可正常清空，原服务继续响应。Redis 两版数据重开和 Modern 托盘再次通过。独立后审核对了发布包和原生红绿证据。历史 ZIP 目录为 `dist/v1-preflight-macos-9fcd5da`。[定向回归](evidence/macos/release-preflight-9fcd5da.md) · [独立后审](reviews/log-file-actions-9fcd5da-post.md)

同一签名包从八个正常进程窗口复验首次启动、锁失败重试、坏偏好恢复、自定义显隐与重开，也通过英中、深色和强调色的正常保存。显示全部与固定原版 macOS 的 71 个模块键逐项一致。独立实拍完成两个尺寸和主题的四图对照，记录 Settings 页签、卡片尺寸与自定义入口差异。[包内设置](evidence/macos/packaged-onboarding-9fcd5da.md) · [独立视觉对照](reviews/signed-onboarding-9fcd5da-post.md)

macOS 签名预检包 `a9130f5` 的设置提交与恢复通过原生回归和独立后审。语言拒写时窗口和 Modern 托盘保持英文，成功后 Modern 和 Classic 原生托盘使用中文。坏设置文件在拒写时保留，恢复后只保存本次改动。历史 ZIP 目录为 `dist/v1-preflight-macos-a9130f5`。原版 34 个内置键、自定义目录和更多消费者仍独立跟踪。[包内证据](evidence/macos/release-preflight-a9130f5.md) · [独立后审](reviews/appearance-commit-post.md)

主线 62d4bf4 在 macOS arm64 通过锁定工作区测试，227 项通过，60 项按前置条件跳过。Clippy、架构、wire、调度和迁移清单通过。该轮独立代理曾暂不可用，现已恢复。Go 新建项目已复跑原版及文件碰撞，生产接入等待独立前审。[集成回归](evidence/macos/integration-62d4bf4.md) · [Go 原版](reviews/go-templates-pre.md)

macOS arm64 主线 `fd793df` 修复 Unix Cron 的锁作用域，锁定工作区复跑 228 项通过、60 项按前置条件跳过。架构运行时、wire 和迁移清单通过。同一轮的 Nginx 与 Redis 7.2.12、8.6.0 后端实装共 9 项通过。[集成复跑](evidence/macos/integration-fd793df.md)

主线 `81ecbdd` 与 A8.6 后端版本发现完成 60 个独立进程的同机对照。Nginx、Redis 的安装身份相同，冷根各执行一次实际版本命令，同根重开零探测，批量目录计数完全一致。300 候选缓存容量和 64 入口调度在当前主线复验通过。较新包与 A8.6 的五轮配对测试显示首窗差异随重复运行波动，Nginx 版本行配对中位多用约 29–35 ms，其中约 21–24 ms 位于触发 Service 后等待下一轮辅助功能轮询。同一路线的 Rust 偏好读取与安装列表查询在 `fd793df` 配对实测中保持缓存行为，版本行差异仍需在原生窗口路径定位。全产品性能仍待验收。[后端探测](evidence/macos/version-discovery-81ecbdd/README.md) · [实际安装列表入口](evidence/macos/nginx-installed-fd793df/README.md) · [原生发行窗口](evidence/macos/window-fd793df/README.md)

Linux arm64 的锁定 Rust 工作区检查及测试通过，212 项通过，58 项按前置条件跳过。真实 Nginx 1.22.1 经正式后端请求完成 HTTP、日志、端口冲突及异常退出回收；Redis 7.2.12 与 8.6.0 通过认证、口令轮换、RDB/AOF 重开及回收。Ubuntu arm64 预检 `e89b50c` 已通过实际打包、校验、原生 GTK 首启、Nginx 1.24.0、配置写后重启、日志、两次退出和配置重开。此段为历史验证。已按本次 macOS 范围清理 Linux 本地归档。[Linux 后端](evidence/linux/arm64-workspace.md) · [Ubuntu 原生预检](evidence/linux/release-preflight-e89b50c.md)

macOS 与 Linux arm64 都已从正式后端验证 Nginx、Redis 和两个 PTY 共存、终端独立关闭及应用退出回收。macOS 持续运行五分钟，60 次探测均通过。Linux `ae259a8` 同时通过含新锁回归的 11 项 Cron 私有用例。该批为定向实测，使用完毕的临时容器和构建目录已清理。[macOS 并行回收](evidence/macos/mixed-runtime.md) · [Linux 并行回收及 Cron](evidence/linux/mixed-runtime-ae259a8.md)

Windows x64 与 arm64 的 GNU LLVM 目标通过锁定 Rust 工作区全目标交叉检查，并链接为各自架构的 PE 工作流测试程序。MSVC 交叉试验缺少 Windows SDK 的 C 头文件。Windows 实机执行、NSH 打包及平台工作流仍为 NOT_RUN。临时标准库、编译器和目标目录已清理。[Windows 交叉预检](evidence/windows/cross-check-5ebbbed.md)


[集成预检 6319a55](evidence/macos/release-preflight-6319a55.md) 已从干净源码重建，解包签名、架构、关于页、设置拒写恢复、etcd 双版独立 KV、监听回收及重开通过。此包尚不含设置 UI。

设置 UI 已合入 f8539a1。[原生窗口](evidence/macos/settings-ui.md)完成重开、拒写、跨页配置和日志、运行期间切换字体并恢复同一 PTY。[独立后审](reviews/settings-editor-post.md)复核 c56a340 的语言配色修订通过。设置 UI 签名包待验。etcd 版本库已合入，普通 Homebrew 变更与受管移除复审通过。后续共享工作见[包管理器验收](modules/version-sources.md)。

从当前 Git 状态和[按工作包维护的迁移清单](migration/README.md)恢复。先按 README 将 rustup 放在 PATH 前部。本机系统 rustc 1.86 无法构建 NSH，rustup stable 为 1.100.1。运行 `python3 scripts/check-migration.py --self-test`，按各条 purpose 读原版、评审、证据与最近失败。只回归实际受影响的路径。共享配置需要 Nginx 专项时用 `python3 scripts/verify-workflow.py --common-fields-only --screenshots-dir /tmp/flyenv-v1-conf-images`。只有涉及 Nginx 完整工作流或发行集成验收时去掉 --common-fields-only，使用本机既有网络代理及回环 NO_PROXY。所有脚本均使用隔离数据目录。
