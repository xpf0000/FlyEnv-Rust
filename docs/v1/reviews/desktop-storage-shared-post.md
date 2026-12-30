# 首次启动、原目录与浏览器数据独立后审

2026-12-30，独立 reviewer `review_shared`。按[前审](desktop-storage-pre.md)和[行为清单](../migration/desktop-storage.json)分别复核以下三项。未发现阻断其登记范围交付的遗留问题。

| 行为 | 结论 | macOS 证据范围 |
| --- | --- | --- |
| desktop.G01 | APPROVED | OS_VERIFIED，旧目录选择与真实窗口读取 |
| desktop.G02 | APPROVED | FIXTURE_VERIFIED，Electron 合成的两种浏览器存储 |
| desktop.G04 | APPROVED | OS_VERIFIED，同一目录重启，故障与冲突用受控样本核对 |

业务依据为用户要求直接复用旧目录、首次启动自动读取 IndexedDB 和 localStorage，以及 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的实际代码。讨论稿未用作依据。Rust 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加当时工作区。分别对照起始镜像、目录调整前与浏览器转换前的快照、当前源码和[分阶段文件摘要](../evidence/macos/desktop-storage/changes.tsv)。初审时三项登记的 30、8、10 条实现路径逐条匹配，含多项共用的文件。后续调整见下文补充记录。

## desktop.G01 生产目录与配置

从原版 `src/main/index.ts`、`utils/RunPath.ts`、`utils/ServerPath.ts` 和 `core/ConfigManager.ts` 追至 Native 的 `platform/src/paths.rs`、`core/src/user_config.rs`、设置、模块显示和版本偏好。用户配置随浏览器目录，安装与服务目录独立选择。非空 `FLYENV_DATA_ROOT` 只覆盖运行目录。显式隔离的配置不触发正式资料转换。旧路径和偏好不能充当管理权限或已验证的可执行文件。

核对 `desktop_data.rs` 与 46 个目录和站点场景的日志，其中 9 个直接覆盖配置及目录。两代名称共存、只存在一处旧名、全新目录、覆盖和隔离的结果符合原版选择顺序。损坏或链接配置的读写被拒绝，原件未改。设置、引导、侧栏、搜索目录和 Node 工具保存后，未识别字段和未选择的配置保留。

Windows 普通安装读取漫游配置，沿用本机受保护的原生根。便携版独立选根。复核了卷根被误认作安装版的修正，非空相对路径会报错。Linux 默认使用 XDG 配置目录下的 FlyEnv。两者的运行效果仍待目标系统验证。

## desktop.G02 源库、记录和值

从原版 `WindowManager.ts` 正式文件窗口、`Storage.ts`、`LanguageProjects/Project.ts` 和 `InstalledVersionNote.ts` 核对直接对象、异步封装及同步过期时间。读取器只读指定来源，按 CURRENT 和 MANIFEST 恢复有效表和日志，检查校验和、序列与删除标记。旧新来源名各自处理删除，冲突的存活数据库不能任取其一。其他库、对象仓库和网页数据不能成为 FlyEnv 的项目。

核对[合成验证](../evidence/macos/desktop-storage/checks.md)的生成脚本、断言及日志。Electron 39.8.10 生成的日志与压缩表两组各 8 项通过，分别读到 27 条 IndexedDB 和 7 条 localStorage 记录。首轮 24 个集成场景均通过源文件前后快照核对。重点复核以下反例。

- 只有其他数据库时允许读取本地备用项。先占锁后释放时仍重查备用项。目标仓库存在但为空时，不会复活备用项。
- 缺当前写入日志时，较新的空日志不能替代它。截断清单、坏校验和、重定向和超限输入不能完成对应的错误写入。
- 覆盖与删除、带 `data` 属性的直接业务对象、过期边界、压缩和外置值均有独立断言。未支持的值保留在旧库，不能用空列表冒充成功。

## desktop.G04 顺序、恢复与写入保护

`AppContext::open_with_license` 登记工厂后同步执行 `desktop_storage::first_open`，随后才预热环境和启动依赖服务。原生目录租约和源库读取锁均由作用域释放。报告按来源、键及独立子目标记录结果，完成后重开跳过转换。缺失、占用和读失败分开处理。Windows 漫游来源无法读取时，依赖数据的默认文件保持待恢复。

已核对原先遗漏的停止项目和查看 Node 包两个入口。保护现在位于 `LanguageProjects::project_file` 和启动组缺文件初始化处。受控锁与损坏样本中，列表、分组、停止和查看包都未创建空文档。解锁后可恢复。已有原生空列表、部分成功后清空的备注及其他已保存字段不会被重放覆盖。

首次创建采用无覆盖发布。更新 `user.json`、已有目标与进度文件时，`writer.rs`、`user_config.rs` 和 `files/windows.rs` 传递文件身份与内容修订。已核对 Windows 的私有暂存路径，写入字节前创建受限句柄，换名后核验 DACL 和文件 ID。macOS 的同字节换文件反例拒绝了旧修订，正常保存保留换行，再次保存相同内容维持文件身份。Windows 专属权限断言仅编译通过。

对照 `verify-runtime-appdir.py --desktop-storage` 的两次独立窗口会话、[安装列表](../evidence/macos/desktop-storage/bun-note.png)和[项目列表](../evidence/macos/desktop-storage/bun-projects.png)。首次显示三个 Bun 版本及 1.2.23 的旧备注和项目。1.2.23 选中、1.3.14 未选中由无障碍断言确认。两次启动之间测试修改原生项目备注并置入失效的旧启动路径，重开仍定位到相同安装，保留修改后的备注，状态文件修改时间和浏览器源快照均未变化。

## 未验范围

本次独立复核使用源码、已有合成数据测试记录和实窗证据，未另启应用、接触用户资料或更改系统服务。占锁通过独立进程持有文件锁模拟，未验证真实旧应用持续写入、真实用户升级或所有历史 Chromium 格式。[Windows](../evidence/windows/desktop-storage/checks.md) 与 [Linux](../evidence/linux/desktop-storage/checks.md) 仅核对交叉编译和路径规则，未验证目标机上的共享目录、权限、锁、便携盘或提权代理。消费端与站点业务分别由 desktop.G03、desktop.G05 后审覆盖。

## desktop.G04 补充后审 · 首次读取失败的提示

2026-12-30，独立 reviewer `review_shared`，最终复核结论 APPROVED。补充核对[前审](desktop-storage-pre.md)所列的原版单实例与存储回退边界。原版没有这一层原生读库提示。此次沿用项目和启动组原有的内联报错，未增加启动等待、弹窗、授权请求或数据写入。G04 登记的实现路径由 10 项增至 12 项。已复算两份前端源码和两份测试文件的 SHA-256，均与[分阶段摘要](../evidence/macos/desktop-storage/changes.tsv)的最终值相符。

从 Rust 的 `reader/mod.rs`、`user_config.rs` 追至 `src/bridge/index.ts` 与 `src/lang/common.ts`。仅当错误码和原文同时符合占用或读取失败时翻译，保留错误码。读取失败没有被断定为数据损坏。`writer.rs` 的同码核验错误仍走原消息。复核了修改前中文断言收到英文的失败记录及修改后 36 项桥接测试通过的记录。两条消息均覆盖中英文，同码异文、异码同文和退出码 134 的诊断保留，未触发 Helper 提示。

对照 [Bun 修改前](../evidence/macos/desktop-storage/before-bun-locked.png)、[Bun 修改后](../evidence/macos/desktop-storage/bun-locked.png)及[启动组首屏](../evidence/macos/desktop-storage/startup-locked.png)，并核查 `verify-runtime-appdir.py --desktop-storage --locked-storage` 的断言与[验证记录](../evidence/macos/desktop-storage/checks.md)。最终复测的三个 macOS 会话共用同一临时 HOME。独立进程占用 IndexedDB 时，两页均完整显示“旧版 FlyEnv 数据正在使用中。请先退出占用数据的 FlyEnv，再重新打开新版。”提示未将占用方限定为旧版。启动组新增按钮不可用，Bun 旧项目尚未列出，两份列表文件均未创建，原版本选择保留，状态为 `busy`。解锁重启后，提示消失，新增按钮恢复可用，旧项目和备注可见。再开仍保留原生编辑，进度文件修改时间与浏览器源快照均未变化。Node 失败行的无障碍描述保留了探测命令、动态库诊断和退出码 134。另核对 `DesktopNotes.test.tsx` 的备注编辑与同路径替换回归通过。

实窗仅覆盖中文占锁及该次首屏加载顺序，未强制延迟偏好返回，未实际提交新增启动组。英文和通用读取失败的译文由桥接测试核对。未独立验证并发 Native 实例占用迁移租约时的提示，也未扩展 Windows、Linux 或真实用户升级的验收范围。

## desktop.G01 补充后审 · macOS 旧环境标记

2026-12-30，独立 reviewer `review_shared`，结论 APPROVED。对照[已有环境标记前审](language-runtime/app-dir-pre.md)、最初工作树及标记变更前后源码，核对该阶段 G01 登记的 44 个文件。固定原版 `Tool/path.ts` 和 `ServiceManager/EXT/store.ts` 分别证明目录来源与匹配条件。旧版环境标记来自 RunPath 的 `env`，独立于版本偏好和浏览器数据。

核查了 `application/src/command_env.rs` 在读取和变更回执中调用 `composition/desktop_environment.rs` 的路径。仅正式 macOS 根通过 `ServerPaths::for_profile` 取得所选运行目录。按原版读取直接子项指向的目录，Python 模块另指定 `python`、`python3` 文件。测试覆盖重复目标、普通文件、断链、循环、同名受管槽和仅有 python3 的旧链接。按现有路径保护，`env` 自身是链接时跳过，不修复或接管。私有槽名称不跨桥，`desktopPaths` 只参与语言表显示，未加入可写绑定、修订、修复条件、Node 自动绑定或卸载判定。确认后操作的是原生管理的槽，旧链接仍由原持有者管理。PHP、PHP-FPM 与其他服务未接入此显示判断。

复核[原版、改前及改后实窗](../evidence/macos/language-runtime/app-dir/checks.md)。Bun 1.3.14 的旧链接和 PATH 同时命中时，勾、版本与路径恢复蓝色。1.1.45 只在 PATH 中，勾保持橙色。1.2.23 由无障碍断言确认选中，保留旧备注，另一运行根的链接未生效。逐项核对[17 个入口](../evidence/macos/language-runtime/app-dir/bindings.tsv)分组执行的 34 个窗口会话与 170 批步骤。写入前未创建原生槽，两个测试 shell 的配置不变。确认更换后重开并在两种 shell 中核对命令和别名的解析与执行，移除原生绑定后旧标记恢复，原链接文件号及目标未变。逐入口核的是无障碍标记和文件结果，蓝橙颜色单独以 Bun 比图。未对用户实际环境写入，也未实测其他系统的标记。

## desktop.G01 补充后审 · Tomcat 首选项

2026-12-30，独立 reviewer `review_shared`，结论 APPROVED。复算 G01 当前 43 项实现和 G02 的 8 项实现，均与[分阶段摘要](../evidence/macos/desktop-storage/changes.tsv)末列一致。`contracts/bridge.json` 保留在摘要表中作为协议证据，G01 的实现清单保留 `src/bridge/Wire.ts` 和原生处理代码。

复核[前审补查](desktop-storage-pre.md)、原版 `Tomcat/index.ts` 的列表与启动脚本，以及[用户的专项决定](../approvals/module.tomcat-discovery.json)。`version_preferences.rs` 先读取本地选择与旧扫描目录，再判定旧脚本能否参与目录和版本匹配。`with_bin_filter` 默认放行，唯一调用者 Tomcat 在 Unix 排除 `startup.sh`。其他模块和 Windows 的 `startup.bat` 仍走原规则。

对照修改前两次失败与修正后的[合成用例](../evidence/macos/desktop-storage/checks.md)。`directories` 只有一套匹配安装时，扫描前后都未自动选中。`defaults` 用两套 10.1.56，原生首选指向 A，旧脚本指向 B。通过 `tomcatPreferences.get`、`application.installed` 刷新和再次读取，确认保留 A 和旧扫描目录，读、扫期间 `user.json` 字节未变。两例均由 `tomcatPreferences.save` 显式选择 B 的 `catalina.sh`，关闭并重开 `AppContext` 后仍选中 B。

`log` 和 `table` 中的旧脚本备注以原键私有保留，未覆盖精确的 `catalina.sh` 备注。启动组样本保留同一安装的前台入口。另核对独立的 `tomcat_import` 预览导入测试通过。以上为 macOS 正式请求入口和合成数据的验证，未实测 Tomcat 窗口操作、服务启动或 Windows 脚本。

## desktop.G02 补充后审 · 浏览器键清点

2026-12-30，独立 reviewer `review_shared`，结论 APPROVED。用 Python 对照固定原版逐行复查[键表](../evidence/macos/desktop-storage/keys.tsv)，49 个文件共 92 处引用匹配。53 个固定键与 1 个动态项目键共含 IndexedDB 直接读取 25 项、异步封装 17 项，localStorage 字符串 6 项、JSON 5 项、带过期时间 1 项。

独立比对两轮场景名与 `run.py`，本轮复跑原有 24 个场景，新增 `inventory` 后共 25 个，全部通过浏览器源快照检查。核对 `Fixture.cjs` 写入、正式首启测试与 Python 校验日志。54 项均在进度文件中有非失败结果，动态项目键取 Bun。另抽查代理标记字符串、反馈对象、MSSQL 设置与 AI 时间整数的值及文件权限。逐键结果包括私有保留等终态，未逐项验收对应业务界面。本次未计入包级冒烟测试。
