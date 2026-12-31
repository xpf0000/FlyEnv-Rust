# Python 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/python/parity.md)、[场景](../../evidence/macos/language-runtime/python/checks.md)及[前审](python-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## python.runtime-entry

前审处置核可。Python/Module.tsx 按原版项目、服务、版本、新建排列。中英文项目菜单均核 PyCharm 位置，托盘用独立监听夹具，版本没有 Static 或 SDKMAN。

core.entry python.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入项目，通过正式 App.tsx 窗口核对可见状态。

core.scope python.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame python.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的空项目表。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon python.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 18×18pt，Native 18×18pt，均无裁切。

ui.extras python.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 Python Projects、Service、Version、New Project、Homebrew、MacPorts。未把来源按钮计入顶层页签。

wire.contract python.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A Python 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Python 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Python 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Python 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

static N/A Python 原版版本页没有 Static 本体归档来源，仅显示对应包管理器。

sql N/A Python 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Python 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

PARITY module.python python.runtime-entry runtime_scan_review APPROVED 5282fa286a50b550c9acd6eb30c216a18b61e91ceea5897b7baea2b97bf93368

## python.runtime-installations

前审处置核可。对照版本文本、环境和 alias，核 Python 的独立目录规则以及真实安装根。3.14.6 venv 另在项目窗口回报所选解释器、依赖和项目环境。未把系统行也计成受管行。

core.failure python.mac.core.failure 从已显示的受控候选移走可执行文件，环境操作未生成链接。恢复同一文件并手动刷新后重试，验证确已落盘。

ui.controls python.mac.ui.controls 对照安装表首末可见测试行与独立的菜单、备注及打开路径处理，取消后无配置提交，版本本身没有切换操作。

interaction.nested python.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

messages.error python.mac.messages.error 英文和中文各移走一次受控程序，检查顶部提示数为一、旧提示数为零，距顶约 16pt，水平中心误差低于 1.5pt。

messages.lifetime python.mac.messages.lifetime 英文点击关闭、中文等待消失，各再等 450ms 验无重复，随后可重扫原安装。

installations.first python.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path python.mac.installations.path 核实 command-env/env/python 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows python.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.python python.runtime-installations runtime_scan_review APPROVED 00b4db7d1b59724f953885a919a133c0ec0f22f231ea647a653a2165f8be5971

## LCR6

前审处置核可。核原声明与 13 个参数序列。language_create 的隔离 PTY 记录 FastAPI、Flask、Streamlit、uv 等分支，系统 PATH 与指定目录分别验。沿用已有外部工具确认、路径身份及不覆盖保护，应用代理限于创建进程。没有把模拟下载记为真实安装。

PARITY module.python LCR6 runtime_scan_review APPROVED a1f6d1b911dd333973937849921b8284b2b613c0a190dc7241999717cfeec3a2

## python.installed-paths

前审处置核可。确认本次在排序前逐根保留首个可用解释器，只有全失败的根保留一项错误。python_layout、python_keeps_the_first_usable_executable 与实际解释器测试核 framework、libexec、bin/python3 和跨根隔离。

installations.coexist python.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart python.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.python python.installed-paths runtime_scan_review APPROVED 8ff315b55259f0bbdda9a20ffd38250a2b5a48e07338035be726335c4b1c8d59

## python.package-sources

前审处置核可。官方选择限 Brew 和 Port。实际窗口读取两份宿主目录，另在受控 Port 记录 python313 和 py313-pip 的 clean 两次、装卸各一次，未另查无关已装包。宿主程序只读。

versions.catalog python.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

versions.change python.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

packages.partial python.mac.packages.partial PackageCatalog 共享探针覆盖成功项和独立错误，状态未知的目标不能触发安装。结合本模块的筛选及受控查询核查适用边界。

packages.trust python.mac.packages.trust 核公共包表对待信任来源与普通失败的区分，取消不提交。各模块在包管理器入口复用此路径，未在宿主执行第三方信任操作。

upgrade.preview python.mac.upgrade.preview 公共 Homebrew 测试核 stable、revision、冲突与预览取消，更新结束后重查的逻辑限于该来源。本模块专有匹配另验。

tasks.partial python.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.python python.package-sources runtime_scan_review APPROVED e65cf8966ca058f17a78a223670359997038982897220bf492ab1f022fc4d03f

## python.new-project-templates

前审处置核可。创建页与站点弹窗均从真实列表取首项与 latest，检索按语言隔离、取消不登记。13 项分支和终端归属由私有 PTY 验证，真实 venv 启动另验，未宣称安装全部框架。

PARITY module.python python.new-project-templates runtime_scan_review APPROVED 76caaf2e64f6223e040ecb80e8cf481afea386b9da2ee6e89ee693ec9eaf6189

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `LCR6`、`python.runtime-entry`、`python.runtime-installations`、`python.installed-paths`、`python.package-sources`、`python.new-project-templates`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

对照 `Python/index.ts` 与 `python/src/lib.rs`，检查 framework、libexec/bin、bin/python3 以及应用目录。macOS 成功探测优先 stdout，在程序所在目录执行 `--version`，保留既有预发布和错误规则。核对缓存规则变化与 `app_dir` 反例，stdout 版本已变且 stderr 仍是旧值时，项目重新验证拒绝运行。两套本机解释器探测通过。旧标记按 `env/python/bin/python3` 独立识别。13 个模板的可选解释器、PyCharm 和两种包来源仍沿原有条件。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`python.runtime-entry`、`python.runtime-installations`、`python.package-sources`、`python.installed-paths` 的登记实现涉及共享改动。复核原 3.12、3.14 的解释器与 shim 观察，按既有顺序选首个成功路径，全部失败保留一项诊断。首开项目、venv 绑定和无效选择回退未变。PackageCatalog 仍按 Versioned 查找，仅有 Port 时仍选 Port，并按目标版本派发 pip。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`LCR6`、`python.new-project-templates` 仅因公共探针回执变化而重算摘要。新建模板继续按原系统分支和指定目录的终端环境执行。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

Python 路径、包源和可选解释器的模板命令仍走原入口。文件查找既不切换解释器，也不进入创建终端。项目文档另见 shared-files-2。

仅因共享文件探针回执变化而复核的记录为 `LCR6`、`python.installed-paths`、`python.new-project-templates`、`python.package-sources`、`python.runtime-entry`。原实现和双向观察均未变。

`python.runtime-installations` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`python.installed-paths`、`python.package-sources`、`python.runtime-installations`。framework、libexec 与 bin 候选仍按安装根筛选，专用 shim 保持同一解释器约束。Brew / Port 默认选择及配套 pip 过滤未动。详见[公共改动增量后审](../governance-shared-post.md)。
