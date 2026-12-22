# RustFS macOS 独立前置遗漏审查

前置 reviewer 为 `rustup_page`，与主清单作者独立。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先从原版 Vue、共享组件、fork、历史源码与回归独立核对，未读取主清单。已查询原版目录和官方发行元数据，未下载运行上游归档，也未改原版或 FlyEnv-Rust 工作树。源码中的 Vue 目录大小写是 Rustfs，后端是 RustFS。

## 正常用户路径

| 路径 | 原版事实与迁移边界 |
| --- | --- |
| 注册、导航、空态 | Module.ts 注册 objectStorage、asideIndex 5、服务与托盘、30×30 无额外 padding 的原版图标。aside.vue 使用共享开关禁用说明、组控和状态，点击开关阻止导航。Index.vue 有 Service / Version / Configuration / Log / Error Log 五个顶级页，Error Log 来自 common.label.errorLog；两种日志无子标签。共享 AppModuleSetup 在无选定版本首次选择 Version，已有版本首次 Service。Service 空表仍有七列表头与 Element Plus 本地化空文案。可直接打开 Config，和安装状态无依赖。 |
| Service 卡专属路径行 | Index.vue tool-left 从共享自定义扫描目录按钮后开始，随后可选已运行的绿色 HTTP globe，再显示一行 Data Directory（util.mysqlDataDir 标签）、可揭示路径和 Edit。该行在停止、运行与无安装都存在。原码保留 flex items-center gap-1 pl-4 pr-2，路径文字可截断、hover 黄、Edit 独立于路径点击。若未选版本显示 needSelectVersion；这个字符串为 truthy，旧的 :disabled=!DATA_DIR 没禁用 Edit，打开选择器后 setter 又丢弃结果，点文字还可能拿 i18n 文案调用 shell.openPath。保留位置和本地化文案，禁用无真实目标的动作。路径选择与共享扫描路径按钮不同。 |
| 选择目录、重开与真实运行路径 | Rustfs/setup.ts 的 localForage 键 flyenv-rustfs-storage-dir 按二进制真实路径映射。已选安装没有覆盖项时用 BaseDir/rustfs/data；选择现有/新建目录只改变该 bin 的持久化设置，不移动或清理旧数据。取消选择不改变。aside.vue startExtParam 在该 bin 上读取覆盖或默认，行服务、侧栏、组控从 ModuleInstalledItem.start 接同一个参数。运行时换路径仅影响下次 Start/Restart，进程持有真正启用的目录快照。文件选择返回时须仍归原捕获 bin/拥有者，不能根据异步返回时的当前选择写另一项。 |
| 版本与安装 | Index.vue 只启 Static，明确隐藏 Homebrew 和 MacPorts，主页指向官方 GitHub 仓库根。RustFS::brewinfo 有 rustfs 查阅分支，macOS 原版版本发现走 versionLocalFetch(..., rustfs, rustfs) 因此保留 AppDir、PATH、标准安装前缀、既有 Homebrew Cellar、用户声明扫描目录；并不表示 RustFS 页增加包管理器源或须代装。TaskQueue + 已有 BinVersionCache + 真实路径去重，二进制运行 --version，旧正则抓 rustfs 后至换行，完整 prerelease/preview 版本和大小写资产映射实测后再登记。原版 enable 比较 version !== null，探测返回 undefined 时可能误成可用，迁移保留错误的行及诊断且不允许启动。 |
| Static 下载、完整性与卸载 | 原版 POST app=rustfs,os=mac,arch=arm 或 x86，取得每项官方还原 URL，分版本缓存 rustfs-版本.zip 以及 AppDir/rustfs/版本/rustfs。真实文件存在映射 downloaded/installed，复用共享下载、解包、跨页进度、失败/取消；macOS 安装后对具体二进制做 xattr 修复，再跑 --version。旧 fork 用 basename + cwd 做验证，macOS 应使用受管绝对路径和实际文件身份。可信官方 tag、架构、准确资产名和 digest 绑定、原子提交、拒绝错误包和冒名文件。通用卸载使用两阶段确认和同一受管安装身份，外部已有安装只定位。版本目录与共享配置、自选/默认 volume 不同，卸载保留数据。 |
| 单个 Code 配置 | Config.vue 挂共享 Conf，路径 BaseDir/rustfs/rustfs.conf，initConfig 初次创建空文件且已有不覆写，通常不会创建 .default。可无安装编辑。Code 初始，原版 per-module ConfStore 保存 Code/Common 模式，工具顺序为模式图标、定位/保存、导入/导出、官方链接，明确隐藏 Load Default 而不是显示禁用图标；文件扩展 conf、共享 INI。保存更新文本后对仍在运行的当前实例节流重启，失败回到现有通用失败语义。新实现用共享 revision、dirty、原子写入和有身份的重启队列。 |
| Common 配置 20 项与顺序 | 共享 Conf/common.vue 按字段首次出现顺序渲染 Network、Security、General、Advanced、Performance，默认都展开。字段卡含启用复选框、原始 env 名、tip、禁用态输入、select 或原版 Folder 选择。Network 三项 ADDRESS（:9000）、CONSOLE_ADDRESS（:9001）、SERVER_DOMAINS。Security 十一项 ACCESS_KEY、ACCESS_KEY_FILE、SECRET_KEY、SECRET_KEY_FILE、TLS_PATH、KMS_ENABLE、KMS_BACKEND、KMS_KEY_DIR、KMS_VAULT_ADDRESS、KMS_VAULT_TOKEN、KMS_DEFAULT_KEY_ID。General 三项 CONSOLE_ENABLE（true）、REGION、LICENSE。Advanced 一项 OBS_ENDPOINT。Performance 两项 BUFFER_PROFILE_DISABLE（false）、BUFFER_PROFILE（GeneralPurpose）。KMS backend 选 local/vault；三个 boolean selects 用 true/false；profile 选 GeneralPurpose/AiTraining/DataAnalytics/WebWorkload/IndustrialIoT/SecureStorage。Access/Secret 文件为文件选择，TLS/KMS path 为目录选择；原有英文组名在中文也不换字，tip 取 rustfs 命名空间。 |
| Common 与 Code 的共用草稿 | Config.vue onTypeChange 用当前草稿建卡，500ms debounce 深层监听把启用/禁用写回同一编辑器草稿，只有共同 Save 才写磁盘；原版对未知行通常保留，匹配正则却可能错误处理注释、同名前缀、重复键或含等号的值，切页时 debounce 可能跨清理。准确键与首个等号拆分，所选字段按用户动作写回且不破坏无关属性、注释和 CRLF；切页、切表单和保存不得丢最后一次修改或重放旧草稿。原版 Config.vue 的 console.log 会打整份配置和匹配值；不能随 Common 带入。源码保留存取密钥行但不得在 app 诊断、遥测、截图或 URL 暴露真实 Access/Secret、Vault token。 |
| 后端配置及 d6feaa21 卷目录修复 | RustFS fork 只收 rustfs.conf 中前缀 RUSTFS_ 非空行，trim 行后首个值可含等号，最后一条同键覆盖；完整 env 给子进程，已知 20 项又按值拼对应 flags。选定目录或默认 data 先 resolve/mkdirp，考虑上游 RustFS 即便 argv 单独接收绝对路径仍按空格拆 volume，实际用 dataDir 作 cwd，最后的位置参数必须是单 token “.”，不回退到绝对 volume。ACCESS_KEY_FILE、SECRET_KEY_FILE、TLS_PATH、KMS_KEY_DIR 相对值仍以原 bin 父目录解析，是同提交历史保留的行为。测试安装、数据、密钥路径全部含空格/Unicode/单引号；不创建拆出来的 Files 等误路径，不开 UNSAFE_BYPASS_DISK_CHECK。 |
| 真实进程、秘密、诊断 | 原版按该版本 exe、显式 RustFS args/env、选定 cwd 启动，PID 路径 BaseDir/rustfs/rustfs.pid，服务管理器登记 PID 后停止和关机统一回收。共享原版两秒存活即成功；新监管复用所有者及 PID/generation，结合真实 socket 和 S3 就绪，支持重复、取消、退出、端口占用、日志失败、子进程早退出，旧实例停失败禁止切换。RustFS 默认单实例（原版 isOnlyRunOne 未显式关闭）。原版 sensitive=true 已对诊断 argv/env 脱敏，但直接密钥与 Vault token 还是显式 argv；可在实测等价时使用私有 stdin 无关的进程环境或 credential file，避免从进程列表看到，继续保留各配置项实际语义。上游缺地址/凭据会采用 :9000/:9001 和公开预置认证，需明确原版一致边界与安全默认，真实验证固定 loopback、自有强认证以及没有 OTLP 目的地址。 |
| 自带 Console | 原版只在安装行 run 为真时显示绿色 globe，20×20、内左距 10，无其他安装/等待面板。openURL 宽松读 env 中任何含 RUSTFS_CONSOLE_ADDRESS 的第一行，最后冒号字段提取端口，缺时为 9001，永远发 http://127.0.0.1:端口/。因而也可能加载被注释、旧重复配置，读取当前文件不等于运行中的地址，关闭 Console 时原版仍会尝试打开。用已拥有服务启动快照和 Console 有效端点来确认，同时明确关闭时的反馈/显隐。核对默认根路径与实际上游 Console 跳转，S3 与 Console 监听归属各自验证；不下载独立 rustfs/launcher、rustfs/console、rc 或后台系统服务。 |
| 日志与 MCP / 组控 | Logs.vue 两路用当前版本 rustfs-版本-start-{out,error}.log；无目标/缺失显示共享 No Logs，禁用定位刷新清除，现存零字节仍是独立状态。Base.listConfigFiles 上报 rustfs.conf 名/路径/存在性；getLogFiles 的 name 与 basename 同，版本 trim 再去空格，无版本返回空，MCPTools 和 MCPContextResolver 复用文件清单，不返正文。主进程 MCPTools.startServiceImpl 对 RustFS 直接 callFork(...,startService,v)，不经渲染 localForage 的 startExtParam，因此原版 MCP 启动可能只用默认 volume。新版后端统一可信 per-bin 设置可解决这一边界，补历史和消费者，不在模块里另写 MCP 服务器。 |

## 可核历史和目录

- 4ea29530 引入 RustFS fork 与 Vue；d6feaa21 修复带空格的 volume、旧安装相对路径以及服务的敏感日志标记。原版 scripts/rustfs-start-test.ts 是有明确 win32/测试官方 Windows 包路径 guard 的回归，v1.0.0-alpha.99 默认卷和 1.0.3 自选卷含空格/Unicode/单引号，相对 key file、最终 argv “ .”、/health 200、.rustfs 写入真实路径、固定 PID 文件、stop/quit 后完整回收且保留同名无关 PID。这里继承跨平台行为断言，未运行该 Windows fixture。通用 scripts/service-start-diagnostics-test.ts、scripts/version-delete-test.ts 与 version-delete-ui-test.ts 同样适用当前尝试 stderr、原子回收/隔离和强删流程；已读未执行这些回归。c9264299 增模块的 MCP config/log 清单，494c7bfa fork i18n，4d6bb6e0 统一 Error Log，89f834c4 共用 ServiceSwitch。演示包 d21d7532 的测试是字幕与渲染，不是服务回归。
- 实际原版目录 arm 只返回 1.1.0-preview.1 和 1.0.7，x86 只返回 1.0.0-beta.10-preview.1。每条原版 URL 均为官方 tag 下的 arch-latest.zip，实测 metadata 同 tag 也有 arch-v版本.zip 且 digest 相同。必须把看起来含 latest 的名字与确切 tag、架构、digest 配对，不能将其替换成无标签 latest URL。官方当前指南提示后期没有 Intel 资产；现有目录里的历史 Intel preview 资产是已证实例外，不自行加入其他安装来源或构建缺失版本。 [官方 macOS 说明](https://docs.rustfs.com/en/installation/macos) [上游发行页](https://github.com/rustfs/rustfs/releases)
- arm 1.0.7 官方 SHA-256 为 4b8c7cf06c9b1c640bf48efdb92f0ab6857cac2836f591f3642c81d2d2f0813f，大小 100487074 B。arm 1.1.0-preview.1 为 4f216c440bf1524f89ca0383723cdef78a8dbbc27fc843941194abb45c6b68a0，264323221 B。Intel 1.0.0-beta.10-preview.1 为 3028dde219dd82b257bda453ad991fb73e4e053d3b10f7b202e4297d3ac56471，68957289 B。原版目录还原与官方 metadata 比对记录在上游独立证据。盲审阶段未核 ZIP 字节或二进制，后续实测仅对两份 arm64 官方包通过。上游许可 Apache-2.0，打包时仍核对归档随附告知材料。 [官方发行页](https://github.com/rustfs/rustfs/releases) [官方许可说明](https://docs.rustfs.com/en/installation)
- 官方区分 S3 默认 9000、Console 默认 9001，/health 是活性，/health/ready 是存储及 IAM 真正就绪，Console 可显式关闭。在端口为 0、旧版不支持 ready、已经停用健康 probe 等用户配置下，应根据实际所选版本验证，不将状态推断为成功。上游也可能按 OBS_LOG_DIRECTORY 切到文件输出，正常的 stdout/stderr 空白不能视同错误。 [官方状态检查](https://docs.rustfs.com/en/operations/status-check) [Console](https://docs.rustfs.com/en/administration/console) [CLI](https://docs.rustfs.com/en/reference/cli) [观测配置](https://docs.rustfs.com/en/operations/observability)

## 验收矩阵与本轮范围

固定 Vue 已完成桌面截图与只读断言。1200×800 英文浅色、900×800 简体中文深色，真实祖先 Element Plus locale 与共享布局。目标为已装/无装 Static、Service 停止/运行与路径行、无选择提示、Edit picker 的取消/选择/跨版本保留、两种保存配置模式与各五组、两条独立日志的存在/缺失、globe 的默认/自定义端口和打开请求。截图使用虚构路径和凭据，不启动第三方服务。

独立实机阶段已运行 1.0.7 和 1.1.0-preview.1 两份官方 arm64 ZIP，逐包验证同标签资产摘要和 Mach-O 架构，只临时提取测试二进制。归档至多每版本一份，外部环境不写入。独立临时安装、现有数据和日志目录都用含空格和 Unicode 的绝对路径，数据卷 cwd + volume "."；相对 key files、TLS 或 KMS（按可行性）归旧安装目录，使用受控假凭据，不发送遥测。S3 和 Console 只监听分开的空闲回环端口，验证 PID 拥有 socket、/health 与 /health/ready、Console 路径跳转、有/无认证的真实 S3 对象操作（临时 bucket 写读，重启验证同对象）、禁用 Console 后只保留 S3、两个日志对当前版本的文件状态，并验证 stop/退出后网络关闭和无关同名进程保留。未启用 disk-check 绕过。每条版本用独立空数据目录，跨版本读写兼容仍未验证。与上面的 Windows 回归相同语义，实际执行平台为 macOS arm64；Intel 只有目录元数据，待有对应系统时单独验。

下游正常 AppKit 再从空根进入模块，切换两语言 1200/900，验证静态安装、Code/Common 保存/失败与模式复开、数据路径选择取消与版本隔离、Core owned 实例 + 浏览器行为、日志分路、运行中退出和版本卸载只回收应用目录。记录端口、进程身份、测试数据留存和截图，而非只看控件是否渲染。

## RFS1–6 正式交叉核对

主清单与独立盲审编写完成后交叉核对。RFS1–6 准入实施，逐项验收仍以实际实现证据为准。

| 编号 | 交叉核对与处置 |
| --- | --- |
| RFS1 | 原版 Vue 五个顶层标签、七列表格、绿色 globe、路径标签和 Edit 树序一致。实拍有装和无装的默认页分别是 Service 和 Version，中文实际空表为“暂无数据”。无真实版本的提示文案沿用原版，禁用误把该文案传给目录打开器、或进选择器返回后丢结果的动作。保留已有公共外壳。 |
| RFS2 | 仅 Static，与共享发现既有官方/外部/Homebrew 的本机二进制并行。探测命令失败或拿不到完整版本时保留原有诊断且禁启动。目录返回值与官方标签、架构、资产名、SHA 完全匹配，arm 两条和 Intel 历史一条。arm 两份 ZIP 只有根 `rustfs`，解包大小为 257253136 B 与 889691208 B，设运行时上限时纳入后一份大小。供应渠道、包管理器执行范围和历史 Intel 例外均不扩展。 |
| RFS3 | 共用 `rustfs.conf`，路径缺失才将其初始化为空，原版没有 `.default` 按钮。Code/Common 每模块保存模式，共享一份现有草稿和原子保存。切换或最后一次编辑后直接 Save 时须保留未过 debounce 的最新改动；未知 `=`、注释和前缀冲突不应污染。真实 Vue 模板 20 个字段按 Network/Security/General/Advanced/Performance 五组出现，中文组名也保持英文。文件选择和目录选择按原控件结构。运行时配置保存的重启仍走共有机制。 |
| RFS4 | 所选安装真实身份是 per-bin 数据目录键，Edit 选择器的异步结果只能保存到打开时的 bin；取消或失败保留旧值。如果 bin 在待答期间不再可信则拒绝提交。改目录不搬动数据，运行实例继续使用自己的卷快照。原版 `d6feaa21` 的 `cwd` 和单字面 `.` 修复及四种相对路径保持。 |
| RFS5 | 继续使用进程登记的 API/Console 快照和 owned PID，分别测试地址与响应。Console 根需要浏览器导航请求头才会由 S3 路由转换为 302 `/rustfs/console/`；普通 HTTP 是合理的 S3 XML 403，不能判为 Console 不存在。设置禁用时单看进程运行不够。显式地址和认证保持行为，记录首启绑定和凭据若作安全调整的边界。原版两路日志独立；缺失时禁用定位/刷新/清除且显示提示，现有零字节时三工具仍可用。 |
| RFS6 | 原版 GUI、侧栏、组控传递该安装的 `startExtParam`，MCP 直接 fork 可能遗漏目录。新版由宿主统一真实设置，停止、重开、退出、两阶段删除的身份不分叉。MCP 在无版本时不列日志，只公开路径和状态。受管包删除保留数据、配置、日志。 |

固定 Vue 已在隔离 Electron 实拍 28 张图。当前 AppKit 是否同态及 Intel 官方目录是否运行仍须分别验证，独立原版前审不据此给通过结论。

[原版双语截图与同态测量](../evidence/macos/original/rustfs/README.md) · [上游独立实机与资产校验](../evidence/macos/rustfs-upstream.md)

## 2026-12-22 增量独立前审

/root/pre 在未知主清单时从 c39c72df 独立提取注册、五页、Service 表和按 bin 选卷、20 项配置、日志、发布及消费行为。交换 RFS1–6 后认可主体范围，补入 89f834c4 空安装提示、第二安装树、内部目录、软链重定向、bin 替换和失败保留映射。原版 setup 与 d6feaa21 的末尾点参数继续保留，坏行不作首选。长任务仍由 Packages、InstalledController、OwnedService 和捕获的 bin 持有，取消未发布，已有服务在候选预检失败时保留，退出按实际 PID 回收。未增桥接路由。

### 截图反馈 · 地球按钮

独立预审 icons 对照原版 c39c72df 的 Rustfs/Index.vue 和 VersionManager/index.vue。原版 20px 图标的外部间距在服务页迁入按钮内部，导致图标偏右。版本栏单独限制宽度为 24 点。按用户要求统一使用公共 IconButton 的 32 点方形点击区，保留服务运行条件、绿色、打开中禁用和两个入口各自的目标。其他模块独立工具保持原样。
