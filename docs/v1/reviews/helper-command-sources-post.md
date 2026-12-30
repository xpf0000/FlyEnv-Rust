# Windows 六类安装来源和帮助程序独立后审

**结论为部分覆盖。** 六类程序都有 Windows 安装发现及调用命令入口的源码。新加的 PHP、PHP-FPM、Gradle 和 Erlang 页面、PHP 内的 Composer、本地 Node 版本页补上了[上一轮后审](helper-windows-commands-post.md)中正式入口的平台过滤缺项。原有路径选择、主机兼容、版本探测和实际 Windows 页面仍影响可用性。没有六类程序从账户正式桌面到系统结果的验收证据，不作一比一通过结论。

## 范围与取样

- 按[独立前审](helper-command-sources-pre.md)的 WCS-01 至 WCS-10 复核 W9 的六个安装来源。原版为 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点及复核时 HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。2026-12-28 北京时间 06:03 起读取。原版组件相对 `src/render/components/`，原版后端模块相对 `src/fork/module/`。新版短路径 application、platform、core 分别指 `crates/` 对应包的 `src/`。
- 已查根目录分支及工作区、实际 diff、未跟踪文件和 `/tmp/flyhelper.start`。后者已列出 Node 的 Versions/Index.tsx、PHP 的 Module.tsx、VersionManager/Combined.tsx 及多份既有 PHP 工作。只对与本包相关的分支和实际调用做归因。另读新加的 `CommandModule.tsx`、`windows_installations.rs`、`discovery/windows.rs`、六个模块的 Windows 实现及命令、授权、测试文件。主实现方在复核期间继续修改，下面区分首次发现、修复和未验。
- 只读源码及已有日志，未运行构建、GUI、系统特权操作。重点是安装行的 PATH、别名、当前版本和直接附带动作。在线包、项目或 FPM 服务未完备时，标出对这些入口的实际影响。工具箱悬浮、独立 CA 管理和 Shell 集成另案。没有查到对 Windows 或 W9 的用户延期授权。

## WCS-01、WCS-03　从安装源到可选择行

1. **业务根兼容仍有差距。** 原版 `main/utils/{RunPath,ServerPath}.ts` 选一个 D，环境覆盖优先，开发、便携、安装版各有默认和旧目录顺序。AppDir、env、alias 在 D 下，BaseDir 为 D/server。新 `platform/paths.rs::data_dir` 仍用 LOCALAPPDATA 下 FlyEnv-Native-PoC，显式 FLYENV_POC_HOME 需绝对路径。Windows 权限块 `is_default_root` 只给默认账户根机器动作。这个隔离保护应保留。新 `discovery/windows.rs` 同时查当前根和 `discovery.rs::legacy_roots` 的 FLYENV_DATA_ROOT、便携两个目录，没有完整的安装版两处旧根查找及单根优先级。独立 Node 只查当前模块 owner 的父目录。旧便携目录里同一个 v21.0.0 可能在通用页可见而在独立页不可见。旧 alias 及 localForage 目录记录也未见自动导入。只读兼容发现不能推导旧目录写入授权。
2. **搜索与失效。** 原 `fork/util/Version.ts:354–498` 先自选目录再 where.exe 的真实父目录，各深一层，最后 AppDir 两层。新共用搜索在每层顺序取自身、bin、sbin 命中的首个文件，命中停止下钻，按真实文件去重，保留同版不同根。自选根、共享 Windows 环境里给定文件名的绝对路径命中、各个 app 根依次进入。文件型和 bat 入口不拼 .exe，未使用外部包管理器或在线搜索。按剩余深度复用缓存，浅查后仍可深查，区别于原版只看访问过的真实目录。没有执行 where.exe，进程当前目录和非绝对 PATH 不在直接命中集。
3. **根与归属。** 原 `fork/Fn.ts:406–420` 向上找最近的精确 bin 或 sbin 段。新 `discovery/windows.rs::collect` 只看直接父目录，忽略大小写。若自选命中 `C:/pkg/bin/nested/node.exe`，原根为 pkg，新根为 nested，优先目录、链接目标和移除边界都会不同。普通标准布局没有这项差异。首个直接命中对应 inPath，其余命中对应 inEnvironment。显式命令查询到达后再应用 HKLM 目录判断，不混同首选、系统成员和应用管理状态。
4. **列表与失败保护。** `ServiceManager/Installations.ts` 从每模块 Preferences 读目录和备注，经 `ModuleClient.scanReport` 发 application.installed。目录变更只保存搜索配置、排队刷新。原 `ServiceManager/customPath.vue` 的隐藏目录选择、创建和取消结果未见平台实测。新版 `ModuleInstalledItem.ts` 同轮合并，变更后可排一次新扫描，过期结果不覆盖新代次，错误行与旧安装快照不能直接选作有效行。Rust 按扫描预算、取消和已验证的版本缓存操作，保留失败项的诊断。原先的 60 秒列表处理与 where 超时不能等同新版 `platform/scan.rs` 30 秒总预算及更短的程序探测期限。非 PHP 原版有默认失效时选首个可用行的逻辑。这里调用的 installationTable 未启用 selectFirst，缺少对原首选回退的证明。选默认版本本身不应写机器 PATH。
5. **二次核验。** `application/installed.rs::command_item` 需要 Ready、模块修订对应、精确行、规范根、根下真实程序和扫描时登记的身份，独立 CLI 另核。Windows 指纹含文件大小、修改时间、卷序列与文件索引。提交前重新取行，核对同一组扫描身份。指定 PHP 另核解释器行。请求不能只凭文件名、显示版本、失败行或任意 CLI 发起机器变更。此限制来自起点对命令和文件的保护，保留后对原未识别版本、目录别名及跳转路径有兼容影响。

## WCS-02、WCS-04　页面、程序及逆向检查

`src/app/Composition.ts` 装配模块，AppModules 按 Windows 过滤，`src/core/Module/LazyService.ts` 只在选入后创建运行时。新增 `src/components/ServiceManager/CommandModule.tsx` 给安装专用入口声明 Windows、installations，关闭 service、tray 和组控。Rust `application/composition.rs` 单独注册四个 `core/windows_installations.rs::Commands<S>`，各有扫描及版本偏好。Node 与 Java 沿用其原有模块。此处是源码可达性判断，仍需真实导航和模块初始化结果。

| 原版来源 | 新版触发路径、核对与限制 |
| --- | --- |
| WCS-02a、WCS-02b、WCS-04a　PHP / PHP-FPM | `PHP/Index.vue`、`PHPFPM/Index.vue` → `PHP/List.vue` 共用 php。新版 `src/modules/PHP/Module.tsx` Windows 分支生成两个入口，共用一个延迟加载实例与 php 选行。附页只在主入口展示。原 `Php.win/index.ts:619` 与 `crates/modules/php/src/windows.rs` 均找 php-cgi.exe，-n -v 才是行探针。仅有 php.exe 不构成行。新代码另读同目录规范 php.exe 的指纹，作为扁平字段 phpBin 和别名 CLI。只有 CGI 可以显示有效行，设置 CLI 别名仍会失败。不能改用 CGI 充当命令。 |
| WCS-02c、WCS-04b　Composer | 原 `PHP/Index.vue` 第四页嵌 `VersionManager/all.vue`。新 PHP 注入 createComposerTab，`src/modules/Composer/Module.tsx` → `VersionManager/Combined.tsx` 的 Local 表传入 PHP 解释器列表。专用 Source 查 composer.phar，`phar.rs` 分块跨边界读取常量，不执行 phar、不要求先装 PHP。保留起点版本段长度限制和取消检查。Windows 显式关闭静态源，因此没有原本的静态页和按已保存来源恢复路径。页签顺序和完整页面仍有差别。 |
| WCS-02a、WCS-04c　Gradle | 原 `Gradle/Index.vue` 首个服务页。新 Gradle/Module 先在 Windows 返回安装表，未创建 SDKMAN 页。专用来源按 `Gradle/index.ts:63` 取 gradle.bat，排除含 gradle-completion 的安装目录后才执行 --version，数字版本可带后缀。测试覆盖排除，未启动真实脚本。 |
| WCS-02a、WCS-04d　Erlang | 原 `Erlang/Index.vue` 第二页，现 Windows 直接安装表。新 `crates/modules/interpreters/src/windows.rs` 对照 `Erlang/index.ts:53–79` 取 erl.exe 上两层目录名，去掉首个 erlang-，保留非空文字，不执行 erl 或 epmd。带文字目录的降序与原按段取整数未必相同。未提供原 Windows 静态页。 |
| WCS-02a、WCS-04e　Java | 新 `src/modules/Java/Module.tsx` → `LanguageProjects/Module.tsx` 的 service 页，Windows 附页跳过 SDKMAN。后端改用专用 Windows 查找 java.exe，沿用 `platform/java.rs` 要求 bin 布局、识别 Java/OpenJDK 输出并保留完整发布号。原 `Java/index.ts:86` 接受更多供应商文本且下划线终止，1.8.0_382 显示 1.8.0。新显示保留 _382，其他供应商或无 bin 层可成错误行。指定本程序 JAVA_HOME、移除 JAVA_TOOL_OPTIONS、JDK_JAVA_OPTIONS、_JAVA_OPTIONS 属原有程序保护，不宜为匹配显示撤掉。 |
| WCS-02a、WCS-02d、WCS-04f　Node | 同样由语言模块 service 页取通用行，`crates/modules/node/src/lib.rs` 用共同发现器直接找 node.exe，-v 不追加外部管理器。原 `Node.win/index.ts:538` 可取 v 后数字及任意尾文。新版起点解析器保留整行前缀 v 与连字符截断要求。对 v21.0.0 后带普通空格说明的输出可能丢行。独立 FlyEnv 版本页见下。 |

**探针进程的缺口。** 原 `fork/util/Version.ts:105–148` 结合 `shared/child-process.ts:14–15,132–148`，在程序父目录使用 EnvSync.sync 的环境、隐藏控制台，依 stdout、stderr 顺序解析。06:06 所见新发现器只用刷新快照枚举候选。Gradle 和 PHP 探针没有指定父目录，只按 stdout 判断版本。Java 已设 JAVA_HOME 与移除注入参数，Node 的 version_output 已设父目录。四个进程均未核到统一隐藏和刷新后启动环境。切换 Java 后再探测依赖 JAVA_HOME 的 Gradle 是直接反例。避免把新的环境合并放在 Java 的清除步骤之后。已反馈，后续处理见下文。

**06:09 复查。** 新 `platform/discovery/windows.rs::probe` 已统一设置 cwd、共享快照及 CREATE_NO_WINDOW。Gradle、PHP 和通用 Node 通过 version_output 按 stdout 后 stderr 合并。独立 Node 的当前探针仍按原版取 stdout。Java 在共用 probe 后再覆盖 JAVA_HOME 并清除三种注入选项。此处同时影响调用 `platform/java.rs::probe` 的 Windows 项目版本校验。原供应商和版本识别、优先检查 stderr 的差异仍在。probe96 只证实命令路径、cwd、人工输出拼接和部分模块逻辑，尚未在 Windows 证实实际子进程标记、环境及缓存刷新效果。

### UI 逐项逆查

- 原 `ServiceManager/base.vue:27–64` 的版本和路径蓝色依据 isInAppEnv，`VersionManager/local/setup.ts:73–79` 的 Composer 依据系统目录，`PHP/List.vue:28–60` 没有这两个高亮。初查新 CommandModule 错把 PHP、Gradle 和 Erlang 的普通安装表设为 inherited，且文本版本可触发 `selectVersion → Preferences.saveChecked`。06:09 已见通用表回到 managed，versionLabelOnly 禁止版本点击，Composer 保留系统目录，PHP-FPM 次入口无备注且明确关闭高亮。Node 和 Java 的普通表沿用起点已有版本点击保存行为。单独重核时要分开已保存首选、系统已有目录、应用选中的目录和命令首先解析的文件。
- 基本表的版本 140、备注 140、环境 100、别名 120、操作 100 以及右侧刷新、目录选择和错误行均可在 `ServiceManager/Index.tsx` 找到。别名按 bin 逗号拼接。已管、仅系统、悬停和单行忙态在 `CommandMenu.tsx::PathButton`，17px 图标。更多按钮为 22px，悬浮呈现左上对齐的弹层并触发 loadCommands，PATH 项按原文保持“添加”，别名先关菜单再开列表。未传 rowActions 时直接按更多按钮走共享详情，不能以悬浮测试说明按键与原版一致。Composer 嵌入表的 200、150 列和环境、别名列受 wide 条件影响，窄屏仍需实测。
- **结构仍不等同完整模块。** PHP-FPM 只复用安装行，缺原服务列。PHP 主入口未包含原 VersionActions 全套插槽，Windows 删除版本项未见接入。Erlang、PHP 与 Composer 的相邻页签及顺序缩减。Node 独立页 Windows 只有本地数据，卸载按钮对无 removalIdentity 的行禁用。本篇只核命令触发，不把未迁移的服务、项目、版本安装器和删除逻辑判为通过，也不为补齐外观扩大文件权限。

## WCS-05、WCS-08　从环境列和别名回查机器动作

1. **读与点击。** 原 `ServiceManager/EXT/store.ts` 与新 `Commands.ts`、`WindowsPath.ts` 都将展示与移除分开。系统成员按命令父目录，应用管理可核程序、安装根、命令父目录和 bin、sbin，点击只按实际 bin 或根决定是否移除。仅黄勾点击仍为添加。新版比较统一大小写、路径分隔及扩展长度前缀，原点击使用原字符串。原 PHP 缺 phpBin 时回退安装根下 bin/php，新系统成员回退 CGI 父目录，可能改变只装 CGI 的黄色提示。普通 PATH 查询只列绝对且可解析目录，写入算法保留未归属原段、变量、重复及空段。这两个语义不能互换。
2. **写前与授权。** 点击经 `CommandStore.change`、`windowsPrivilege.command` 到 `application/command_env/windows.rs`，同 bin 防重，异 bin 串行。环境更新先核选择及记录修订，再由普通用户创建 env，移除确认的旧链接，核两卷 NTFS 才准备 junction，失败或不支持的卷按适用条件走实际根。准备先于用户选择，取消可能留下已改变的链接、Composer 文件或别名脚本。原 `Tool.win/path.ts`、`Tool.win/alias.ts` 也把本地文件准备放在机器提交之前。不能声称取消一定没有磁盘变化。新版不会用任意提权删除绕过本地拒绝。
3. **谁能执行。** `windows_privilege/coordinator/commands.rs` 已提升时走 Local，已有确认方法时按原选择使用 UAC 或 Helper。首次选择保留已准备操作、说明、ID 和修订。只有选择完成、修订相符且 ID 匹配才可取一次计划。恢复不会从 UI 接收任意目标、环境键或命令。提交重读修订、程序及解释器身份、链接或脚本状态。独立 UAC 不要求先安装 Helper。原生窗口取消、安装失败、方法切换、已提交后丢回执和恢复超时仍缺平台结果。没有依据给发现器、版本探针或 ini 写入增设特权。
4. **WCS-05a、WCS-05b　PATH、HOME 和伴随文件。** `windows/path.rs`、`priority.rs`、`windows_helper` 分工。添加时核期望联接，按模块排序，取在盘的 bin、sbin、满足条件的 Python Scripts 和根，物理回退也参与排序。只移除有归属证据的旧条目再优先加入，删除单模块不重排其余优先项。Java、Gradle、Erlang 启用才随路径写相应 HOME，移除不清 HOME。仅 Erlang 以调用者权限直接尽力设置 LongPathsEnabled，未新增二次提升。Composer 依次补缺失的 composer.bat 和 composer，保留已有内容，优先 COMPOSER_HOME 再 APPDATA 的 vendor bin 表达式。没有目录存在前置条件。仅明确首次 system_path_changed 可重读并重建一次，其他错误不回放。待核真实卷、普通目录、链接替换、前一次已提交和第二次冲突。
5. **别名与解释器。** 原 `ServiceManager/EXT/{alias,aliasEdit}.vue` 对应 `AliasDialogs.tsx`、`AliasInterpreter.tsx`。复制、定位、编辑、删除确认、只读提交和失败留窗有实现。Composer 默认直接引用 phar，选 PHP 才把另一个已扫描行的 php.exe 放在 phar 前。候选按 CLI 路径区分同版，提交回查命令和版本并传安装行 bin，原有绑定丢失时不自动改为系统 PHP。PHP 普通别名也通过独立 CLI 身份核验。没有 CLI 的提示候选可能在提交时被拒绝。
6. **本地副作用及保护。** `windows/aliases.rs` 建立八位 ID，生成带引号、65001 代码页和参数透传的 .bat，保留百分号转义及禁用延迟展开。原列表显示无后缀，新显示实际 .bat 路径。Rust 沿用全局同名保护、脚本内容核对、受控名称及目录，Windows 再校验保留设备名，拒绝篡改和跳转。原版同 bin 名称判重、删除吞错、无匹配 id 回插及覆盖行为不能用于放宽保护。包括删除在内先提交 FLYENV_ALIAS，立即清环境缓存，再将 %FLYENV_ALIAS% 放入 PATH，顺序已满足可跳过 PATH 写入。成功后清理缺失目标与解释器的受管项并写索引。单变量已写而后续失败仍需通知，不能把本地索引未更新等同系统未写。
7. **刷新与重试。** 初查上一轮问题时，后端已能在 HKLM 读取失败时返回别名、应用目标和 refreshError。前端允许查看和复制，PATH 写入禁用。首轮实现只在读取失败时解除冷却，写入成功但刷新失败仍被 change 设置 60 秒冷却。反馈后 `CommandEnvironment.ts::publish` 统一发布读写回执，保留旧 inherited 与最新 revision、别名和应用选中，标记 unavailable，立即允许只读重试。20 秒超时、旧请求迟到、失败不覆盖新代次及正常成功冷却仍在。
8. **终态。** 明确提交先清环境和发现缓存，PHP 再做附带动作，记选中或移除，再读回目录。刷新失败按已保存提示，不触发成功分支的工具箱刷新。正常路径写入经监听器通知环境表、提示成功，不等待独立刷新。业务返回时异步通知变更，不阻塞前端。该通知由 Drop 在桥回执送达前发起，顺序与原 resolve 后安排通知有细微差异。回读错误的保护不能覆盖本地元数据损坏、真实注册表长时间无响应和授权结果未知，仍需按阶段测证。

## WCS-06　Node 双入口

- 原 `Nodejs/List.vue`、`default/index.vue`、`default/setup.ts:33–100`、`Node.win/index.ts:210–245,344–410`。新 `src/modules/Nodejs/Module.tsx` Windows 的 additional 已返回 versionsTab。Windows enter 只取本地和命令状态，不加载 fnm/nvm，不查询远端。通过 `ModuleClient.specific` 走 node.ext.localVersions，复用已有 Wire.ts 和 contract.json，Rust 只新增无参数读取。无外部管理器控制或提权子进程。
- `crates/modules/node/src/windows.rs` 只查 app/nodejs 直接 v 前缀子项中的 node.exe，去首 v、trim、按版本降序。目录缺失为空。在 env/node/node.exe 存在时对真实程序运行 -v，并以返回版本匹配本地行。初查新版先看普通表保存目录，导致非 NTFS、无 env/node 时也显示勾选。06:05 已改 Windows 的 `Versions.current` 仅取 legacyCurrent，管理标记与独立页显示分开。当前探针坏掉导致请求失败、不同目录外部同版返回和重开页面仍待核。
- 版本单元可复制。原 `Nodejs/default/index.vue:23,60–61` 引入 `render/util/path-browserify.ts` 直接转出的 pathe.join。查原版安装依赖 `pathe/dist/shared/pathe.M-eThtNZ.mjs:13–17,26,31,56–75` 可知会统一为正斜杠并将盘符大写。初版 Copy.ts 与测试都写成反斜杠。反馈后的文案示例为 `export PATH="C:/FlyEnv/app/nodejs/21.0.0/bin:$PATH"`，仍保留原文不带 v 的版本段。真实切换定位 v21.0.0 下的 node.exe，未向 Helper 发送这串复制文本。
- Windows 显示单个 FlyEnv 选项，表头及行高 59。已选勾也能点击，其他行悬停显示。全局 switching 和行忙态防重复。手动切换先重取通用安装列表并核有效 bin，再取命令状态，调用 `togglePath("node",bin,root)`，成功再 readLocal，finally 清忙态。原版传合成 bin/node 和版本根，新版受扫描身份保护。未出现在新一轮通用扫描或脚本已换的行不能借本地版本字符串通过。原 reFetch 发起即退出，现等待读取结束，忙态时长有差异。
- **未闭合的联动。** 原安装成功且 env/node 不存在会执行 setEnv 后的同一切换，再刷通用安装表。Windows 当前不提供安装器，本地 removalIdentity 均为空，`synchronize` 中的自动分支没有实际 Windows 触发结果。完整安装器不在此工作包，安装后的 PATH 触发仍未验。卸载没有自动写入依据。

## WCS-07　PHP 写后初始化

原 `Tool.win/path.ts:556–579` 在明确成功后尽力调 `Php.win/index.ts:135–238`。新版 `Prepared::commit` 仅在启用成功后调用 provider.path_committed。普通用户执行，模块隔离锁串行。06:04 之后源码已有 tracing::warn 记录失败码，修正上一轮无诊断的问题。失败继续刷新与通知，不从头再写 PATH。

已有 php.ini 直接返回。否则先选 development，再 production。检查模板和目录身份，替换首个 extension_dir 注释，照原次序仅追加实际存在的白名单 DLL，唯 xdebug 用 zend_extension。设置 CA 引用、六个参数，主文件先落盘，再写默认副本。保留分号注释，替换活动行与井号前缀，缺项插到 [PHP] 后。若副本发布失败，已写入的 ini 保留。测试覆盖部分 DLL、注释、缺项及已有主文件，不证明每个模板、重复键或写入拒绝都与原版一致。

原共用 D/server/CA/cacert.pem，现复用模块托管的 php/CA/cacert.pem。起点 `crates/modules/php/src/document.rs:182` 及 `crates/application/tests/wire/php.rs:75` 有对应文件边界和断言。用户已有公共文件可能不会被复用。保留现有私有文件约束，不为复刻写后动作突破隔离。这里没有系统根证书导入、联网下载和受保护写入。

## WCS-09、10　证据和结论边界

下表为独立复读的 `/tmp/flyhelper-` 日志及测试源码。日志属于各次取样，不能将早期结果回填给后来修改的程序。

| 证据 | 能证明的范围 |
| --- | --- |
| `rows80.log`、`discovery79.log` | 前者四个模块共 5 项通过，含 Composer 读取与取消、Gradle 排除、Erlang 目录名、PHP 解析及临时 ini 文件。后者平台 5 项含缓存、回退、卷、联接记录与四种字面文件名、目录去重。占位文件没有被作为真实 Windows 程序执行。 |
| `cmd78.log` | 应用层 16 项通过，含冲突只重建一次、路径优先和归属、别名文件和替换拒绝、首次说明、单次票据与其他权限协调。不能覆盖真实六行整个提交和系统回执。 |
| `controller82.log`、`after91-red.log`、`after91.log` | 最初 2 组含读失败后别名与立即重读。新增写后反例的旧结果是空目录数组，预期保留 second。统一发布后 3 组通过，确认保留已提交 revision、managed 和旧目录，立即重读无重复写入。未模拟真实进程间长时间阻塞。 |
| `alias82.log` | NSH 8 项通过，涵盖失败留窗、删除确认、Escape、中文暗色、同版 PHP 路径、丢失 CLI、键盘锁定。用共享别名组件及样本行，未证实 Windows Composer 自动发现真实 PHP 或脚本运行。 |
| `nsh89.log`、`nsh90.log`、`wincmd86.log`、`wincmd90.log` | 89 号检查曾在 WindowsCommandProbe.tsx:16 报 TS2352，当前探针已改为构造 TerminalSessions。90 号有检查和构建完成记录，同批后续窗口测试通过。86 和 90 各一项，用模拟 Windows 平台核四个模块的声明，再用单独构造的 PHP 行核 PATH 禁用、别名可开和复制。没有经过四个正式模块的初始化与真实扫描。 |
| `node88.log`、`node89.log`、`wincmd92.log` | Node 本地逻辑 1 项使用临时目录及探测替身。89 号 5 组及 92 号 2 项当时通过，但二者都沿用错误的反斜杠预期。92 的本地绑定由 WindowsNodeProbe 替换 enter 和设置 signal，能观察非 NTFS 记录、当前标记及隐藏 fnm/nvm，未实际点击写入后重新扫描。 |
| `copy93-red.log`、`copy93.log`、`wincmd93.log` | 更正原版预期后先出现两种分隔符不相等的失败，修订后 5 组及 2 项通过，覆盖复制与真实选行路径的区别。无法由该窗口测试推出 Windows 注册表或正式桌面结果。 |
| `probe96.log`、`wincross89.log`、`wincross97.log`、`wincross98.log` | probe96 共有 5 项，含新增 cwd 和两路输出构造，没有真实 Java 发行版。三份交叉检查日志分别显示 dev profile 用时 23.84 秒、1 分 26 秒及 20.88 秒完成，保留警告。日志未完整展示每个命令参数，不能当作目标机器运行证据。 |

**历史保护抽查。** 对前审列出的外部 Node 管理器隔离、普通目录与失效链接、路径原串、版本和文件缓存、冲突及受管文件边界，以上可验证部分源代码和反例。原版历史 Windows 专项、既有 macOS 测试以及共享假数据均不能单独关闭 Windows 门禁。未见这六个入口从同一主题、语言、尺寸及数据开始的原版与新版全窗口对照，不能证明字号、等待、排序、焦点、键鼠、中文输入及跨页重开一比一。

**下次可复现核验。** 在可回滚的 Windows 账户正式包上，同一组数据分别通过通用表、PHP-FPM、Composer 本地及 Node FlyEnv 进入。先放同版双根、只装 CGI、失效 CLI、损坏 phar、补全目录、Java 8 下划线版、普通 Erlang 目录、便携旧根和嵌套 bin 根。分别记录真实发现来源、探测进程目录、控制台可见性、版本、可选状态和 PATH 提示。再核当前勾第二次点击、切换时刷新列表、选择等待中换程序、UAC 取消、Helper 故障、机器原串冲突两次、写成功后读失败、丢失回执、非 NTFS 保存和重开。保留前后机器与用户值、链接目标、别名脚本和索引、PHP ini 与默认副本、无关文件、新终端环境及每步真实调用次数。只在具备实际写入授权的正式账户环境做系统测试，不绕过显式隔离。

**仍开放。** 单根与旧数据兼容、特殊安装根判定、Java 等版本识别与首选状态差异、独立 Node 安装成功后的 PATH 联动、受保护删除及旧文件恢复、页面结构差异、最终权限往返与实际桌面视觉验收。此前反馈的读写重试、当前勾、复制文案、正文高亮、版本点击额外保存、PHP 写后诊断、探针启动环境已有对应修订，核验强度以本表为准。
