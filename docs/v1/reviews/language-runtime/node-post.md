# NodeJS 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/node/releases.md)、[场景](../../evidence/macos/language-runtime/node/checks.md)及[前审](node-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## node.runtime-entry

前审处置核可。Module.tsx 注册语言顺序 17，依次项目、服务、版本、.npmrc、新建。核托盘中 NodeJS 按项目分派，另用两个实际 Node 版本核启动，托盘夹具只证明分派上下文。

core.entry node.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入项目，通过正式 App.tsx 窗口核对可见状态。

core.scope node.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame node.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的空项目表。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon node.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 16×18pt，Native 16×18pt，均无裁切。

ui.extras node.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 Node Projects、Service、Version、.npmrc、New Project、FlyEnv、fnm、nvm。未把来源按钮计入顶层页签。

wire.contract node.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A NodeJS 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A NodeJS 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A NodeJS 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A NodeJS 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

packages N/A NodeJS FlyEnv、fnm、nvm 使用 Node 专属控制器，管理器引导命令没有通用软件包目录。

upgrade N/A NodeJS Node 依赖更新针对 package.json，未提供 Homebrew 升级预览。

sql N/A NodeJS 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A NodeJS 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

PARITY module.node node.runtime-entry node_review APPROVED a8d88bd255d9c87b43fd9c44ff76f8bf1975e9861380e3805b5b31c2295b3db8

## node.runtime-installations

前审处置核可。对照 node-installed 的 v24.14.0 与 v22.14.0。原选择、编辑后备注在重开保留。读坏偏好时未覆盖文件，修复再读成功。失效安装仍能备注，不能变更 PATH。

interaction.nested node.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

installations.first node.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path node.mac.installations.path 核实 command-env/env/node 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows node.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.node node.runtime-installations node_review APPROVED 5f9a6768013b4eb699eee84eb2b9683c5ecaded797f1125e2e2ecdd2628a20d3

## node.installed-runtimes

前审处置核可。对照扫描器的系统、私有、自定义、FNM_DIR 与 NVM_DIR 分支及 fnm env 回退。node_installations 以 v999 假目录名分别取得真实输出 72.4.1、72.3.9，链接目标和独立路径分开处理。

installations.coexist node.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart node.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.node node.installed-runtimes node_review APPROVED 9abafd23dc33d1ac42003bc0c738eb42d11c833638f5395b9b4fa39e71441f2f

## node.package-manifest

前审处置核可。在项目行进入 package.json，核对实际路径、脚本先于依赖的顺序和混合字段。node-package 丢失及损坏后分别可重读，恢复不涉及项目外的清单。

PARITY module.node node.package-manifest node_review APPROVED 2a3ea649c29f60ec5c6d0ea2d54a8857f91faad8ec9985b336ab49f7c8a52b84

## node.package-scripts

前审处置核可。核 Scripts.tsx、受管 PTY 和 verify-node-scripts.py。两个 Node 分别跑 npm 11.9.0、10.9.0，并核 Yarn 1.22.22 和 pnpm 10.28.1 的目录、回报和结束状态。后两者使用 run，实测同名 add 命中声明且不产生安装副作用。保留参数隔离、旧清单拦截、复挂同 PID 与清理，区别于原版系统终端拼接。

PARITY module.node node.package-scripts node_review APPROVED d605efdb3f0695a8180c5a1d66a9a0f2860eb9b518a572102097b9f86f8f9f43

## NPD1

前审处置核可。核 Package.tsx 抽屉宽度约四分之三，标题和关闭由项目身份驱动。node-updates 在请求被阻塞时关掉并换行，旧结果未进入下一份文件。

PARITY module.node NPD1 node_review APPROVED b5175919a23ebc3e2e686704bbff0f94d2a7c1e5effa549e253d0b23650057e9

## NPD2

前审处置核可。对照脚本顺序、npm、yarn、pnpm 三个行操作及命令文本。系统剪贴板读回 node fixtures/check.js，复制不写文件。运行结果另由两个真实绑定目录验证。

PARITY module.node NPD2 node_review APPROVED d1cec3c62aa28acd353aeee427e6c3e12b004483a2bf82cb41957bd6781d89a4

## NPD3

前审处置核可。Dependencies.tsx 将组和包名一起作为身份。仅有更新的行能选，普通组在前，链接指向 npmjs.com。对照改写前后清单，未选组和禁选行未提交。

ui.controls node.mac.ui.controls 核 dependency 与 devDependency 两行的名称、开发标志、当前与最新版本。无选择时更新不可用，单选后按钮可用，全选框显示部分选择。

EFFECT labels node.mac.ui.controls 复看两态实窗，express 和 typescript 顺序、Dev 标志及列标题清楚。常用设置另核八个复选和来源选择，末项与原版均省略尾字，按控制名称确认归属。

PARITY module.node NPD3 node_review APPROVED 40a2a560eb4d336538c4f43c9785a7dc27410e89b88c0b59ec28506f593b87ec

## NPD4

前审处置核可。原版隔离的 npm-check-updates 18.3.1 探针并发峰值为 8，缺包收到 8 次请求。核 registry.rs 的范围、项目及 scope 配置、重试和取消。窗口初开和手动重查分轮，各对两目标发请求。等价范围限当前已覆盖的依赖建议和失败处理。

PARITY module.node NPD4 node_review APPROVED dfe9fa194fe7540f18f71c0b15ac668ad8217cddec082888b171f3f15958a080

## NPD5

前审处置核可。原版按包名优先写普通组的歧义已列为差异。保留选中组、键和文件修订同时匹配的保护。核取消、确认后两空格 JSON、并发外改拒绝和锁文件原字节，没有触发安装。

PARITY module.node NPD5 node_review APPROVED 0a463cd1bbe970e1bbc4c7e650bb9beabdb11d4d73c9d55e6f73124b5623fc8e

## NPD6

前审处置核可。对照 State.ts 的当前请求身份与 node-updates 阻塞回放。检查时不可重复，手动刷新仅多一轮。错误和迟到响应未覆盖另一项目，写入后剩余建议仍在。

PARITY module.node NPD6 node_review APPROVED 71a99e55917cef9efe4d2e3b7731b6adc8d5a5bedf5a844ac600e904f79a9b51

## NCM1

前审处置核可。核用户根内的 .npmrc 原文与常用设置往返。空与不存在各有入口，未改的保存保持 inode 与修改时间。保留账户目录、符号链接和文件身份约束，不添加还原模板。

PARITY module.node NCM1 node_review APPROVED 9a9a03575d26a55ed0fd5082bc0ef77bf4637fac918045ca57e08fc6c33f7cfd

## NCM2

前审处置核可。核原文保存、Cmd+S 及 npmrc2 的真实 AppKit 文件面板。导入、另存的取消不改原文，同名覆盖在同意后才替换，另存名 apache-custom.conf。对外改、越界和链接保护按原有写入边界保留。

PARITY module.node NCM2 node_review APPROVED d66b7943bd8714ff0df5f0ce3d8672e2d89e84d6ccd6e289fb8a1f9d55a8d176

## NCM3

前审处置核可。对照 NpmMirrors.ts、node-npmrc 的八类七源共 56 个组合及实窗选项。禁用项、注释的 phantomjs、重复键和未知行按原有规则保留，编辑一项不清洗其他内容。

PARITY module.node NCM3 node_review APPROVED fc26646b9c68b6f0294b767718df593cc449962bbcd15be0e6ea0cfda1b9f569

## NCM4

前审处置核可。核 500ms 合并与显式保存先冲刷待处理编辑。registry 选择 taobao 后五项同步，切回原文时磁盘未改。立即保存也能移除 electron_mirror，重新启用可恢复选项。

PARITY module.node NCM4 node_review APPROVED 7b544ad49df576d4038911e9f13e2dd26eee37f89d291a0be79f57155660f70d

## NV1

前审处置核可。核 FlyEnv、fnm、nvm 来源、currentNodeTool 持久化、远端大于 7 的主版本过滤与一小时缓存。真实目录本轮为 528 项。窗口回到 nvm 时未切换当前 Node。

versions.catalog node.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

PARITY module.node NV1 node_review APPROVED f2a2c3ba34a0d9a00243c23edd1f0300e995df1d1ade9b851b8ba2834acf9a0f

## NV2

前审处置核可。核 59pt 虚拟行、安装排序和双向查询。arm64 官方远端不含 14.21.3，管理器仍可显示。v20.18.1 搜索跨页保留，带空格的导出命令和 fnm use、nvm use 的复制未执行切换。

PARITY module.node NV2 node_review APPROVED c08a51623aff915a6bc91f12ff1031d09e66cbd1c43c1d080c6e20a6c8931975

## NV3

前审处置核可。对照 versions.rs 的目标名、缓存、暂存和凭据。官方 v24.14.0 在 nodejs/v24.14.0 可执行 node、npm、npx、corepack，重装身份改变。取消 22.14.0 不阻断 24，外来目录、重复操作、过期凭据、使用中的版本有保护。

[专属进度行复测](../../evidence/macos/language-runtime/node/transfer.md)挂载 NodeJS 的 versionsTab 和 VersionRow，只替换目录与进度输入。我核对四帧原图并独立量取同一行的蓝色区段。实包安装、取消和移除另按以上记录验收。

versions.change node.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

static.initial node.mac.static.initial 24.14.0 的百分比未知时仅显示忙碌，传入 0% 后显示空轨道。两帧填充均为 0pt，25.0.0 行始终保留安装操作。

static.partial node.mac.static.partial 双倍密度图上 25% 与 100% 的连续填充分别为 74 和 295 像素，即 37/147.5pt。公共表另测 44.5/179pt，分段传输另核 1/4 字节比例。

static.cancel node.mac.static.cancel 公共归档控制器核取消、失败重试与跨页恢复。Zig 真实解包中止后缓存保留，坏缓存仅重取一次。此项只外推共用阶段，模块本体另验。

tasks.partial node.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.node NV3 node_review APPROVED 3a027b22a38bb01f52f93d54c84e821bcbd0f2939360e2ed44934192598ce9e5

## NV4

前审处置核可。核 24.14.0 首装链接、后装 22.14.0 不抢占，以及切至 22、清空、恢复 24 的目标。取消卸载保留备注和目录，删除另一行不清除持有人的链接，保留原有身份限制。

PARITY module.node NV4 node_review APPROVED 3048c22fb94db04f005ea3296ae82e1f7e0236771ca7314f5fd5a6b9adae7e94

## NV5

前审处置核可。核两个工具检测及官方、Homebrew、MacPorts 的缺失入口与禁用条件。原版直接发起，Native 继承执行前确认，Port 明示停用 libuuid。官方脚本参数在私有替身核验，另在隔离目录读取真实管理器，切页未改宿主工具。

PARITY module.node NV5 node_review APPROVED e39273ee5a6f8f0fe834d91360a84817fa2987d8051a79a095c07bf57d3aff9a

## NV6

前审处置核可。核装卸环境、PREFIX、nvm 初始化、默认命令和受管 PTY。沿用执行前确认与身份限制，另核复挂和终态确认。真实 fnm 1.39 与 nvm 0.40.4 核 22.14.0。切默认未带装卸代理，复挂计数不变，取消可释放。

PARITY module.node NV6 node_review APPROVED 922b6b57658e3c62bc3717382323e43950e1718ca7e2ad0888c8cc1747dcc10b

## LCR1

前审处置核可。核语言页与站点入口共用查询和表单。creation2 的分段返回和取消未增加项目。终端按语言归属，换语言不会派发另一套命令。

PARITY module.node LCR1 node_review APPROVED c6cc04c3be09d3952a2bc13010ded71ed4877c5b99aad66a97604d68cd537cc2

## LCR2

前审处置核可。核三份模板契约与 language-templates 回放。Node 13、Go 10、Python 13，按首字母展开为两列。大小写、反向子串及清空查询分别验证，* 显示 latest。

PARITY module.node LCR2 node_review APPROVED 119ff5b3d61b15a98873b01d2a488e2ba79e8b8b7129dcbdb5bf34feda97c474

## LCR3

前审处置核可。核首个运行时和系统命令两分支、目录面板创建与隐藏项、模板版本与再次访问保留。沿用选中目录身份校验，拒绝替换后的路径，未改全局运行时。

PARITY module.node LCR3 node_review APPROVED b125533d01fc47aaa29f6a1aa3998ce5f99046bff827646b9856bdbd38712913

## LCR4

前审处置核可。核 language_create 的真实 PTY 与计数程序，同语言可重取，未结束时没有打开权限。结束后仅本次目录获准，过期会话与无关终端不会抢占归属。

PARITY module.node LCR4 node_review APPROVED 459957e3072b0627ef59232bdb74dfde0abb84cecbfec5bb309b3516d443d0d4

## LCR5

前审处置核可。按 Node 13 个模板逐个核受控 npm 或 npx 参数，指定运行时时前置 PATH、prefix 与 cache。系统分支保留原有值，代理用 3999 而非父进程 3128。未向真实项目下载依赖。

PARITY module.node LCR5 node_review APPROVED 327006d07f7e7bc7e5a9f3a13f7ead1d229c5d97936a6d451ff9e2d35f006e1a

## 2026-12-30 增量后审

node_review 独立复核 macOS arm64 的 26 项，结论 APPROVED。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 含本轮接手工作树。依据 [Node 前审](node-pre.md)、[安装根补审](app-dir-pre.md) 和[桌面存储前审](../desktop-storage-pre.md)，比对实际文件、正式入口、正反向断言与项目保护。上述各节保留原轮次的观察，本次结论适用于标有 node_review 的行。

- `node.runtime-entry`、`node.runtime-installations`、`node.installed-runtimes`。对照 RunPath、ServerPath、Node/index.ts 和 Version.ts。服务发现与内置版本页只认选中的安装根，仍纳入系统、自定义和管理器来源。目录选错、旧成功缓存、带版本号的错误输出、两流拼接及失效重试均有反例。macOS 的 `node/-v/2` 在程序目录中取 `-v`，失败显示命令、输出和状态，不能据此选择或启动项目。对照[故障与恢复图](../../evidence/macos/language-runtime/app-dir/checks.md)，修复的测试行恢复 22.23.3，独立 Homebrew 缺库行仍报错。
- NCM1–4。原版 Config.vue 读取用户 HOME。核对无选中版本时的中英文临时用户原文、常用项、联动和立即保存。显式隔离仍拒绝读、存和定位，链接、空文件、缺失文件及修订冲突各有独立结果。文件面板和 56 个镜像组合沿用[既有实测](../../evidence/macos/language-runtime/node/releases.md)。
- NV1–6。对照三种来源、搜索及安装和切换入口。核对 `user.json` 的 `setup.currentNodeTool`、旧 `env/node`、重启及隔离根无共享删除凭据。旧链接只影响显示。[绑定回放](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖两次启动、备注、别名、Bash 与 Zsh、解绑。官方包、管理器安装命令和取消沿用原验收，保留确认、占用及发布身份保护。
- LCR1–5、NPD1–6、`node.package-manifest`、`node.package-scripts`。核回 Host/CreateProject、Nodejs/projects 与当前模板、项目抽屉和运行入口。复核双项目进程独立退出、清单顺序、文件身份、更新会话和外改拒绝。模板命令、受管终端重挂、注册表请求及依赖分组回写沿用既有双向证据。保持脚本参数隔离、分组和修订检查。

复核本轮 AppKit 窗口记录及原 Vue 对照。六组窗口覆盖 1200 英文浅色、800 中文深色及 1480 中文浅色，首轮摘要与后续环境标记复拍分开比对。真实扫描可多出本机行，侧栏、提示换行和编辑器底栏有原生差异。未在本次审查中重跑应用、读取个人配置、修改 Homebrew 或重装软件，未验其他平台。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `node_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`node.installed-runtimes`、`node.runtime-entry`、`node.runtime-installations`、`LCR1`、`NCM1`、`NCM2`、`NCM3`、`NCM4`、`NV1`、`NV3`、`NV4`、`NPD5` 的登记实现涉及共享改动。Node 安装表沿用 -v、原版本解析、缓存与诊断。scan.rs 新增的错误格式化只用于搜索服务。核过 runtime_cache 的非零退出、刷新、跨进程复用以及 fnm、nvm 与链接目录的原回读。官方源保留 nodejs/vV 私有缓存。NPD5 的 package.json 写入仍走 save_private_config_bound，保留取消、外部修订冲突、同名分组及锁文件不写的原断言。

.npmrc 八项下拉共享同一草稿，未传入 insetForm、trimInput 或 flushCommon。九档宽度共 108 组表单、56 个镜像选择及取消勾选后的恢复均对照过起点。未新增文件对话框、表单内距或保存前置动作。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

该配置没有传入 DocumentColors。对照起点的 360 组配置初始化与 75 组主题组合，原行号和正文色值未变。

NCM4 只复核本次共享变动。原版普通项采用 500 ms 防抖。核对[原专项](../../evidence/macos/node-npmrc.md)和起点代码，原生入口此前已即时更新共享草稿，历史记录的计时表述超出该项实测。复核 verify-node-npmrc 英文正式窗口，五项联动、保存前磁盘未改、取消勾选后立即保存及重开通过。本次新增可选项未改变原生保存过程。

`node.package-manifest`、`node.package-scripts`、`NPD1`、`NPD2`、`NPD3`、`NPD4`、`NPD6`、`NV2`、`NV5`、`NV6`、`LCR2`、`LCR3`、`LCR4`、`LCR5` 仅因公共探针回执变化而重算摘要。核对项目 package.json 抽屉及三语言模板。命令复制、更新请求代次、选中依赖写入、模板终端和过期会话的目录权限仍由原控制器管理。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 旧版插件目录接续对 NCM1 的影响

本次由 `shared_post` 独立复核，仅覆盖 macOS arm64 的 NCM1。登记行保留历史键 `node_review`。对照原版 c39c72df 的 Nodejs/Config.vue 和 Rust 干净起点 5ec12a2d，`AppContext::open` 改用 `Catalog::open` 选择插件目录。Node 仍由内置注册表处理，读写和定位继续指向已校验用户家目录下的 `.npmrc`。

已核对 [node_user_config_is_profile_bound](../../../../crates/application/tests/node_npmrc.rs) 的实际运行结果。隔离 HOME 中的旧版 `plugins.json` 损坏，`plugins.catalog` 先返回 `plugin_state`。随后 Node 能区分缺失与空文件，定位、保存和回读成功。保存保留 CRLF 与 0600 权限，损坏的插件记录内容未变。其他配置目录、过期修订、只读文件和软硬链接均按原保护拒绝相应操作。

Node 页面和配置提供者未改，9 项公共探针回执仍匹配。沿用[原中英文实窗及原样保存证据](../../evidence/macos/language-runtime/node/releases.md#ncm1)，本次未重跑 Node 窗口。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

NCM1–4 使用既有 .npmrc 文档，未传 flushCommon。复核本轮英文私有 HOME 实窗，镜像联动、立即保存、Cmd+S、外改冲突、取消和确认重读、缺失和空文件均符合该入口。NCM4 继续按上节界定的即时草稿和保存结果复用，不据此确认 500 ms 合并时序。插件接续对 NCM1 的结论另保留。版本管理、创建模板与 package.json 动作不经新增刷新。导入、另存与覆盖仍沿用原证，未在本轮重演系统面板。

直接引用文件组件的记录为 `NCM1`、`NCM2`、`NCM3`、`NCM4`。

仅因共享文件探针回执变化而复核的记录为 `LCR1`、`LCR2`、`LCR3`、`LCR4`、`LCR5`、`NPD1`、`NPD2`、`NPD3`、`NPD4`、`NPD5`、`NPD6`、`NV1`、`NV2`、`NV3`、`NV4`、`NV5`、`NV6`、`node.installed-runtimes`、`node.package-manifest`、`node.package-scripts`、`node.runtime-entry`。原实现和双向观察均未变。

`node.runtime-installations` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 Linux 编译补丁对 NCM1 的影响

本轮由 `shared_post` 独立复核通过，保留历史登记键 `node_review`。对照原版 `c39c72df` 的 Nodejs/Config.vue 和 Rust 起点 `f5d163d0`，NCM1 唯一变化的引用是 application/src/lib.rs。仅将 command_env 模块纳入单元测试构建，macOS 和 Windows 正式条件不变。Linux 正式入口未注册命令环境操作。

已核 [Node 用户配置](../../../../crates/modules/node/src/npmrc.rs) 仍从校验后的用户家目录取得 .npmrc，私有文件与保存修订检查未动。macOS 应用单元测试 204 例通过、16 例忽略，桥接检查匹配 104 个 DTO 或枚举和 666 个模块方法。沿用[原双向实测](../../evidence/macos/language-runtime/node/releases.md#ncm1)中原样保存、缺失与空文件、跨账户隔离和旧修订拒绝的结论。未重跑 .npmrc 窗口，未扩大平台验收。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `node_review`。适用项为`NCM1`、`NCM2`、`NCM3`、`NCM4`、`NV1`、`NV3`、`NV4`、`LCR4`、`node.installed-runtimes`、`node.runtime-installations`。用户 .npmrc、镜像联动、项目终端和三来源入口仍由 Node 持有。默认下载不提前报告缓存 100%，同版路径和偏好各自校验。详见[公共改动增量后审](../governance-shared-post.md)。

## 2026-12-31 共享编辑器增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `node_review`。直接引用编辑器的记录为 `NCM1`、`NCM2`、`NCM3`、`NCM4`。`.npmrc` 的缺失提示、原文与常用设置切换、镜像联动、导入比较及显式保存仍使用原控制器。本次其余更新只涉及共享测试回执。详见[共享编辑器增量后审](../governance-shared-editor-post.md)。
