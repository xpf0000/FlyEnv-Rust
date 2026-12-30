# macOS Homebrew 更新和清理

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust ab8bd1f 与待集成的 Composer。先核对[同状态原版实拍](../evidence/macos/original/homebrew-upgrade/measurements.md)和[既有普通装卸](../reviews/homebrew-mutation-pre.md)。BA1–6 仍有效。仅集成包管理器命令与 FlyEnv 自有服务，不处理第三方构建。普通装卸的明确确认和绝对管理器入口继续保留。以下均 ADAPT。

| ID | 实际入口、断言与边界 |
|---|---|
| BU1 | PHP/Index.vue 的 Version 和 Composer 分别经 VersionManager/index、all 共用 brew/index。通用 formula 均可适用，不限制 PHP、不一刀切禁止数据库。PHP/Extension/Homebrew 另有 extensions:bin 的 installedOnly 目录、升级和清理，清理后只重读不复制，随扩展验收。 |
| BU2 | brew/setup.ts 与 UpgradeController.loadCatalog 只查已安装的合法全名，空集合跳过。每模块独立序号。部分失败保留好行，移除失败的旧快照，全部失败显示错误。旧回包不替换新结果。稳定版显示不加 revision，已装版本逗号分隔。按用户要求移除原版 brew/index.vue 的独立状态说明和额外行高，仍按原有条件决定操作可用性。可用操作依次更新、清理、卸载。PHP 同 rack 不同来源的冲突未装行禁止安装，提示当前来源。库名点击只复制，悬停 600ms。 |
| BU3 | fork/module/Brew/UpgradeCatalog.ts。只读查询核对绝对 brew、prefix、Cellar、架构、完整配方及 tap、每一实际 keg 的真实父目录与 INSTALL_RECEIPT.json 来源和架构。仅 outdated 允许退出 1 且有效 JSON，超时不可采信。stable + revision 作目标，依次 identity、pinned、disabled、latest，outdated 必须同时满足列表命中且 info 未否认。预览核对已安装反向依赖和将变更的依赖，含 build、recommended、别名和旧名，补齐未知项上限 12 轮和原版 1000 检查。正常共享库不扩大影响，缺元数据不得放行。指纹含按名称排序的实际依赖影响。若无法证明目标在已装元数据中，拒绝预览。 |
| BU4 | UpgradeDialog.vue 每次打开默认保留，按本次确认传递。模块、旧版本、目标、服务、可展开的关联配方及外部服务手动处理提醒。PHP 跨系列单独提醒。取消无副作用。取消勾选提示可能影响整个 Cellar 旧版本，扩大启动守卫至整个 Cellar，新增范围内的所有服务含其他 PHP 都须用户手停，不扩大自动停止范围。仅停止注入 NO_INSTALL_CLEANUP，不覆盖用户值。 |
| BU5 | CleanupOldVersions.vue 仅多版本且有快照、非 identity 时显示，包括 latest/pinned/disabled。链接下方 340 宽确认，取消无提交。按全名和目录基础指纹重新读取单一配方验证多个 keg，不查升级依赖闭包。手动清理只守卫本 rack，不自动停服。手动清理及取消保留的升级都在执行前重查实际 Cellar 必须仍为同目录。cleanup --verbose 完整名，不加 --formula。 |
| BU6 | HomebrewOperationCoordinator、ForkManager。可信预览有界 100，一次确认，合并同请求，重验指纹及 bin/PID/代次。守卫等待已派发启动和登记。prepare 和 begin 均拒绝相关非 php 服务并列模块和版本。无论配方为何，只有本次影响内确认的 php 服务可按 PID、bin、代次和可证后代停止，根消失只回收该代次，不按共用配置或 PID 文件找其他进程，预热 PTY 后逐项等待结果，部分失败保留成功的停止并中止更新。其他相关服务需手动停，身份/在途结果不明阻断。执行前再次核对快照与服务，最终检查中不能用 cancelPending 释放。已知失败释放，提交后未知保持占用禁止重放。无自动重启。 |
| BU7 | 共用全局 Homebrew 变更和 PTY 所有者，命令 upgrade --formula --verbose 完整名，沿用 BA5 环境。预览、提交前后取消、终端 ID 迟到、输入 y 加回车、调整尺寸、末 65536 日志、Ctrl+C、跨页与退出回收。刷新中禁用结束，成功、失败、未知各有反馈。普通 shell 独立。 |
| BU8 | 退出含信号后独立刷新本模块 Installed、Brew 与新快照，等旧查询结算后重新查。已完成的命令不随刷新或后处理失败重放。未知不做成功刷新。保留选择、PATH、别名、站点、启动组、备注、配置和已停状态。 |

主审已读 UpgradeCatalog、UpgradeTypes、Coordinator、ForkManager、brew 子组件、setupAll、UpgradeController 与既有 Rust catalog/operation、homebrew 及 TerminalSessions。历史 9714d00a、9a80af44、2fc22ce9、325e4fbf、a9c8714d、0304251e、cbdebb26。原版临时 HOME 与 TMPDIR 下 node_modules/.bin/tsx scripts/homebrew-upgrade-{catalog,query-failure,admission,lifecycle,php-stop,transport,controller,refresh}-test.ts 各退出 0，未设 FLYENV_TEST_PHP_FPM。原版探针另跑 ui 与 043533fa 的 brew-formula-conflict-test.ts 通过。885e2c2b 删除的 brew-formula-tap-installed-test.ts、brew-info-json-fallback-test.ts 按 043533fa 查断言。app-smoke、package-runner 和 extension-package 作为交互和异常基准。以上不计为新版验证。

## 单配方信任修复

版本表用黄色圆圈叹号表示安装状态未知，悬停显示原因。Homebrew 明确拒绝读取模块声明范围内的当前配方时，目录行携带可选的 `trustRequired`。共享版本管理器显示「修复」，用户点击即通过内置终端执行该完整配方的 `brew trust --formula`。Rust 只校验已选管理器路径及模块声明的配方范围，执行前没有 Homebrew 目录查询。配方信任结果以 Homebrew 的实际输出为准。普通的查询失败保留诊断，其他可读行仍可用。

模块沿用其现有 tap 和配方族声明，支持 PHP 的 Core 加 tap、MongoDB 的版本搜索，以及 FrankenPHP、Consul、R-Nacos、Numa 的单配方直查。终端使用现有 Homebrew 变更协调器，结束后刷新当前模块目录和安装扫描，退出失败时可回表重试。原版 `c39c72d` 的 Homebrew 版本表共用包管理终端，单配方信任修复与黄色图标来自用户实窗反馈。

## 同版本与已链接配方冲突（BU2、BU3、BU4、BU6、BU7）

本节覆盖上表同版和冲突部分。基线 d5928595，原版 c39c72df 的 9714d00a 要求 info 与 outdated 一致。Homebrew 7.0.17 的 Formula#outdated_kegs 还可能把未链接的当前 keg 判为过期。ADAPT 保留原有检查，任一已装版本精确命中 stable 加 revision 就不展示更新，多 keg 仍可清理。仅稳定版标签相同且存在修订更新时，表格展示完整目标，普通行提交仍用上游 stable。

从原版 UpgradeDialog 和本机 upgrade.rb、formula_installer.rb 适配。只读预览复用已安装依赖图，核对目标声明、对方完整配方、tap、linked_keg 版本及同一 prefix 下 linked、opt 的实际落点。仅 opt 的共存包不解链。预览呈现解链名单、版本、影响及不自动恢复的后果。关闭或取消不执行。旧客户端缺少同意字段时只允许无冲突升级。全局 Homebrew 变更所有者消费一次性预览，守卫覆盖关联 rack，停服前后复核。PTY 内固定脚本通过位置参数接收后端快照，每项再次核对路径，依次 unlink 并验证链接移除，再 exec upgrade。失败即终止，保留终端输出和已完成操作，不强制重链或重放，退出沿用刷新与释放。预检查仅覆盖选中配方声明的直接冲突，外部变更及安装阶段其他冲突仍以 Homebrew 结果为准。

### BU7 共享包终端结果展示

2026-12-26，Rust 起点 793c0b0c920765683e463c1531a9408cc0525482 的工作区已有双来源共享视图。独立前审 header 核对原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 VersionManager/port/index.vue 与 brew/PackageTerminal.vue。MacPorts 直接挂载终端，Homebrew 公式从 a9c8714d 起另有状态区。按用户本次要求，两个来源都取消终端上方的重复状态和退出码。当前终端显示时普通命令结果仅入通知历史，离页后仍通知。终端连接、后处理、关闭或刷新等独立错误保留诊断。取消、确认、输出重挂和真实退出判定不变。

macOS arm64 实窗使用临时包管理器。运行 `python3 -B tests/ui/verify-php-versions.py --package-state-fixture --screenshots-dir "$OUT"`，修改前修复任务的状态行数为 1，修改后为 0，覆盖两种来源重挂、取消、失败和成功。另跑 --brew-repair-fixture、--brew-write-fixture、verify-homebrew-upgrade.py、verify-tomcat-upgrade.py。Tomcat 初测遇开发热重载，单独重跑通过。控制器回归使用 `node --experimental-transform-types tests/architecture/homebrew-updates.mjs`，扩展抽屉使用 `nsh test tests/ui/PhpPortTerminal.test.tsx --target macos`。不涉及系统包写入。

2026-12-26（Rust 793c0b0 含在途修改）对照原版 431ba607 引入的原因提示，按用户要求调整 BU2。macOS arm64 运行 `nsh test tests/ui/PackageCatalogUpgrade.test.tsx --target macos` 11 项通过，覆盖中英文提示移除、多版本及操作限制。附着开发窗口核对 PHP 已安装列仅显示 8.7.0_1，保留卸载和其他行的修复入口。
