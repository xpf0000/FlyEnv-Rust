# desktop.G03 旧数据消费端独立后审

2026-12-30，reviewer `runtime_scan_review`，补审后结论 **APPROVED**。本结论覆盖 desktop.G03 登记的消费端及现有保护。初审中关于 Tomcat 旧脚本别名的批准曾撤回，修正依据和复测见下方修订记录。

## 对照范围

以用户要求和 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的实际读写和启动代码为依据。按[前审](desktop-storage-pre.md)与[行为记录](../migration/desktop-storage.json)复核 Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加起始工作区。补审时核对[分阶段摘要](../evidence/macos/desktop-storage/changes.tsv)中全部 193 行与起始、目录调整前、浏览器转换前和本次后审的快照。当前 G03 涉及 69 个原版源码路径，79 个实现路径均在摘要中。按实质差异追踪应用组装、正式请求、选择器、配置和服务调用。讨论稿未用作行为依据。

## 从实际使用反查

| 用户操作 | 原版依据与后审核对 |
| --- | --- |
| 进入语言项目、启动组和安装列表 | `LanguageProjects/Project.ts:234–258` 直接保存数组，`StartupGroupManager.ts:44–63` 区分服务和项目，`InstalledVersionNote.ts:49–59` 用四项身份。核对 `desktop_storage/targets/projects.rs`、`language_projects/stored_runtime.rs`、`VersionPreferences.ts` 和组配置读取。保留项目顺序、额外字段和稳定 ID，移除文件授权字段。原生已有列表和备注优先，单模块失败可以单独重试。 |
| 恢复当前版本和备注 | 对照 `Module/Module.ts:126–154`、`Fn.ts:406–420` 和版本探测，从 `Installations.ts` 回查 `core/src/version_preferences.rs` 及八项服务和运行时提供方。成功扫描后重读选择，按已核实目录和版本恢复缺 bin 的记录。Go、SQL 包装器仅匹配对应安装。曾将 Tomcat 也列入此规则，该项批准已撤回。按专项决定，Unix 旧 `startup.sh` 首选和备注不转给 `catalina.sh`，详情见下方修订记录。旧 Java 短版本备注仍需相同路径，明确编辑后用完整版本。检查了跨安装、换版本、失效行和 Windows 盘符、UNC 用例。 |
| 选择服务数据和配置 | 从 `choose_service_data_directory`、模块的目录和服务操作反查六项 `aside.vue` 和 `fork/module`。已有每安装选择优先。旧映射和存在的旧默认目录可显示，不能成为写入授权。PostgreSQL 配置随数据目录，Tomcat 随 CATALINA_BASE。MinIO、RustFS、Meilisearch、Consul 的固定配置沿用 RunPath 下原位置。核对 `user_config/server.rs` 的目录身份、文件检查、修订冲突和既有绑定失联。核对了 MinIO 二次确认、Meilisearch 相对路径和 VERSION、Consul 拒绝未登记非空目录，以及重新选择后目录被替换时拒绝使用。 |
| 使用 MySQL 与 MariaDB | `Mysql/index.ts:419–463`、`Mariadb/index.ts:699–745` 和 `Mysql/Manage/manage.ts:50–81` 说明配置可另指 datadir，账号、备注、备份按安装区分。反查 `mysql-family/src/{document,initialize,service,management}.rs` 与 `management/desktop.rs`。只有旧 cnf、默认数据缺失也不能据此另建库。保留未受管库的原配置，不伪造归属或健康账号。两个同版 MySQL 安装的凭据和更新分别核对，已受管原生实例与旧记录隔离。 |
| 打开工具、插件和环境设置 | 对照旧版工具与插件的 store、manager、controller，核对 `desktop_storage/keys.rs` 和 `targets` 的直接值、封装、时效及正式读取点。抽查常用配置、工具历史、Podman、Java 绑定、隧道、AI Memory、快捷命令、llama.cpp 和 OpenSearch。模型分阶段校验，开发模式缓存只供显示，首次转换不执行命令或开启插件。待接入的键只确认私有保留。 |
| Windows 便携目录已有 shell 列表 | `LanguageProjects/Project.ts:295–318`、`Tool.win/GitBashIntegration.ts:8–23` 和 `static/sh/Windows/fly-env.ps1:5–16` 表明该列表会影响执行。核对 `language_projects/shell/mod.rs` 的便携私有登记，原 `bin/.flyenv.dir` 的空数组、非空数组、损坏内容及伴随文件保持不变。旧目录偏好不批准执行，不触发系统 PATH 或代理变更。 |

## 2026-12-30 修订记录

初审只按 `src/fork/module/Tomcat/index.ts:230–235,319,352–354` 的扫描、列表与前台启动脚本关系核对，漏查了[用户对首选及备注的决定](../approvals/module.tomcat-discovery.json)。撤回该项批准后，修正前的 `directories` 复现同目录同版本自动选中，`log` 复现旧备注覆盖精确备注。补审按以下边界重新批准。

- `tomcat/src/lib.rs:109–121` 通过 `version_preferences.rs` 的 `with_bin_filter` 在目录和版本匹配之前排除 Unix 旧启动脚本。保留目录、已有原生选择及 Windows 的 `startup.bat` 路径。空选择时服务表仍按原规则选首个有效行。`directories`、`defaults` 分别用单套和两套 10.1.56 检查正式扫描请求。扫描前后无旧首选转入，第二套已有首选未被替换，原 `user.json` 未变。经 `tomcatPreferences.save` 明确选择后，写入精确 `catalina.sh`，重建 AppContext 后读回。
- `desktop_storage/targets/projects.rs` 将旧备注按原四项键私有保留。`log`、`table` 读取正式偏好时只出现精确备注。另核[旧版预览导入](../evidence/macos/tomcat-discovery.md)复测日志，Tomcat 10.1.63 用例通过，覆盖取消、替换脚本、错误目录及版本、精确记录重开和已有选择保护。
- `StartupGroupRuntime.ts:94,138–139` 以安装目录关联成员。`group_executable` 只为启动组记录对应前台程序，保留 `versionPath`。核对 `startup-group.ext.groups` 的返回值，并从 `StartupGroup/Model.ts` 追到 `StartupTargets.ts` 的 `row.installDir`。未在本轮实际启动 Tomcat 组。按[用户对外部目录的决定](../approvals/module.tomcat-base-mapping.json)，`Tomcat/setup.ts:17,29,35–41` 的映射及已有默认目录仅作提示。`documents.rs` 优先已选绑定，未授权不发布文件句柄，仍需逐安装确认 CATALINA_BASE。

逐行核实[旧版键表](../evidence/macos/desktop-storage/keys.tsv)的 49 个原版文件、92 处引用，并对照 `Storage.ts`、`desktop_storage/keys.rs` 和目标分发。53 个固定键包括 24 个 localForage 直接值、17 个异步封装、6 个 localStorage 文本、5 个 JSON 和 1 个带时效封装。另有 `LanguageProjects/Project.ts:236,246` 的动态项目键。`inventory` 以 Bun 实例覆盖该模板，检查 54 项首启状态和四个样本的值及文件权限。现有消费者按[模块对应表](../modules/desktop-storage.md)核对，未接入的键只核查保留行为。旧项目目录、Podman 程序目录、mkcert 和账号提示均不产生新授权。临时版本查询缓存不在这 54 项内。

## 证据和边界

复核[已有 macOS 验证记录](../evidence/macos/desktop-storage/checks.md)、测试程序及本轮日志。原 24 组和新增 `inventory` 共 25 组 Electron 合成旧库场景均报告源快照未变，名称与 `tests/parity/desktop-storage/run.py` 逐项一致，包括占用、局部失败、已有空表、备注重试、目录映射和默认目录。`desktop_data.rs` 的 MySQL 双安装和 `desktop_data/directories.rs` 的六项目录通过正式请求与模拟程序核对。库测试覆盖便携列表、SQL 包装器、路径和插件隔离。OpenSearch 16 个窗口状态通过。

查看中文浅色 1200 × 800 的 [Bun 项目](../evidence/macos/desktop-storage/bun-projects.png)和[安装备注](../evidence/macos/desktop-storage/bun-note.png)。结合 `verify-runtime-appdir.py` 的选中状态断言及首窗、重启日志，三行中选中 1.2.23，旧项目和备注可见。重启保留用户后续修改，未将第一行写回旧选择。后审未重新启动这些应用或测试。

若首次绑定前原配置已经缺失，目录记录不能还原原凭据和自定义 db_path。原 `MeiliSearch/index.ts:39–58,70–89` 也会用模板，工作目录与配置内的数据库子目录应分开判断。已绑定的旧配置移走或替换为链接时，测试验证读取失败且不生成另一份配置。原生所有权、版本、监听与凭据保护仍可能阻止直接启动旧实例。

[Windows](../evidence/windows/desktop-storage/checks.md) 和 [Linux](../evidence/linux/desktop-storage/checks.md) 仅有目标编译及可跨平台执行的路径逻辑证据。未实测这些系统的桌面启动、文件权限和锁、便携代理及同根目录。未在真实用户资料、生产数据库或外部挂载上执行接管，未验证八项服务全部选择器的实际窗口交互、真实账号或所有插件运行。PHP、PHP-FPM 及语言扫描独立工作包不在本结论内。
