# 帮助程序独立后审 · Windows 安装行 PATH、别名和环境刷新

**结论为部分实现，仍有正式入口和失败分支未闭合。** 通用安装表、授权选择、机器环境执行器、受控批处理和新终端的主要代码链已经存在。05:44 复读已见首次授权说明、非 NTFS 保存后显示及读取次序的修订。05:47 已见 PHP、Composer、Gradle、Erlang 的安装扫描注册及 PHP 初始化。四者的页面和 Node 独立版本页仍需单独核实，不能据此算作 Windows 已覆盖。列表查询失败还可能牵连查看既有别名。未执行 Windows 实机验收。

## 复核边界

- 原版固定 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。新版 HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，本轮复读时主分支领先 45 个提交。依据[关联入口前审](helper-integrations-pre.md)第四节、历史回归及[工具箱与权限动作复核](helper-windows-actions-post.md)，从原版调用者和新版正式导航双向查验。工具箱手动编辑只查与安装行同步的边界，CA、项目 Shell 集成和工具箱悬浮样式不在本篇范围。
- 比对根目录 `git status --short --branch`、`git diff`、`/tmp/flyhelper.start` 与未跟踪源码。起点已包含 terminal 的 command.rs、Nodejs/Versions/Index.tsx 和多处 VersionManager 改动。这里只把明确的 Windows 分支和调用关系归于本次，不把这些文件的整份 diff 计入。另读新增的 `crates/application/src/command_env/`、`windows_privilege/coordinator/commands.rs`、`crates/platform/src/windows_{environment,link,helper,outcome}`、PowerShell、`src/components/ServiceManager/WindowsPath.ts` 及测试。已与主实现方交换差异。本轮独立查代码和现成证据，未另启构建、GUI、真实系统操作或特权任务。
- 下文原版路径相对其 `src/`。新版短路径 `command_env`、`windows_privilege`、`installed.rs` 和 `composition.rs` 均在 `crates/application/src/`。平台层在 `crates/platform/src/`。时间为北京时间 2026-12-28。Windows 过滤范围是本次核实到的起点约束，未发现用户明确延期。

## 1　从真实入口判断可达性

原版 `render/components/ServiceManager/{base,index}.vue`、`EXT/index.vue`、`VersionManager/local/index.vue`、`PHP/List.vue` 由真实安装项进入 PATH 和别名。新版 `src/core/AppModules.ts` 先按 platforms 过滤，页面还要有实际的 provider、Rust 模块注册、已通过扫描的行和对应能力。仅能实例化控制器、合成一行测试数据或见到某个 HOME 分支均不构成正式入口证据。

| 原版业务 | 新版核实到的链和边界 |
| --- | --- |
| 通用语言安装表，例如 Node 和 Java | `src/app/Composition.ts` 注册两者，`src/components/LanguageProjects/Module.tsx` 提供 service 页并触发扫描。`ServiceManager/Installations.ts::bindings` 提供 moduleId、environment、aliases，Index.tsx 载入命令状态、显示 PathButton 和 CommandMenu。Rust `composition.rs` 注册 node 与 java。`crates/modules/node/src/lib.rs` 调 discover，`crates/modules/java/src/lib.rs` 调 discover_with_layout，平台发现器对二进制名追加 Windows EXE_SUFFIX。可从合规目录发现 node.exe、bin 下 java.exe 并登记版本指纹。Java 还要求 bin 的父目录符合 JDK 布局。源码链可达，未见在 Windows 真实选中、写入、重启读取的结果。 |
| Node 独立 FlyEnv 版本页 | 原 `render/components/Nodejs/List.vue:8–9` 在 Windows 隐藏 fnm、nvm。`default/setup.ts:58–76` 按所选版本目录和 node 标志调用 updatePath，成功 reFetch，最后解除行和全局忙碌。新版 `src/modules/Nodejs/Module.tsx:30–37` 唯一构造 versionsTab 的 additional 限 macOS，`crates/modules/node/src/lib.rs:12` 的 versions 和 `versions.rs::localVersions` 同受限。Versions/State.ts 新增的 Windows 绑定判断不会经此页运行。若仅放开入口，Index.tsx 的分段仍列 fnm 和 nvm，switchTo 手动路径未传版本根且未见成功后重读本地版本。通用行不能替代该页。 |
| PHP 及 PHP 别名 | 原 `fork/module/Php.win/index.ts:619` 发现 php-cgi.exe，`Tool.win/alias.ts` 转同目录 php.exe。起点 PHP provider 在 unix 注册，用 FPM 及 bin/php 系列布局。新增 `crates/modules/php/src/windows.rs` 取 CGI，探测 -n -v，另核同目录 php.exe 的规范路径和指纹作为 CLI。未匹配时不把 CGI 当 CLI。05:47 抽查 `src/modules/PHP/Module.tsx:71` 仍受平台限制，未核到新 Windows 正式行。 |
| Composer 自动启动文件及指定 PHP | 原 `fork/module/Composer/index.ts:125` 发现 composer.phar。Rust 起点只为 macOS 注册。新增 `crates/modules/composer/src/windows.rs` 从 PHAR 读取版本，无需为扫描先选 PHP，别名解释器为 php。05:47 的 `src/app/Composition.ts:180–181` 只在 macOS 注入 createComposerTab。选择框及 .phar 脚本夹具仍缺 Windows 正式界面双方安装项证据。 |
| Gradle 和 Erlang | 原 `fork/module/Gradle/index.ts:63` 为 gradle.bat，原 `fork/module/Erlang/index.ts:53` 为 erl.exe。两者原受 macOS 注册限制。新增 `crates/modules/{gradle,interpreters}/src/windows.rs` 分别按上述文件名取启动脚本及程序，排除 gradle-completion 后探测 --version，Erlang 取 bin 上一级目录名去第一个 erlang-。05:47 抽查两者原 `src/modules/*/Module.tsx` 平台过滤仍在，GRADLE_HOME、ERLANG_HOME 与 LongPathsEnabled 可核到执行代码，未核到对应 Windows 真实点击。 |

**安装行单独接入。** 原 `fork/util/Version.ts::versionLocalFetch` 对 Windows 的自选目录及 where.exe 命中父目录查一层，AppDir 查两层，按给定文件名及 bin、sbin 搜索。新 `crates/platform/src/discovery/windows.rs` 从共享环境找该名字的绝对 PATH 命中，合并自选根、应用根和兼容根，不再拼 EXE_SUFFIX。与 where.exe 对当前目录及特殊路径的覆盖不一定一致。新 `crates/core/src/windows_installations.rs` 含扫描、版本和配套 CLI、保存偏好、安装行与提交后钩子。05:47 读到 `composition.rs` 的 Windows 块为上述四者注册独立 Commands，每个只声明 installations。现有平台限制源自 Rust 起点，不能由新增后端推定整页已接通，也不应为单个动作放开未迁移的整模块。后续页面提交须另审。

**PHP 写后步骤。** 原 `Tool.win/path.ts:558–572` 在环境写成功后尝试 getIniPath，再刷新。新版 `command_env/windows.rs::Prepared::commit` 已在启用成功后调 path_committed，再记选择。PHP 在普通用户侧保留现有 ini，无 ini 则优先 development 再 production，按已有 DLL、扩展目录和原六项指令初始化，并生成 php.ini.default。未把 ini 写入权限提升给 Helper。失败不回滚已提交 PATH。原版记录失败诊断，新版直接丢弃错误。原 `Php.win/index.ts:195` 使用 BaseDir/CA/cacert.pem，新版取模块托管目录 php/CA/cacert.pem。核对起点 `crates/modules/php/src/document.rs:182` 与 `crates/application/tests/wire/php.rs:75` 已有相同隔离保护和断言。该差异可能影响原目录已有文件复用。本项只核 ini 引用及隔离，不评价其他 CA 业务。

## 2　从点击到可提交操作

### 列表与点击

- 原 `render/components/ServiceManager/EXT/store.ts:77–123,149–293` 分开计算外部 PATH 目录成员、FlyEnv 管理状态、当前点击究竟添加或移除。新版 `ServiceManager/{Commands.ts,WindowsPath.ts,Index.tsx,CommandMenu.tsx}` 区分 inherited、managed 和 selectingWindowsPath。外部目录按命令父目录，PHP 优先 phpBin。管理提示比较程序、安装根、命令父目录、bin 和 sbin。真正移除仅比较 bin 和安装根。Windows 键统一大小写、扩展长度前缀、斜杠和尾分隔符，此处理不会改写注册表原段。原更新判断直接比较原字符串，大小写或卷拼法不同会有行为差异。部分展示调用未传独立 CLI 参数，直接以 bin 推导，独立 CLI 目录不在安装根的情况待核。
- 保留已有 `CommandEnvironment.ts::CommandStore` 的并发加载合并、读取超时 20 秒、成功冷却 60 秒及旧结果失效。与原版同一 bin 忙时不再发起第二次写入。新版还对不同 bin 串行安排写入，原入口是按 bin 维护状态。行按钮选中为主色，已有外部目录为警告色，未设置时悬停或聚焦显示。行菜单和直接点击都传 bin、安装目录及 moduleId。PATH 成员不等同于首选程序 inPath，更不能据此授权启动。
- 原 `fork/module/Tool.win/path.ts::fetchPATH` 逐条确认目录和真实路径，无效单项跳过，整个查询失败不返回伪造成功。新版 `windows.rs::read_paths` 先取共享快照，再直接读 HKLM，过滤绝对目录、解析并按 Windows 身份去重。`windows/path.rs::targets` 合并有效链接目标和 `command-env/flyenv-app-env-dir.json`。原列表的 appPath 收录 env 下可解析的目录，包括普通目录，真正写入的受管根才限定 junction 或 symlink。新版展示也只取链接和保存值，且 read_paths 一开始过滤相对项。普通目录、可解析相对段的显示与原版有差异。不能为匹配显示而扩大删除范围。
- 原别名列表取自已保存配置，fetchPATH 失败本身不禁止别名操作。新版 commandEnvironment 将 HKLM 查询和别名读取装在同一请求中，CommandMenu 的别名按钮在 commands.unavailable 或无状态时禁用。若整表读取失败，连查看、复制既有别名也可能被阻断。此耦合沿用 Rust 命令状态模型，Windows 新接入口仍需处理。失效状态和选择身份校验应保留。

### 桥和身份

1. `Commands.save` 的 Windows 分支跳过 Unix shell 配置确认。经 `application.commandEnvironment` 查询，写入走 setCommandPath 或 changeAlias，返回待选授权时才走 resumeWindowsCommand。新路由注册在 `crates/application/src/lib.rs` 的 Windows 分支。请求结构在 `command_env.rs`，拒绝额外字段，原 ProfileRequest 的 confirmed 字段未充当 Windows 提升授权。恢复请求只含 choiceId。
2. `registry.rs::command_item` 转 `installed.rs::ListCache::command_item`。要求模块实例存在、实际安装 provider 可用、列表 Ready、安装 revision 未变、bin 在列表内、规范化后仍在安装目录、文件和所需 companion 的指纹与扫描匹配。版本缓存 `version_cache.rs::observe_scan` 已在 Windows 开启，文件身份取卷和文件索引并核大小与修改时间。续办用原 scan 的 Arc 和当前选择再次比较。有历史安装表但未经过这次有效扫描的旧行不能直接写入。继承此前选择防护，未见允许前端提供任意命令、解释器或安装根。
3. `windows.rs::windows_commands` 仅读取时不触发 Helper。写入只准默认账户数据根，隔离配置禁止机器写入。持有 command-env 私有目录锁读取已提交状态，比较版本后才准备联接或批处理。提交前再次核对本地记录和目标。目录检查、安装项身份、受保护文件及别名名称限制沿用 Rust 保护。原版用 setup.alias 和 localForage 的 flyenv-app-env-dir，新版分别用 windows-aliases.json 和 flyenv-app-env-dir.json。未见直接导入旧配置、保留既有旧 ID 或升级后重开旧别名的实测。扫描到旧脚本名称不能替代完整可编辑配置。

## 3　PATH 更新、移除和冲突

原 `fork/module/Tool.win/path.ts:31–79,154–321,419–580`、`fork/util/PATH.win.ts:147–219,270–327`。历史 `661dcea7` 的优先级、`55e9a1d1` 的原值保护、`6fe1e4df` 的单项坏路径隔离和 `3d6e937f` 的原值参数回归分别对应下列约束。

| 原版要求 | 新版路径和判定 |
| --- | --- |
| 先做用户侧准备，再进行机器授权 | `command_env/windows/path.rs::PathPlan::prepare` 从 manifest 取标志，安装根取已扫描行。更新才创建 env，先记之前链接，找到该标志的旧链接后仅移除链接本身。移除时只保留所选旧根作为清理证据。取消可能留下已准备的联接或已移除的旧联接，与原先准备顺序相符。不能把取消描述为所有本地文件均未改变。 |
| 确认卷能力与目标 | `windows_link.rs` 取盘符，GetVolumeInformationW 查询 NTFS，同盘不重复，远端、未知和非 NTFS 回退实际目录。用固定的挂载点记录创建 junction，不经 shell 拼接，不自动提权。准备后、重建时都枚举并核对目标。应建立而缺失或实际指向其他目录则中止。原用 realpath 核对安装根，新版依赖进入时已核安装目录的规范路径。discovery79 覆盖卷判断和 UTF-16 偏移，未调用真实文件系统控制操作。 |
| 只清理可归属项 | `priority.rs::managed` 先判绝对路径，可同时解析时用实际双方路径，否则按规范化键和目录边界。移除只清选中安装根和对应旧链接。切换涵盖此前和当前全部链接以及本次安装根。普通目录不视为受管链接。无效链接不加入优先项。未见以名称前缀全删用户目录。原版可能通过 removeByRoot 处理拒权，现有本地准备遇到删除拒绝直接失败，未新增任意特权删除路由。 |
| 排序、优先与原值 | `priority.rs::order/priorities/prefer` 先按小写名、再原名，依次检查 bin、sbin、python.exe 与 Scripts 下 pip.exe 同时存在时的 Scripts，最后为根。非 NTFS 仅把当前选中实际根补进优先项。优先项以比较键去重，其余项沿用原始文本、次序和重复次数。原值和空段不按一般目录校验清洗。主路径保存无内容相同就跳过的特例，addPath 才可跳过。 |
| 模块配套 | Composer 从程序父目录按需创建 composer.bat 和 composer，依次考虑 COMPOSER_HOME、APPDATA 的 vendor bin 变量。Java、Gradle、Erlang 在启用时取现有联接或实际安装路径写 HOME，移除不额外清对应 HOME。Erlang 的 LongPathsEnabled 为本进程权限尽力写，不发起单独提升。上述除 Java 外仍需第 1 节正式入口验证。PHP 写成功后的 ini 调用见第 1 节。 |
| 只重做一次明确冲突 | `windows.rs::Prepared::commit` 初次复用已准备的原值，重新检查选择与链接。`priority.rs::rebuild` 仅在首个错误 code 或 message 精确为 system_path_changed 时重读、重建一次，第二次失败返回。取消、不确定、一般错误不重放。只对 addPath 的一致值跳过提交。与手工工具页的冲突后重载不重试分开。 |

**首次授权说明的反例和复测。** 原 `shared/WindowsPrivilegeReason.ts:130–140` 先计算多重集合差异或改序，再加配套变量，最后仅当没有项目时才显示整个 PATH。首读 `windows_privilege/reasons.rs::path_change` 先兜底，`Prepared::reason` 后追加 HOME。若切换的是同名 env/java 联接，最终 PATH 字符串完全未变而携带 JAVA_HOME，原版只显示配套变量，首读实现同时展示整个原 PATH。05:44 已改为 path_and_home 统一排序，在配套变量加入后才判断兜底。cmd78 中的新反例覆盖只含 HOME、改序加 HOME、32 项后省略配套项和无 HOME 的完整值兜底。该项在生成原因层已复核，未实测 Windows 弹窗。

## 4　别名和授权失败

### 从列表到文件

- 原 `render/components/ServiceManager/EXT/{alias.vue,aliasEdit.vue,store.ts}`。新版 `ServiceManager/AliasDialogs.tsx` 保留列表、复制、显示路径、编辑、删除二次确认、忙碌、错误留窗，常规宽度上限 600。名称 trim，空名及与其他 ID 相同的名称拦截。解释器由调用模块提供可选列表，默认 PHP 与指定版本分开。显示目录经 `ext/flyenv-native/src/lib.rs::reveal_alias/reveal_alias_interpreter` 传已登记 ID，Rust 重查文件内容和解释器。未用真实 Windows 画面核过菜单层级、复制反馈、输入法、筛选、弹窗焦点或键鼠路径。
- 新版 `command_env/windows/aliases.rs` 继承 `crates/core/src/command_env/aliases.rs` 的 ASCII 名称、禁止起始点或短横、8 位十六进制 ID、全局忽略大小写去重及内容检查。额外考虑 .bat 后缀长度、Windows 设备名和尾点。原页面只在当前服务下检查重名，实际有同目录覆盖风险。保留较严格的现有文件保护。目录拒绝重解析重定向，生成文件已被外部替换时不会删除或覆盖。此时的明确失败与原来尽力删除有差别。
- 原 `fork/module/Tool.win/alias.ts:17–117` 先处理目录、旧 ID 与旧文件，再写新批处理。新版 Change::prepare 先验证新记录，再移除可证明归属的旧文件，必要时用 create_new 写入。保留原 ID、参数透传、UTF-8 代码页及指定解释器和实际程序两段，禁延迟展开并转义百分号。已准备且内容完全相同的文件允许再次显式操作。未确认时不提交索引。编辑后取消可能出现新文件已在而旧索引仍在，不能据此声明旧命令继续可用。清理失效程序或解释器时仅删除仍归属的文件。现有夹具核脚本文本和临时文件，未运行 cmd.exe 实际透传。

### 授权、部分成功与结束

1. `windows_privilege/coordinator/commands.rs` 中已提升进程走 Local，普通进程有选择时进入共用队列，执行前再读偏好。首次选择保存已准备的操作和预期代次，返回 windowsCommandChoice。授权前不持目录锁。`WindowsController.command` 只接受指定错误码及 tools/setSystemPath 或 tools/setSystemEnv，选择确认后只提交原 ID。取消丢弃待处理项，不能提前取用、重复使用、换代使用。现有前端还串行化命令写。普通选择并不使得设置页的 Repair 变为强制前置。
2. Windows 执行器 `windows_helper.rs` 区分机器 PATH、三种 HOME 和固定 alias 根。Local 复查提升状态，UAC 在认证管道准备后传有界数据，Helper 经现有实例检查和签名 RPC。`windows_helper/{runner,broker,path,health}.ps1` 及 Go 的 `main.go::parseSetSystemPathArgs`、`module/tool.go::SetSystemPath/SetSystemEnv` 限制参数。未暴露前端自选环境键、注册表目标或命令。Path 按未展开原值精确对比，写 ExpandString，再写允许的单个伴随变量和字符串标记 FLYENV_ENV_FLUSH=0。固定 FLYENV_ALIAS 单变量走独立操作。原始 PATH 保留文本特例，不扩展到其他参数。
3. 别名新增、编辑和删除都先核准备文件，成功写 FLYENV_ALIAS 后立即令共享快照失效，再优先插入 `%FLYENV_ALIAS%`。路径完全相同时跳过第二写。实际第二写成功再清缓存。之后才执行 Change::finish 清理和发布记录。若变量已写而下一步失败，Notify 已登记，仍按失败返回，一次通知不把业务改成成功。若第一次授权就取消则只可能有准备副作用。部分提交不会自动回滚或重放。本地索引发布失败和原配置异步保存失败在用户侧的结果不同，需系统反例。
4. `windows_outcome.rs::stamp/verify` 单独标识 aliasDir，同一 PATH 的原值和连接后目标跨三路保留未决保护。PATH 摘要没有额外区分不同 HOME 伴随变量。若同样的主 PATH 附不同配套变量，已有未决请求可能拦住另一动作，需核原版待决规则。明确拒绝、取消、失联和不合格的成功 data 分开处理。不能从签名夹具推断实际 Windows 登录身份、ACL 和 UAC 异账户均通过。

## 5　刷新、持久化和用户可见的失败

1. 原 `Tool.win/path.ts::refreshPathAfterWrite` 与 `ServiceManager/EXT/store.ts:242–291` 在保存成功后才区分刷新成功、刷新失败。新版提交后立即 `windows_environment::invalidate` 并失效发现缓存，随后 remember 或完成别名。重新读取失败时返回 refreshError 及保留的 managed，`WindowsPath.ts::keepPrevious` 用旧 inherited，`Commands.ts` 显示警告。正常 setCommandPath 触发 `onWindowsCommandChange`，`Tools/WindowsEnv/Index.tsx` 监听并重读工具页，不等待该重读完成才报告成功。别名原入口也没有同一个 UI 通知。受测的 keepPrevious 只是控制器函数，不能替代真实提交后的失败回执。
2. **持久化失败的反例和复测。** 新版 `windows/path.rs::remember` 首读时忽略 preferences::write 错误。若无 junction、机器写入已成功、旧的 flyenv-app-env-dir.json 可读但更新失败，随后 read_paths 和 targets 都成功就会用旧文件重建 managed，丢失已计算的 retained。原版 localForage.setItem 失败仍用更新后的内存集合。05:44 复读时 remember 已返回持久化结果，失败后本次响应保留 retained。尚未见注入写失败的系统或整链测试。刷新失败时 prior.managed 仍来自准备前全部链接和保存值，老链接没有对应保存条目时也要核移除结果。须分别验证读失败、写失败、刷新失败以及重开，保留既有其他绑定。
3. 原 `fork/util/PATH.win.ts::createReadSystemPathDirect` 每次读取先尽力 EnvSync.sync，写后清缓存，不主动提前同步。首读发现准备、冲突重读、别名 addPath 直接用 `windows_environment::raw_path`。05:44 复核已统一为 `windows.rs::current_raw`，先取共享快照，再读未展开 HKLM，失败才退 reg.exe，不需要 Helper。别名首次写后失效发生在 addPath 取快照前。未见真实账户中首次写完成后恰有一个旧快照在途的跨层运行结果。
4. 共享快照 `windows_environment.rs::Cache` 合并并发读取，失效后旧读取不能重新发布。平台 `windows_environment/{variables.ps1,native.rs}` 合并 Machine 和 User，对派生 PATH 去空、去重、展开、补前缀。原始注册表值不经该整理。新终端 `crates/terminal/src/command.rs` 中 Shell、UserShell 取共享快照，显式调用方变量随后覆盖，不把快照塞进维护脚本。锁定的 portable-pty 0.9.0 创建命令本身还会读取注册表。目录扫描 `crates/shared/src/directory_batch.rs::SearchPath::read` 仍读进程 PATH，`discovery_env.rs` 清的是包管理器发现缓存。新终端环境、管理页列表、下一次发现的 inPath 与已运行进程应分开验，未据缓存单测推断全部已更新。
5. 原版在 resolve 或 reject 后安排 WindowsEnvironmentBroadcast。新版 Drop 在生成本地结果后、调用者取得桥回执前启动独立通知。通知失败不会重放写入，也不等待广播结束。与原版严格相对时序仍有差异。未见实际 WM_SETTINGCHANGE 次数、监听端看到的值或慢通知的实跑记录。

## 6　证据边界和复验

以下为独立复读的 `/tmp/flyhelper-` 日志及相应测试代码。记录的是相应取样时的程序，后续修改需另核。

| 日志 | 直接证据及限制 |
| --- | --- |
| `cmd73.log` | 应用层 15 项通过。3 项优先与冲突、4 项临时文件别名、1 项命令票据、其余为原因和通用权限协调。防重定向用例为 Unix symlink。没有 Windows 的 PathPlan::prepare、真实 junction、整次 Prepared::commit 或已扫描行到真实写入的结果。 |
| `wincheck73.log` | dev profile 完成，31.70 秒，保留警告。日志未完整打印交叉目标命令，未运行 Windows 应用。 |
| `cmd78.log`、`wincheck78.log` | 05:44 复读时应用层 16 项通过，新增 same_junction_changed_home_never_displays_unrelated_path_entries。交叉检查 dev profile 完成，14.20 秒，有警告。remember 失败保留和 current_raw 次序只核了修改后的源码，未将此日志计为真实系统结果。 |
| `envui68.log` | 4 组通过。末组为 `tests/architecture/windows-env.mjs` 中的安装行、CLI、卷拼法、选择和保留旧列表函数。其余 3 组为手动工具箱编辑。 |
| `wui68.log` | macOS 注入权限运行时的 12 项通过。新增 prepared PATH and alias 用例验证取消和恢复原 ID 的调用序列，未实际创建联接或点击生产安装列表和别名弹窗。 |
| `pstest63.log` | 脚本编译压缩回读、替身注册表、实际 .NET 测试管道、签名、无效回复和维护反例。对照 `tests/parity/verify-helper-windows.ps1` 可见三种 HOME、拒绝非白名单和异常目录、别名固定键及带 JAVA_HOME 的 RPC。40 项准备矩阵并非 40 条安装行路径。无系统注册表、真实 Go 后台和 UAC 交互。 |
| `cache63.log`、`wire67.log` | 平台缓存与回退解析 2 项、工具层 3 项通过。协议脚本匹配 84 个 DTO 或枚举、646 个模块方法，含故意漂移反例。命令为 application 路由，不能据模块方法总数认定续办、选择失败和 Win32 已验。 |
| `discovery79.log` | 平台 5 项通过，含缓存和回退解析 2 项、同盘探测及联接记录构造 2 项、临时目录内 composer.phar、gradle.bat、erl.exe、php-cgi.exe 的字面名发现及目录去重 1 项。夹具写入占位文件，不启动这些程序，未核 Windows 真实版本探测或具体 provider 的授权能力。 |
| `rows80.log`、`wincheck80.log`、`arch80.log` | 四个模块共 5 项通过，包括 PHAR 读取与取消、Gradle 排除、Erlang 目录名、PHP 版本解析与临时目录 ini 初始化及已有文件保留。dev profile 检查 4.22 秒完成，保留警告。生产依赖边界检查通过。未执行真实 CGI、Gradle、Windows 命令提交或界面。 |

复验优先从已注册的 Node 和 Java 安装行做起。使用可回滚 Windows 正式包，对照原版同数据、同尺寸、中英文及主题，记录入口可见性、状态颜色、悬浮、取消、别名留窗、复制与打开位置。对 NTFS 和无链接回退分别核添加、切换、移除、原值冲突一次或连续两次、链接被替换、选择等待期间安装项变化、本地保存失败、刷新失败、一次真实写入后丢失回执。记录机器原值和类型、保护的用户项、别名脚本及索引、确认前后的副作用、通知次数以及新终端看到的值。独立页和被过滤模块按第 1 节逐项走正式路径。没有这些证据前不作功能、逻辑、UI 一比一完成结论。
