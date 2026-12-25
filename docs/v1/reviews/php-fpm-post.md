# 独立 PHP-FPM 进程与行文档后审

`php.fpm-owner` · reviewer `visual` · macOS arm64 首段 APPROVED。核查后端 579a390、正常窗口 4dbd125、旧启动组修订 6b1d3aa。独立检出重复运行真实 FPM 8.3.32、8.4.23；每次使用临时用户目录、应用数据根、两套独立进程与 socket。[前审](php-fpm-pre.md) · [正常窗口](../evidence/macos/php-fpm-window.md) · [服务与 HTTP/TLS 证据](../evidence/macos/php-fpm-services.md)

| 实际路径 | 审查与复验结果 |
| --- | --- |
| Rust AppContext | `cargo test -p flyenv-application --test php_fpm -- --include-ignored` 2/2，使用两条真实 FPM 路径、独立 Nginx 和 OpenSSL。私有 ini、pool/PID、不同 FastCGI socket 和按行日志对应各自身份。两个实际版本分别经 HTTP/TLS 回应。旧修订、错误 socket、无效 pool 与同版不同 bin 的扫描分支有独立断言。 |
| 双入口和退出 | 正常 App.tsx 从 PHP 安装表进入，选择 8.3.32 后依次启动两行。切到 PHP-FPM 再回来，两行都报告可停止，两 PID 不同。外部 FastCGI 请求分别返回对应版本、fpm-fcgi、独立 php.ini 和查询参数。PHP 语言入口的项目开关与 FPM 服务的运行状态分别显示。 |
| 定向重启 | 保持 8.3.32 被选中，从 8.4.23 行详情打开 ini，保存 memory_limit=125M。只有 8.4.23 的 PID 变更，新 FastCGI 回应读取 125M；8.3.32 的选择和 PID 保留。随后独立停止 8.3.32，其 socket 消失，8.4.23 仍处理真实请求。确认退出后，初始进程、重启后的进程和两个 socket 均回收。`verify-php-fpm.py` 在 1200×800 和显式 setViewport 的 860×640 两种窗口下分别通过。 |
| StartupGroup 与 MacPorts | 原版 `fork/util/Version.ts::versionMacportsFetch` 从真实 bin 计算安装前缀后附加末尾斜杠，`StartupGroupRuntime.ts` 原样保存 versionPath 与 versionBin。4dbd125 在复现 `/opt/local/` 的私有模型中误跳过 php-fpm84，原有无斜杠夹具通过。6b1d3aa 仅对旧前缀比较去除末尾分隔符并要求精确 bin。原失败夹具原样重跑通过；正式架构回归覆盖同前缀 83/84 各自调度及未识别 bin。当前机器无两份 MacPorts FPM 实体，此项为旧持久化数据模型回放，两个真实进程为本机静态发行。 |

## 视觉状态

隔离 Electron 直接挂载 c39c72d 的 PHPFPM/Index.vue 和 PHP/List.vue、原版主题与图标。以两条相同实际安装路径、运行中、8.3.32 进入 PATH 的只读夹具取样；Electron 未连接个人 Launcher。1200×800 原版的服务/版本页签、PHP-FPM 标题、Version、Path、Env、Alias、Service、Action 六列和两行暂停/重启均可见。AppKit 对应行和重启、停止入口可达，选择行蓝色、运行状态、PID 与底部状态均对应实际回执。AppKit 使用公共表额外的 Remark 列、PHP 卡片标题及独立 php.ini、FPM 配置、错误日志页签。当前行版本选择和 PATH 标志分别由偏好和扫描提供；原版表还支持区分应用设置的 PATH 与外部 PATH。[AppKit 运行态截图](../evidence/macos/php-fpm-running.png)

在 860×640 再次执行同一生产入口，核对双运行、编辑器和只剩一个运行的截屏均为 1720×1280。折叠侧栏后仍有版本、路径、服务和行详情；8.4.23 的编辑器可保存，停止 8.3.32 后仅该行变为启动。独立截图留作本机审查，提交保留生产流程的既有截图。

Linux 与 Windows 进程实现、完整的 PHP/FPM 原版页签、版本库、项目开关、环境写入、扩展、完整日志与 Host 路由另行验收。原版 PHP-FPM 页的独立标签状态与完整视觉布局也未宣称等价。

## 通用 Nginx include 增量后审

`/root/php_nginx_pre` 独立核对从 `642c69919ef5e3b4036f4aef0141deb8dc8ed653` 开始的改动。首次实现会提前初始化整个 Nginx，并以解码后的文档识别模板。修订后冷、热入口复用一个发布函数，冷入口只取受管目录租约。确认要生成或刷新模板后才处理两个直接依赖的配置。旧模板与原版 `94ef509e` 的文件逐字节一致，保留有效的 `try_files`。

后审复核了首次读取的原始字节修订、inode 校验、外链拒绝，以及实例锁与 Nginx 文件锁顺序。实测覆盖配置缺失、两版本切换、已加载模块恢复缺失的依赖、旧模板和版本专属文件、带非法 UTF-8 字节的自定义配置，以及发布失败后继续响应请求。后审关闭该兼容差异。[运行证据](../evidence/macos/php-goal-final/README.md#php-fpm-通用-nginx-include-实测)

## 目标门禁结构化复核（部分）

当前 Rust 提交 `1a077799` 已把双向 proof 写入 `docs/v1/migration/php-fpm.json`。`php.fpm-owner.forward` 绑定真实 FPM 语法检查、PID、私有 socket 和 FastCGI 就绪。`php.fpm-owner.reverse` 绑定双实例定向重启、单实例停止、另一实例继续服务和应用退出回收。两条 proof 使用不同证据文件并带当前 revision marker。

本记录仍不签 `PARITY module.php php.fpm-owner ... APPROVED` seal。缓存命中、失败后重探、完整 PHP 入口 UI、独立 Nginx include 行为和 PHP 项目生命周期需要拆分为独立行为或补充独立证据。目标门禁继续保持失败，避免把局部 FPM 证据扩展为完整 PHP 模块通过。

## PHP module gate review

core.entry PHP-GATE-01 独立后审复核正式入口、实测回执和 gate artifact 观察。
core.failure PHP-GATE-02 独立后审复核正式入口、实测回执和 gate artifact 观察。
core.scope PHP-GATE-03 独立后审复核正式入口、实测回执和 gate artifact 观察。
ui.frame PHP-GATE-04 独立后审复核正式入口、实测回执和 gate artifact 观察。
ui.controls PHP-GATE-05 独立后审复核正式入口、实测回执和 gate artifact 观察。
ui.extras PHP-GATE-06 独立后审复核正式入口、实测回执和 gate artifact 观察。
interaction.nested PHP-GATE-07 独立后审复核正式入口、实测回执和 gate artifact 观察。
files.write PHP-GATE-08 独立后审复核正式入口、实测回执和 gate artifact 观察。
files.collision PHP-GATE-09 独立后审复核正式入口、实测回执和 gate artifact 观察。
panels.native PHP-GATE-10 独立后审复核正式入口、实测回执和 gate artifact 观察。
service.direct PHP-GATE-11 独立后审复核正式入口、实测回执和 gate artifact 观察。
service.transition PHP-GATE-12 独立后审复核正式入口、实测回执和 gate artifact 观察。
service.consumers PHP-GATE-13 独立后审复核正式入口、实测回执和 gate artifact 观察。
messages.error PHP-GATE-14 独立后审复核正式入口、实测回执和 gate artifact 观察。
messages.lifetime PHP-GATE-15 独立后审复核正式入口、实测回执和 gate artifact 观察。
installations.first PHP-GATE-16 独立后审复核正式入口、实测回执和 gate artifact 观察。
installations.coexist PHP-GATE-17 独立后审复核正式入口、实测回执和 gate artifact 观察。
installations.path PHP-GATE-18 独立后审复核正式入口、实测回执和 gate artifact 观察。
installations.rows PHP-GATE-19 独立后审复核正式入口、实测回执和 gate artifact 观察。
versions.catalog PHP-GATE-20 独立后审复核正式入口、实测回执和 gate artifact 观察。
versions.change PHP-GATE-21 独立后审复核正式入口、实测回执和 gate artifact 观察。
static.initial PHP-GATE-22 独立后审复核正式入口、实测回执和 gate artifact 观察。
static.partial PHP-GATE-23 独立后审复核正式入口、实测回执和 gate artifact 观察。
static.cancel PHP-GATE-24 独立后审复核正式入口、实测回执和 gate artifact 观察。
packages.partial PHP-GATE-25 独立后审复核正式入口、实测回执和 gate artifact 观察。
packages.trust PHP-GATE-26 独立后审复核正式入口、实测回执和 gate artifact 观察。
upgrade.preview PHP-GATE-27 独立后审复核正式入口、实测回执和 gate artifact 观察。
project.runtime PHP-GATE-28 独立后审复核正式入口、实测回执和 gate artifact 观察。
drawer.overlay PHP-GATE-29 独立后审复核正式入口、实测回执和 gate artifact 观察。
config.persist PHP-GATE-30 独立后审复核正式入口、实测回执和 gate artifact 观察。
config.effective PHP-GATE-31 独立后审复核正式入口、实测回执和 gate artifact 观察。
logs.rotate PHP-GATE-32 独立后审复核正式入口、实测回执和 gate artifact 观察。
tasks.owner PHP-GATE-33 独立后审复核正式入口、实测回执和 gate artifact 观察。
tasks.partial PHP-GATE-34 独立后审复核正式入口、实测回执和 gate artifact 观察。
terminal.session PHP-GATE-35 独立后审复核正式入口、实测回执和 gate artifact 观察。
cache.restart PHP-GATE-36 独立后审复核正式入口、实测回执和 gate artifact 观察。
wire.contract PHP-GATE-37 独立后审复核正式入口、实测回执和 gate artifact 观察。

## Scope exclusions
tool N/A PHP 是独立语言模块，未注册到 Tools 工具箱或工具搜索入口。
dynamic N/A PHP 入口与 VersionManager 目录没有结果驱动的高度、图像或占位重排预览。
batch N/A PHP 版本、项目及扩展分别针对单一目标操作，没有多目标批量导入入口。
database N/A PHP 是语言运行时，不拥有数据库服务初始化、接管或数据库连接抽屉。
sql N/A PHP 模块没有 SQL 客户端、SQL 查询、导入导出或备份恢复入口。
dependency N/A PHP 模块没有数据库依赖页或外部服务依赖抽屉，扩展管理在独立 PHP Extension 入口。
EFFECT init PHP-GATE-01 PHP service table settled and read back from the formal PHP entry.
EFFECT icon PHP-GATE-04 Reference and actual PHP sidebar marks were compared at the same scale and state.
EFFECT labels PHP-GATE-05 Visible PHP service labels and controls matched the reviewed state.
EFFECT menu PHP-GATE-06 PHP and PHP-FPM tabs and row actions matched the reviewed order.
PARITY module.php php.fpm-owner visual APPROVED cd4f9843c31bf48f143e9b16e67f97b693910e739659dc8e226e969f248c622f
