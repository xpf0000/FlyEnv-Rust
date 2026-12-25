# PHP macOS V1 · PARTIAL

目标 `module.php` 的原版基线为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点为 `e022165d4d9f7b7a7f7141b7c4220cb66206e7ff`。起点的四处任务说明改动和一份未跟踪的双向门禁任务书保留在工作区。PHP-FPM 作为 PHP 直连消费者取证，`module.php-fpm` 独立目标保持原记录。

| 本轮队列 | 结果 |
| --- | --- |
| CLOSED | 10 项公共探针命令与摘要可复用。双版本 FPM、按行 ini 重启、显隐隔离、项目 HTTP 和读回已有本轮实测。 |
| CLOSED · 本轮补验 | 项目行真实 Terminal sudo 写出 UID 0。PHP 项目原生目录面板通过两次取消、选择和保存后重开。主窗隐藏后从现代托盘停止 PHP 项目，进程与端口释放且宿主持续运行。 |
| CLOSED · 代码与回归 | PHP 侧栏、托盘共用开关、全局手动启停与命名组已接入 Terminal 派发。四项 AppKit 测试覆盖端口顺序、普通项目独立启停、后台拒绝、派发异常和命名组继续策略。 |
| DELTA | Homebrew PHP 公式实写已在正式窗口完成。用户批准并执行仅 `shivammathur/php/php-zts` 的配方信任后，PHP 8.4.29 安装命令返回 `Exited (0)`，CLI 版本回读成功，清理后公式已移除，既有 PHP 配置和 PECL 内容保持。版本行自动刷新未在 NSH 单步时限内出现，卸载通过 CLI 清理器完成，UI 内确认卸载仍开放。运行态图标颜色、宿主自动启动与签名产物仍开放。 |
| NEW / 延期 | 用户在 2026-12-25 决定保持 PHP 单目标，旧 PHP 项目与目录授权导入留给独立迁移。 |
| CLOSED · 通用 Nginx include | PHP-FPM 就绪后发布对应私有端点。正式窗和真 Nginx 完成两版回环 HTTP，AppContext 补验冷启动、历史模板、用户文件与失败归属。 |
| CLOSED · 新建向导选目录 | 实际 AppKit 面板两次取消与选择含空格目录。站点入口回读同一 PHP 创建草稿。 |
| CLOSED · 失效安装行 | 正式服务表读到真实探测失败行。点击打开 Finder 的精确安装目录，程序移除后点击显示刷新提示，失效行没有启动或详情入口。 |
| CLOSED · 托盘与 Terminal | 经典托盘在主窗隐藏时启停真实 PHP HTTP 项目。侧栏、经典托盘及现代托盘均完成实际 Terminal sudo，三次回执的内容和属主 UID 均为 0。 |
| PARTIAL · PHPJ4 | 普通受管 PHP 项目已验证项目内 PID 文件、后台子进程、错误 PID 隔离及启动失败恢复。显式 Terminal 已验本人文件、替换隔离和侧栏退出。外部 PID 不属于本目标范围。 |
| PARTIAL · PHT8 | Laravel 12 在线创建四种解释器和 Composer 组合都有实际成功回执。Composer 使用普通交互式 PTY，不扫描 macOS 子进程身份，也不按 PID 监管或发送信号。应用代理待验。 |
| CLOSED · 侧栏图标 | 展开和折叠下两行的停止态 PHP 椭圆均恢复至原版 44×28 px，位置一致。 |
| 门禁 | 已新增 `docs/v1/acceptance/module.php.json`，登记 37 个目标检查和六项范围排除理由。`python3 -B scripts/check-migration.py --target module.php --self-test` 已越过缺索引分支，当前因 `php.fpm-owner` 仍为 `IN_PROGRESS` 而退出 1，且目标检查仍为 `NOT_RUN`。现有 FPM 证据可复用部分服务和配置子断言，不能关闭完整 PHP 目标。 |

[入口及八条行为记录](php-entry.md) · [项目行为](php-projects.md) · [原有 FPM 记录](php-fpm.md) · [本轮实测](../evidence/macos/php-goal-final/README.md) · [独立审查](../reviews/module.php-delta-review.md)

此前在线创建的 EPERM 来自 PHP Composer 命令复用 Rust 受管终端时对 UID 0 短命子进程的身份查询。Composer 创建现改走普通交互式 PTY，去掉了该查询依赖。四种 PHP 与 Composer 组合的实窗成功记录见证据页。应用内代理来源仍未接入。Homebrew PHP 公式系统写入已完成命令级实测，UI 版本行刷新和 UI 内卸载仍开放。旧项目导入的恢复入口见 [应用旧数据目标](legacy-data.md)。

截至 `0a06d2280fdd86635b3bb2b99d80fe3008f17aaa`，默认全库迁移检查退出 1，首个报告为 `module.caddy/caddy.consumers` 独立后审摘要失效。其记录引用本轮改动的共享 `composition.rs`，留作独立目标复核。此前已记录 `node.project-registration` 缺已审核目标计划绑定。PHP 目标检查单独报告验收索引缺失。


## Rust 工具链选择修复

仓库固定 Rust 1.100.1。本机 `rustc` 的 PATH 首项仍是 MacPorts 1.86.0，项目 README 已将 `RUSTC` 指向 rustup shim，并更新 Linux/macOS CI 的固定工具链安装。以 Rust 1.100.1 实跑 terminal 12 项、PHP 创建 1 项、PHP 包路由 1 项、Clippy 与 `nsh check` 均通过。
