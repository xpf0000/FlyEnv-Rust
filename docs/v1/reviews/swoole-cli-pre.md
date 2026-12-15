# Swoole CLI macOS 独立前置审查

依据 `../FlyEnv` 固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在查看 Rust 实现和主清单之前提取。源文件行号对应固定提交。当前机 arm64，PATH 未发现 `swoole-cli`。本次读取固定 Git 对象，运行原版纯函数断言，未安装软件、未拉远程资产、未启动 GUI 或服务。以下执行流程均为复测规格，只有最后一节标注的断言已运行。

## SW1 模块身份、原版组件及全局入口

- `src/render/components/SwooleCli/Module.ts:4–14` 定义类别 `language`，键 `swoole-cli`，显示名 `Swoole CLI`，sort 8，服务和托盘均为 true。 `aside.vue:2–28` 使用原 SVG、28×28 带 1px padding，点击路由 `/swoole-cli`，动态标题及项目聚合开关。Setup 使用公共模块显隐与排序，`src/render/components/Setup/Module/moduleItem.vue:113–131` 把显隐写入 `setup.common.showItem`。
- 直接迁移 `src/render/components/SwooleCli/Index.vue:1–39`，页顶 `mt-3` segmented 紧随 `main-block`，顺序为 Swoole CLI Projects、Service、Version Manager。Service 使用公共 `ServiceManager/base.vue`，挂载扫描，含版本、路径、备注、PATH、别名与自定义目录入口；路径错误提示与空表复用公共控件。Version Manager 仅 Static，保留 GitHub releases 链接及公共静态版本操作。原版明确关闭 Brew、MacPorts 和 SDKMAN，本模块不增加系统包提供器或直接构建。
- `LanguageProjects/ASide.vue:2–7,27–109` 按项目聚合开关。运行态等于任一服务项目运行，空项目、版本扫描未完成或有项目操作进行时禁用。聚合启动跳过已运行项目，对当前启动批次的同一 primary port 至多调用一个项目；停止遍历运行项目。全部终态后报告首个失败，已独立成功项保留。 `Aside/Index.vue:556–596,789–808` 托盘同步 show/disabled/run/running，命令回调同一 `AppServiceModule` 控制。 `StartupGroup/class/StartupGroupManager.ts:52–63,132–145,185–188` 命名组从语言项目来源按模块、项目 id 及路径查找成员。项目才是被监管的服务；runtime Service 页是安装列表，没有 PHP-FPM 独立启动入口。
- 验收: 在原版支持窗口宽度与同主题语言对齐无项目、扫到两版本、已运行与过渡态。分别切换项目行、侧栏、托盘、命名组后核对一致状态和单次 PID。Setup 隐藏/显示后检查开关与路由重入。原版主窗常规最小 800，工作区宽度低于 1280 时窗口选项比例 0.875，可达 700（`src/main/configs/page.ts:23`、`src/main/ui/PageOptions.ts:30–44`）；实际平台最小宽度以上即可，低于最小无验收。

## SW2 静态提供器、已安装选择及可验证运行时

- `src/fork/module/Base/index.ts:715–752` POST `https://api.one-env.com/api/version/fetch`，macOS 请求体含 `app: swoole-cli, os: mac, arch: arm | x86`。`src/fork/module/SwooleCli/index.ts:123–147` 映射 `Swoole CLI-{version}`，安装目录 `$AppDir/swoole-cli/{version}`，根二进制 `swoole-cli`，根据 URL basename 定归档缓存并从实际文件判断 downloaded/installed；异常路径返回空列表。GitHub Sidebar/Version Manager 链接表明其上游，但源码不含响应条目的固定 URL，未联网验证当前 arm64/x64 是否有可用官方资产，也不能从目录或 mock 输出推断真运行。
- 同文件 `273–295` 经 Base 解现成归档，在嵌套目录找 `swoole-cli`、提至根目录、0755 和 macOS xattr 修复；已有安装目录原版先删再装。检查无二进制/损坏归档的失败终态，旧健康版本及另一路安装的独立结果应保留，避免把原版先删或缺文件返回的边界当成成功。
- 同文件 `149–269` 自定义目录和统一扫描接入（包括根 `swoole-cli`、`bin/swoole-cli`、`runtime/swoole-cli/swoole-cli`）。去重、排序，记录失败路径为禁用行。带邻接 `php.ini` 优先带 `-c` 的 Swoole info 和 `-v`，再 plain `--ri swoole`、`-v`、`--version`。取 stdout+stderr，支持 CRLF、`Version => v6.0.2`、Swoole-CLI 标识，保留 PHP 伴随版本。实际代码允许仅 PHP 输出回退为版本，这是兼容路径与误认普通 PHP 的风险；真实验收至少证明 `--ri swoole` 或 Swoole 扩展实际可用，不能用普通 PHP 替代。禁止把候选准备失败扩散成整页无版本。缓存仅成功版本进缓存，原版 key 为真实路径、文件 mtime 和大小（`src/fork/util/BinVersionCache.ts:10–55`），版本执行受 ini 影响时需审查缓存失效条件。
- 验收: 自定义目录包含两种布局、同文件的链接及一个探测失败条目；对无联网、无结果、失败归档、已下载使用相互独立用例。后续经实际原版限定来源装可用 macOS 预编译资产，执行 `swoole-cli --ri swoole`、`swoole-cli -v` 及项目 smoke；当前没有可用官方资产时如实记录并单独验证来源、归档提取、错误、已存在自定义版本和项目行为。

## SW3 运行时旁文件、项目依赖与路径

- `src/fork/module/SwooleCli/index.ts:26–27,35–121` 仅 FlyEnv 自有版本准备同目录 `php` 可执行副本、`php.ini` 和 `php-fpm.conf`。安装时从 `getcomposer.org/download/latest-stable/composer.phar`、`curl.se/ca/cacert.pem` 补缺的 `composer`/CA；Composer 赋执行权限。下载错误原版被捕获，基础 CLI 与旁文件应按独立结果验证。PHP ini 保留 CA、禁用 Swoole 短名、UTC、内存/上传与 opcache JIT 默认值；FPM 模板含 pid、error 和 slow 日志路径，默认监听 9001。原版扫描会重写受管 ini/FPM，这是用户配置丢失风险；应明确记录 Rust 重扫保留手工编辑与只初始化缺件的差异。建议测试自定义目录无写入，重复扫描不触发旁文件联网。
- 同文件 `297–317` 根据 `version.bin` 返回版本 `php.ini` 和 `php-fpm.conf`，及 `log/php-fpm.log`、`log/www.log.slow`。此预期面是版本配置与日志定位，项目配置入口和项目 stdout/stderr 日志透过共享前端，模板及路径不承诺 FPM 二进制或 FPM 守护进程。
- `src/fork/module/LanguageProject/index.ts:117–154` 项目按相应模式从表单文本或 env 文件读取，以 `KEY=value` 和 `export KEY=value` 识别并去外侧引号；原版 env 文件不可读静默降级。选择实际可用二进制时将邻接 ini/CA 作为项目 `PHPRC`、`CURL_CA_BUNDLE` 和 `SSL_CERT_FILE` 的缺省值，用户配置优先。 `src/fork/util/ServiceStart.ts:326–391` 从项目目录启动, 将所选 bin 目录前置 PATH。系统版本使用空 bin/PATH；原版陈旧选中路径会回退 PATH，需在验收分辨实际选中/缺失/未选。项目没有自动 Composer install、创建框架、编译模块或安装依赖入口。六个 preset 调起用户已有目录依赖，故缺失依赖必须呈现为原项目启动失败与日志，支持后续重试。
- 验收: 经版本选择验证含空格/中文的项目根，输出实际 cwd、所选运行时版本和测试变量。用户填写的 `PHPRC` 与 CA 值优先，可并存两个不同版本。挂载/重扫时确认自定义目录只读。编辑受管 ini 与查看日志，隔离目录中重启后核对内容。任选真实框架 smoke 需具备既有依赖，空目录 failure case 不要求 FlyEnv 补依赖。

## SW4 从 Vue 迁移项目页和抽屉

- 共享 `LanguageProjects/index.vue:1–243,251–359,419–470,520–624` 页卡 header 左侧标题+可清除搜索，右侧 24px 新增目录图标或许可锁；表列顺序 Path、Links（300）、Port（100）、Version（160）、Comment、Service（110）、Operation（110）。空表保持列头和新增入口；搜索按路径/备注/版本。路径打开 Finder，运行控制为播放、停止/重启、忙时 loading；操作菜单包括打开目录、编辑、在终端运行、项目环境、复制目录、日志、存在自定义配置时打开配置、Terminal / IDE、排序、删除。表内双击可快速改端口/版本/备注，支持 Escape 取消，生效重新生成命令。共享端口检查与附加链接保持旧记录可读。原版第四个项目受全局 License 策略控制，沿用产品统一策略记录处置，不另加 Swoole 自有授权。
- `SwooleCli/ProjectEdit.vue:1–238,264–499` 右侧 600px 抽屉，nav 返回与 Add/Edit，独立保存按钮，关闭销毁状态且点遮罩不关闭。原版的 scrollbar、`main-wapper p-3` 与 `main p-5` 按段转 TSX。字段顺序备注、目录、Swoole CLI 版本、框架 radio、Native/PHP Script 时入口文件、端口、启动命令、环境模式与字段、动态自定义配置列表、macOS sudo。返回或 picker 取消无写入。目录预设优先级 `bin/hyperf.php`、`artisan`、`easyswoole`、`server.php`，编辑不重新识别。显式脚本选择、重复配置文件去重、仅已存在候选附加配置、用户配置不被移除。命令在五个 preset 下只读并即时更新，Custom 保留自由输入。默认 Native/3000/使用系统版本/无 env/无 sudo。
- `SwooleCli/project.ts:19–131` 生成命令 `swoole-cli <script> <port>`（Native），`swoole-cli <script>`（PHP Script），`swoole-cli bin/hyperf.php start`，`swoole-cli easyswoole server start`，`swoole-cli artisan octane:start --server=swoole --host=127.0.0.1 --port=<port>`，Custom 保持输入。项目内路径用相对路径，外部使用原路径，包含空格或 shell 特殊字节按原规则引号。候选配置 Hyperf `config/autoload/server.php` 和 `config/routes.php`、EasySwoole `dev.php` 和 `produce.php`、Octane `config/octane.php`、脚本预设的入口。端口字段在原版表单接受任何正整数，而共享表对 TCP 上限有检查；原版差异应有明确处置和测试。
- 没有 preset 的旧记录由共享 `LanguageProjects/Project.ts:114–149,234–269` 识别首批 framework tokens，持久化后恢复。原版抽屉在 merge 前设 native 的直接导入路径有遮蔽推断的可能；要覆盖旧记录打开保存、旧自定义命令及原路径保留。验收包括每种 preset、选择器空、目录自动识别优先级、中文空格路径、类型切换、Custom、表单/快速编辑取消、重启持久化及缺依赖失败。视觉读取原版 Vue 后对齐无项目、项目列表、600px 两种抽屉位置，按参考截图验收同状态。

## SW5 项目生命周期、跨页和恢复

- `src/render/components/LanguageProjects/Project.ts:179–229,271–290,319–345` 配置/日志查看独立，项目新增等待项目目录环境授权同步就绪后入表与保存。编辑运行项目先确认旧服务停成功、再更新并按需重启；确认删除后仍要停成功才清登记。共享快速编辑当前原版先保存再异步 stop/restart（`index.vue:586–608`），如继承既有安全修复应统一为成功终态后更改运行配置。两条路径都要验证失败可重试，不产生第二个进程。
- `ProjectItem.ts:56–63,116–202,209–291` 同项目 start、stop 单飞；UI、托盘、组、状态消费者共享项目状态。IPC 接到本次有效 PID 才标记运行；失败结束 busy 且不凭空声明可停止。标准运行在 `/bin/zsh`，建立每项目 stdout/stderr 日志，候选 PID 用新鲜进程快照核对（`src/fork/util/ServiceStart.ts:310–441`）。 `src/fork/module/LanguageProject/index.ts:42–102,138–181,291–304` 记录本次 PID 与身份；共享停止仅在登记进程及可信后代退出后解登记。旧 PID 文件不得把上次启动计入。本来通过终端启动或启用 sudo 的 macOS 路径需要终端与真实 PID 文件才报告运行成功。Swoole 抽屉没有 PID 文件编辑，直接从项目操作菜单在 Terminal 运行可能提示已打开终端，但原版不会将此动作误记为监管成功。后台组在 Unix 要求 sudo 时须失败返回，无交互提示。
- 验收: macOS 正常入口建立一个真实 HTTP 项目，start 后用该项目端口请求验证真实 Swoole CLI 服务与 PID；切页再返回、项目日志、配置查看、重启 PID 替换、stop 端口关闭、关应用前停止原登记进程。另做部分失败、同项目并发启动、旧 PID/无效 PID/权限取消、项目 A 失败而独立 B 成功，不能误停止其它项目。后台项目运行同一 owner，项目环境和配置来源保留，不向日志输出用户 env/密码。
- MCP 若该公共面已进产品，原版 `src/main/core/mcpToolMetadata.ts:31,83,145` 同时登记语言项目、可申请的版本与静态安装。通过固有项目/运行时访问统一状态与配置，不需要另一条 Swoole 起停路径。

## 历史、实际断言与记录状态

- `eee73d52` 初始加 Swoole CLI 和 RoadRunner，后续 `963af8ee` 与 `5df76d07` 补归档、界面和 runtime 行为。 `c9264299` 增加版本配置及日志枚举。 `41722017` 接入 MCP。 `b437993d` 引入通用 bin version cache，并带当时的 `scripts/bin-version-cache-test.ts`；固定提交的 scripts 树未保留这一测试脚本。 `f84aed13` 的 Swoole 组件 diff 仅 preset 类型排版，共享改变包括进程身份与生命周期。固定提交保留通用 `scripts/language-project-ports-test.ts`、`scripts/startup-group-runner-test.ts` 等；Swoole 关键字脚本历史命中还包括通用 plugin 打包和已删除的 Windows 实际模块脚本。本次未找到专属 macOS 原版行为测试。
- 执行 `node` 从固定 Git 对象加载 `SwooleCli/project.ts` 经 TypeScript transpile，别名对应原 helper 实际使用的 `pathe`，并提取同提交 fork 内的 parser。14 个断言通过，覆盖 6 种命令、默认端口、相邻目录前缀边界、旧项目推断、显式 Custom 优先、CRLF extension 输出、Swoole-CLI 输出、纯 PHP 兼容解析、无效输出。首次 harness 因传给 Node 内部 `Module._compile` 的 filename 未设而退出，改为明确的 require/exports 编译函数复测通过。
- GUI、真实 CLI/归档、托盘实际操作及 Swoole HTTP project 在本次盲审范围只有源码依据，留实施后复测。未执行 Nginx 或 Redis 工作流。


独立审查人 swoole_pre。

# Swoole CLI macOS 前置清单交叉

先完成了独立盲审 `swoole-cli-pre.md`，随后读取 `swoole-cli-main.md`。原版固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。

| 主清单 | 一致项、差项与处置 |
| --- | --- |
| SWC1 正常导航 | 一致。第三段实际标签是本地化 Version Manager，首段是 Swoole CLI 加现有 Projects 词条。模块图标 padding 3 来自 Module，侧栏实际 SVG 为 28×28 加 1px padding。保留 Setup 的语言模块显隐与排序，按 `Index.vue`、`aside.vue`、`LanguageProjects/index.vue` 转 TSX，主窗测试只取实际支持宽度。侧栏和托盘操作项目集，Service 段的安装列表不含独立 Swoole/FPM 启停。无项目、初始化、安装扫描失败、项目 busy 和部分成功都须交叉验证。 |
| SWC2 发现与诊断 | 一致，补 `src/fork/util/Version.ts:379–474` 的标准根 `/`、`/opt`、`/opt/local`、`/usr`、定位既有 Brew Cellar、PATH which，以及 `sbin/swoole-cli` 通用 fallback。保留既有可发现外部安装能力，可复用 Rust 既有扫描优化。扫描发现已存在包并不新设 Homebrew/MacPorts 安装来源。成功二进制缓存仍应命中，探测失败重试。记录 PHP-only 解析的历史兼容边界，真实运行验收必须验证 Swoole 扩展。假二进制样本只用于 parser/失败测试。 |
| SWC3 Static | 一致，来源和架构已实查，下方列明。OneEnv 数据为发现来源；归档交付源是上游 GitHub release。校验有上游 SHA256 的候选，旧版本无已发布哈希须保留事实并按既有静态提供器规则处置。只在受管目录初始化 PHP、INI、FPM 模板和 sidecar；允许 Composer/CA 离线失败独立显示并可重试，保留已成功的 CLI。旧代码无条件覆盖 php.ini/php-fpm.conf，发行版应明确记下重复扫描保留用户编辑的区别。验证无 CLI 或错误归档不得宣称安装成功，删除只触及指定受管版本。 |
| SWC4 真实项目 | 六 preset 主清单齐全，补 600px 添加与编辑抽屉字段顺序、源码自动识别优先级和空选择、搜索、表格快速编辑、侧栏批量同端口去重、配置/日志分轨、项目显隐。保留明确 Custom 和已持久化路径，补旧无 preset 记录的导入复测。`f84aed13` 针对 Swoole 源专属更改仅类型排版，旧记录推断的直接出处是 `LanguageProjects/Project.ts:114–149,234–269`，共同生命周期、身份与单飞才由共享历史修复支持。旧 Vue 抽屉在默认 native 之后 merge，隐式覆盖 legacy 推断；兼容优先在缺省前验证。旧抽屉允许大于 65535 的正整数，公共表编辑拒绝无效 TCP 端口，产品统一端口规则时标明刻意差异。保持编辑运行条目等待 stop 成功、失败保留原配置和 retry，快速编辑也适用。 |
| SWC5 配置、日志与消费者 | 两个 ini/FPM 和两个 FPM 日志由 fork 枚举，实际消费者是 `src/main/core/MCPTools.ts:706–745` 的路径清单，原版 Service 表无这些快捷操作。项目选择实际存在的 preset 配置使用 `LanguageProjects/ConfigViewer.vue` 75% 抽屉；项目 stdout/stderr 用 `LogViewer.vue` 75% 抽屉。这些和 `index.vue:503–508` 单独的项目环境编辑器均保留。项目版本设置在 `Project.ts:434–520` 更新已授权工作区 `.flyenv`，保留非本项目的用户行且整合 shell 钩子/授权；不能用 “后台项目 env 前置 PATH” 代替该用户入口。启动时版本二进制目录前置 PATH，邻接 ini/CA 默认注入，不覆盖用户 env。macOS 项目终端与 sudo 的身份和 PID 条件按共享 owner，后台不得弹窗。托盘和命名组沿用同一项目停止/状态契约，MCP 沿用固有元数据与授权。 |

## 实测目录与上游发行元数据

2026-12-15 UTC，向原版 `https://api.one-env.com/api/version/fetch` 发送 app=swoole-cli、os=mac、arch=arm 和 x86 的查询，均获得 HTTP 201、应用 code 200。向 GitHub Releases API 查询 24 条官方 release 后，按完整 `browser_download_url` 与 OneEnv 结果相等交叉匹配。原版的 x86 映射到资产名 x64。每个归档的项目目标名为 `swoole-cli`，此名来自固定原版的归档提取，未检查实际 tar 内成员或运行二进制。

| 架构 | OneEnv 版本数 | 最高版本、资产名与大小 | 最高版本官方 SHA256 |
| --- | ---: | --- | --- |
| Apple Silicon arm64 | 17 | 6.2.5，tag v6.2.5.0，`swoole-cli-v6.2.5-macos-arm64.tar.xz`，25,651,504 bytes | `7279153e01805df714427c26c555cf0653204feba17309d60b3b57048db9bf42` |
| Intel x64 | 16 | 6.2.0，tag v6.2.0.0，`swoole-cli-v6.2.0-macos-x64.tar.xz`，28,625,048 bytes | `3e8dfd620972c310b1c82ce8ac87ff76ac67a3b3958ce2f99c59a80223d5d276` |

arm64 9 条 GitHub asset digest、3 条同名 release-note SHA256，5 条未找到所发布的 SHA256。x64 6 条 asset digest、3 条同名 release-note SHA256，7 条未找到。OneEnv 自身没有 digest。较早版本的 `all-deps.zip.sha256sum` 不是相应 CLI 文件的校验值。明细在同目录 `../evidence/macos/original/swoole-cli/macos-asset-metadata.tsv`。无归档下载、解包、执行或编译。可复查 [原版 OneEnv 目录接口](https://api.one-env.com/api/version/fetch)、[官方 GitHub release API](https://api.github.com/repos/swoole/swoole-cli/releases?per_page=100)、[官方 arm64 release assets](https://github.com/swoole/swoole-cli/releases/expanded_assets/v6.2.5.0) 和 [官方 x64 release assets](https://github.com/swoole/swoole-cli/releases/expanded_assets/v6.2.0.0)。

## 原版断言留存

在 Rust 仓库根运行 `node docs/v1/evidence/macos/original/swoole-cli/original-assertions.cjs ../FlyEnv`，产出 `swoole-cli-original-assertions.txt`。从固定 Git 对象加载源函数，通过现有原版 node_modules 的 TypeScript/pathe，14 项断言通过。该脚本验证固定原版源行为，仍需用 Rust 新实现的正常入口验证相同状态。
