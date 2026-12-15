# Swoole CLI SWC2 / SWC3 macOS 独立实现后审

swoole_install_review 先查固定 c39c72d 的 src/fork/module/SwooleCli/index.ts 和 util/Version.ts 语义，再查 808ceab 上的工作树、原版资产表及现有运行回执。只读检查，未额外启动应用、运行测试或更改仓库。结论为 arm64 5.1.8 实际安装、发现、保留编辑、卸载的已测路径通过，下面列出尚需处置的差项。

## SWC2

- 原版 Version.ts 的 findInstalled 按传入 binPaths 顺序取第一个命中。原版调用先查 swoole-cli，再查 bin/swoole-cli，随后 runtime/swoole-cli/swoole-cli。审查时 interpreters/src/discovery.rs:180 只传嵌套路径，platform/src/discovery.rs:99 在标准路径之前尝试 alternatives 并早退。一个自定义根同时含根程序和嵌套程序时会选中错误程序。将原版三项有序传入并验证同根多候选。原有共享发现保留受管收据、旧 FlyEnv app、既有 Cellar、系统目录、PATH、自定义目录、标准 sbin 及去重。
- swoole_probe.rs 的 --ri swoole、-v、--version、相邻 ini、stdout 与 stderr、Version =>、Swoole 和 PHP 回退符合原版安装表。无 ini 时省去两条重复命令。缓存沿用 VersionCache 的二进制身份、共享单飞和目录批处理，增加 ini 身份，检测前后复查，失败可复试。原版 binVersion 额外返回 PHP 伴随字段，安装表只取 version。当前 Rust 仅保留版本标签。缓存校验只测试非空，建议沿用其他解释器的版本格式校验。ini 不可读或实际为目录时 ini_identity 会先失败，尚未进入无 ini 命令回退。
- 外部扫描不写 php 或配置，受管安装在首次发布时写入。重复扫描保留用户编辑。原版会重写受管 php、php.ini 和 php-fpm.conf。现实现若用户删除受管副本或配置，刷新不会再创建缺失文件，PHP 别名也未用 INSTALL_MARKER 单独检查。对需兼容的缺文件恢复应限定有效受管收据且只新建缺失项，保留已有配置和外部目录。

## SWC3

- 对照 macos-asset-metadata.tsv 的 33 条记录，代码 tag 映射均匹配，swoole-sha256.txt 的 21 条与有上游摘要的记录逐项相等。5 条 arm64 和 7 条 x64 原始数据没有发布 SHA256，无法以本次证据断言全部旧版可安装。新版本仍经 GitHub 精确资产摘要和受控下载。发现 feed 时用三段版本与特定四段 rebuild 推导精确 URL，未来出现未映射 rebuild 时公用 parse_versions 会拒绝整份目录。避免使用归档自行生成的校验值放行。
- 原版 _installSoftHandle 从解包根下搜索 swoole-cli 并提升到根。实现只在根下检查文件。首次检查的两个实际归档都有根程序，仍需覆盖有效单层包目录、缺失与歧义候选。新建私有文件解压、大小边界、SHA256、Mach-O 架构、成功 --ri swoole 和同版本校验先于提交。未复现带隔离属性的实际文件，原版 binXattrFix 的作用与此处新建解包文件的差异应按实测说明。
- 模板取自原版，ini 证书路径使用最终位置，php 为独立可执行副本。prepare 逐个尝试 Composer 和 cacert，单个失败由 managed_zip 记录 warning 并保留成功 CLI。但 composer.and(ca) 在两者失败时仅返回首错，Static 已安装后缺定向补拉入口。建议保留各项诊断和成功项，补拉只在用户明确操作或原版允许的安装时进行。下载的 PHAR 和证书仅检查文本标记，无法识别尾部截断，完整性证据范围限于主归档。既有 Composer 模块的签名验证可供受管 PHAR 复用评估。
- TempDir、受管 owner 租约、发布前验证、取消与 rename 互斥、收据和移除前后身份复查、项目运行闲置保护与共享逻辑一致。手动确认 Force Delete 明示删除整个目录。异常强退跳过 TempDir 析构，未看到当前解释器的 .transfer- 残留回收。需要时参考 Node 已有受管 marker 和目录身份检查，仅回收本操作遗留。取消、并发、失败时隔壁版本保留和强退恢复均需定向验收。
- 原始 swc-install.log 显示 17 项目录，调用 GitHub tags 接口 403，0 字节，状态 Error。加入 pins 后 swc-install2.log 的 5.1.8 缓存命中为 0 网络归档字节、20.00 s，swc-cold.log 为 18,408,876 字节、11.91 s。二者同 SHA256 8caec360b3c36a6e325c9aa2ac6353b1c30c21aa47f90ed78a85657054569cef 且无 warning。对应测试通过六文件存在、ini 证书路径、人工修改后扫描、目录确认及精确移除。测试入口为真实 Rust provider。双语 GUI、真实项目生命周期、旧目录导入、Intel Mac 和未发布摘要的历史资产需按各自证据核验。


# Swoole CLI 项目与消费入口独立后审

swoole_project_review 从固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 SwooleCli/ProjectEdit.vue、project.ts、LanguageProjects/Project.ts、ProjectItem.ts、fork/module/LanguageProject/index.ts、ServiceStart.ts 和 MacTerminal.ts 核查行为，再检查 59ed1ab 上未提交的实现。只读审查，没有启动 GUI 或测试。本次尚有以下差异。

## SWC1 入口

SwooleCli/Module.tsx 注册 language 排序 8，28 点侧栏图标、服务和托盘。languageProjectModule 的 Project、Service、Version 顺序及英文单数和中文符合原版，archiveHomepage 指向上游，无包管理器列。ProjectRuns.runGroup 保留服务过滤、同端口去重、独立并行结果和首个失败报告。正常窗口的各状态视觉和冷启动托盘操作需以对应实测确认。

## SWC4 项目编辑与持久化

- 项目抽屉沿用原版 600 点、55 点顶栏、基础信息、运行时与六个预设、按需脚本、端口、启动命令、环境、配置文件和 sudo 顺序。项目命令生成、路径转义、Custom 优先和 Hyperf、Laravel、EasySwoole、native 的目录优先级可从 Project.ts 与 swoole_project.rs 核实。保存前对端口做 1–65535 检查。绑定目录可搜索绝对路径，普通用户的未绑定版本保留系统路径。
- **修复目录探测竞态。** 原版只在路径真正变更时执行 applyProjectPath。ProjectEditor.tsx 的目录 onBlur 每次都 inspect(true)，创建项目时仅聚焦离开便可能重置手选 Custom、脚本。异步回执要求整行 draft() === row，填备注、选版本或改端口都会丢掉尚未到达的预设，随后 Save 的 inspect(false) 也能抢先覆盖目录请求。记录上次探测路径，仅路径变化时排队，按路径、预设与脚本身份接纳回执，其他字段从当前草稿合并，保存等待最新探测。打开已有项目时按原版 520–521 行补已存在的配置。选路径对话框和目录输入失焦同时发生时，避免过期响应丢弃明确选择。
- **修复失败重试。** inspect 捕获错误设置 message，成功后未清理，Save 仍被旧 message 拦住。重试成功后清理当前错误，保存根据本次 inspect 结果决定。对不存在的路径失败后在相同路径创建目录、不改表单直接重试。
- **旧数据冷启动。** 原版 LanguageProjects/Project.ts 第 114–149、234–257 行在加载所有记录后推断和重新生成命令，变化时落盘。当前 serde alias 能识别旧 swooleCliPreset 与 swooleCliScriptPath，Editor 和 quick save 会生成命令。读取 projects 及启动组直接从存储读取的路径尚未重建缺省或失效命令。需在可信的 Swoole 导入或运行时读取路径完成规范化，保留显式 Custom。仅改命令生成函数不能覆盖冷启动。共享结构的两个 serde alias 对所有语言生效，含新旧同名键的记录会因重复字段反序列化失败。将旧键兼容限定在相应模块的存储读取，遇双键优先新值，成功保存后再移除旧字段。
- 预设只显示主端口。若旧记录包含无效附加端口，prepareProject 可能无声阻止保存，附加端口在这个表单里不可见。应提供明确错误及修复途径，不能静默覆盖用户数据。非 Custom 的启动命令使用 disabled 代替原版 readonly，需核对可选择复制和文字透明度。共享编辑器有新增条件分支，针对未配置 presets 的一个正常消费页验证旧模式、服务开关、环境、配置、日志与 PID，不需要跑服务全套。

## SWC5 配置、启动环境和终端

- 原版按存在性合并配置、不覆盖已有行。当前只允许同项目根内的常见文件。用户显式选取项目外 PHP 脚本时，原版把存在的脚本列入配置。现有 inspect 会过滤外部路径，脚本只能运行，若需要编辑需通过已有项目授权的文件选择流程绑定。同样检查 /tmp 到 /private/tmp 的标准化，项目根会 canonicalize，配置路径须与最终根一致。
- fork/module/LanguageProject/index.ts 第 119–149 行从项目变量和文件读取显式值，对空缺的 PHPRC、CURL_CA_BUNDLE、SSL_CERT_FILE 按实际相邻文件补值。run.rs 第 395–432 行先合并整个宿主环境，再由 interpreters/src/lib.rs 的 entry.or_insert 设置默认值。宿主中的旧值或空值可能覆盖所选版本。run/terminal.rs 第 100 行生成的脚本只有项目变量和 PATH，未执行以上默认值。提取供两条路径共同调用的项目环境默认值规则，保留用户显式非空值。不要将宿主所有变量写入 Terminal 文件。若复用已有 configure_environment，核对 Java 与 Go 的专属设置，避免扩大行为变化。
- 原版 ProjectItem.ts 第 276 行明确将交互 sudo 路由到可见终端，后台拒绝。MacTerminal.ts 第 34 行在用户可见终端中请求权限。现有 run.rs 的 check_launch 拒绝 sudo 和外部 PID，run/terminal.rs 在派发前也两次走了相同检查。开启原版 sudo 开关后两个入口均不能启动。只有明确交互入口可选择原版可见终端行为，后台、托盘和组启动要维持原版的非交互约束。不要将授权或终端派发当作已监管的服务进程。
- 原版 ServiceStart.ts 第 331 行在启动前移除旧 stdout/stderr。run.rs 第 541 行使用 append，保留历史输出。需在迁移清单明确该差异及其理由，确保两次启动都能定位当次日志。项目环境文件和普通启动的环境变量是独立入口，共享项目存储已保留 shellPermission 确认及 .flyenv 操作。

本轮仅核对源码和已有证据，实际 NSH 成功状态、启动与停止、环境优先级、旧项目重开、迟到响应与错误重试均需按最新测试记录复核。

## 审查期间修订复核

ProjectEditor.tsx 后续工作树已引入 lastDirectory、pending、inspection，并使用当前草稿合并配置和预设。路径、脚本与手选预设会使旧请求失效，备注和版本不会。保存先等待 pending，成功时清 message。上述目录竞态与重试问题已有源码修正，尚需真实交互验证。残余是 choose 与 pickEntry 仍用整个草稿引用判断对话框结果，当 blur 引起的探测在系统选择窗口打开后完成，可能丢弃本次明确选择。可以在取 before 之前先设置 choosing 并等候当前 pending 或比较当前目标字段及目录身份。原版挂载时的配置文件同步仍须核对。

Java 和 Go 目前通过 configure_environment 补 JAVA_HOME、GOROOT 和 GOTOOLCHAIN，若将相同方法接入终端，需核对这些运行时已有的终端行为。更窄的接入方式是为显式项目变量增加仅由有需要的运行时实现的默认值处理，保留现有运行时的后台配置顺序。


# Swoole CLI 独立视觉后审

swoole_visual 先查固定原版 c39c72d 的 SwooleCli/Index.vue、ProjectEdit.vue 及 docs/v1/evidence/macos/original/swoole-cli/shots 的 14 张基准图和布局记录，再查 59ed1ab 上的 TSX、tests/ui/verify-swoole-cli.py、swc-appkit2.log 和 swc-native 的 13 张 AppKit 图。两套窗口均为 Retina 2×，英文浅色 1200 × 800、中文深色 900 × 800。只读已有证据，未重新运行应用。图上位置按逻辑点计算，边框和圆角采样允许约 1 点误差。

## SWC1、SWC2、SWC3

- 三段顺序、项目标题英文单数、中文标题、英文展开 280 点和中文折叠 45 点、卡片起点与工具位置一致。原版隔离 renderer 仅装载单项侧栏，AppKit 启用多模块。两者都能从绿色图标或开关识别运行态。
- 项目七列排列、搜索和添加入口一致，表头下边界均 y190，第一行均从 y191 开始。启动后出现绿色链接、停止与重启。900 点需要横滚到操作列，脚本实测在此状态打开编辑。原版第一列表头截为 P… 或 路…，AppKit 容纳 Path 或 路径。AppKit 的鼠标悬停和成功提示均对应刚执行的操作。
- Service 有目录、刷新、版本、路径、备注、环境、别名和行操作。首行原版 y191，AppKit y190，行高约 53 点。真实 5.1.8 外部安装的状态与原版两个安装加一个错误行不同。当前图未覆盖错误行和受管 Env 选择。
- Static 唯一来源、官网图标、刷新、库名、下载留白、独立版本列、安装状态与右侧动作一致。表头和数据行高均为 59 点，AppKit 整体高 1 点。中文库名在原版被截为 Swoole CLI-6…，当前显示完整。5.1.8 从外部目录发现，当前静态目录的三条 Install 与受管安装状态分开，UI 尚缺受管卸载同态图。
- 图上暗色背景、卡片和抽屉内层面板的原版像素色为 #1d2033、#282b3d、#32364a，AppKit 为 #1b1d2d、#242635、#2c2f41。截图色域和渲染平台也可能影响读数。

## SWC4、SWC5 抽屉

- 宽度 600、顶部栏 55、内卡宽 576 双语吻合。基础信息、运行时选择与六个预设、PHP Script、端口、运行命令、环境、配置和 sudo 顺序正确。首屏显示到运行设置标题。基础内卡 y119–272 一致。脚本和端口卡片在 AppKit 比原版低约 2 点，端口输入下线 y728 对原版 y726，横向起止相同。
- 预设组原版约 518 点，AppKit 约 482 点。两种语言均短 36 点。ProjectEditor.tsx 的 Tab 水平内边距为 8 点，每侧加 3 点可补齐 6 项宽度。最后的 sudo 卡原版约 72 点，当前约 88 点。CheckLine 默认 mt-4 在独立卡里额外占 16 点，宜只在独立布局去掉。运行命令原版为 readonly，AppKit 将非 Custom 文本框设置为 disabled 后受 opacity-50 影响，文字变浅，需复核能否选择复制。
- en-edit、en-lower 捕获的是尚未保存的添加抽屉。中文才是重开后的真实编辑。原版下半屏填入 Specify，当前两张下半屏为 None，缺少对应变量框会改变滚动起点。建议补英文保存后编辑、双语 Specify 和相同配置行。本次 AppKit 案例没有执行 sudo。

## 验收范围

现有 swc-appkit2.log 与脚本覆盖添加、切换 Hyperf 后隐藏脚本、切回 Native、保存、官方 5.1.8 实际 HTTP 响应和变量、停止、中文重开、再次运行停止及取消编辑。主界面与抽屉层级有证据支持。预设宽度、独立 sudo 间距、只读命令样式和未配对业务状态需复核。
# SWC 项目行为独立复审

原版 c39c72d，Rust 工作树基于 59ed1ab。只读源码与已有日志，未运行应用、构建或测试。结论为部分修复，以下尚需处理。

1. 高优先级，项目文件错误扩大到整个模块。crates/modules/interpreters/src/lib.rs:207 在 InterpreterModule::new 直接调用 swoole_project::migrate(&owner.path)?。损坏的 projects.json、读取失败或写回版本冲突都会阻断包括扫描和静态版本列表在内的无关功能。建议在首次读取项目时走专属准备逻辑，让列表、启动、终端和组启动共享该逻辑。失败只报给项目调用链且可重试，禁止用空列表覆盖原文件。
2. 中优先级，选择结果仍可丢失。src/components/LanguageProjects/ProjectEditor.tsx:107–140 两个异步 chooser 用 draft() === before 判断有效性。目录失焦触发 inspect 后立即打开选择器，探测先返回并赋值新对象，选择器成功返回后被静默丢弃。busy() 不包含 pending。应校验目标字段与所属目录或目标行身份，把结果合并到最新草稿并保留探测新增项。现有 inspect 序号、保存等待、合并无关编辑与取消旧请求解决了相反的返回顺序。
3. 低优先级，swoole_project.rs:129 的 projectPort.as_u64() 将 3456.0 当作缺省值，生成 3000，而共享项目解析可接受整数值浮点数。建议复用共享端口解析语义，覆盖 native 与 Octane。

## 已修复行为

- 对照原版 LanguageProjects/Project.ts:114–149、234–257，现有 swoole_project.rs:78–181 支持在首次渲染前恢复旧预设、脚本与过时命令，按原版规则推断缺失预设，保留 Custom 及未知字段，使用修订号写回。正常文件无需先打开编辑器。
- 对照原版 ProjectItem.ts:276、ServiceStart.ts:315 和 MacTerminal.ts:34，ProjectRow.tsx 将 Swoole 提权项目送至可见终端。run/terminal.rs 校验注册项目、修订及运行时，用 sudo 和 zsh 启动，后台仍拒绝交互提权。界面以 presets 判定支持，目前仅 Swoole 使用，后续若扩展其他预设应显式区分能力。
- 对照 fork/module/LanguageProject/index.ts:119–149，variables::for_runtime 先取项目显式环境，再由 Swoole 专属 project_defaults 从已核验 bin 同目录补充 php.ini 和 cacert.pem 对应的 PHPRC、SSL_CERT_FILE、CURL_CA_BUNDLE。显式非空值优先，终端与后台共用该路径。未发现 Java、Go 原后台配置被移除。

## 证据范围

临时目录同本报告。swc-reviewed2.log 7 项通过，覆盖行级迁移幂等与自定义保留等。swc-presets2.log 2 项通过。swc-runner.log 6 项通过，sudo 只检查脚本和后台拒绝，未证明真实提权交互。swc-appkit2.log 显示 HTTP、运行时环境、停止及重开通过。新增旧键和 stale.php 的冷启动场景在 tests/ui/verify-swoole-cli.py 中可见，复核时 swc-appkit3.log 仅有 Node 警告，未据此判定通过。尚未看到文件损坏后独立功能、真实选择回执竞态及显式变量覆盖用例的运行证据。
# Swoole CLI 双语编辑抽屉视觉复核

只读复核 c39c72d 同状态原版 original-*-project-edit.png、original-*-project-edit-lower.png 与 swc-aligned 内两张 *-add-filled.png、两张 *-lower.png，结合 swc-appkit3.log。没有重启应用。英文 1200×800 浅色、中文 900×800 深色，均按 Retina 2× 换算为逻辑点。两张 add-filled 实际标题分别是 Edit 和编辑，已按编辑状态配对。

- 六项预设两种语言均与基准约 518 点相符。抽屉相对 x31–549.5 对新版 x32–549.5，分隔线差至多约 1 点。Native Swoole 选中，PHP 脚本与端口存在。
- 双语均已选 Specify / 指定变量，APP_ENV=development、单行 Swoole CLI 配置、关闭的 sudo 开关俱全。按抽屉 x20 纵向取样，原版环境、配置、sudo 面板 y259–471、537.5–609.5、676–748，新版 y272–484、550.5–622.5、689–761。高度都是 212、72、72，面板之间均隔 66.5。原先 sudo 多出的 16 点已消除。下屏整体下移 13 点，底部留白约 39 对 52 点，可再核对滚动终点。
- 自动命令为 swoole-cli server.php 加当前端口，文字对比度已恢复。源码为 Editor readOnly，未实测选择复制。现为等宽字体，左侧比原版多约 40 点空白，英文浅色框内除第一行文字背景外出现蓝灰色块，原版为均匀面板底色，暗色没有同样明显的色块。配置路径末端当前被截断，原版显示省略号。
- swc-appkit3.log 末尾为 PASS，覆盖 HTTP、环境、停止和重开。原版 6.2.5 fixture 与真实 5.1.8、路径和端口不同。此轮未验证 sudo 执行、受管安装和错误行。

## 最后修订

swoole_project_review 再次审查后确认三处问题均已修正。共享快照在内存恢复行，不在模块激活时读写项目。文件损坏、修复、同一实例重试有独立测试。浮点整数 3456.0 保留。选择结果按目标字段及目录或当前配置行身份合并。两次探测之间仍须做真实系统选择器竞态测试。实际提权未执行。对照复拍后的只读命令改为可选择文字，保留长文本滚动。
