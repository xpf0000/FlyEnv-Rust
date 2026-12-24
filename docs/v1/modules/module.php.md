# PHP macOS V1 · PARTIAL

目标 `module.php` 的原版基线为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点为 `e022165d4d9f7b7a7f7141b7c4220cb66206e7ff`。起点的四处任务说明改动和一份未跟踪的双向门禁任务书保留在工作区。PHP-FPM 作为 PHP 直连消费者取证，`module.php-fpm` 独立目标保持原记录。

| 本轮队列 | 结果 |
| --- | --- |
| CLOSED | 10 项公共探针命令与摘要可复用。双版本 FPM、按行 ini 重启、显隐隔离、项目 HTTP 和读回已有本轮实测。 |
| CLOSED · 本轮补验 | 项目行真实 Terminal sudo 写出 UID 0。PHP 项目原生目录面板通过两次取消、选择和保存后重开。主窗隐藏后从现代托盘停止 PHP 项目，进程与端口释放且宿主持续运行。 |
| DELTA | 侧栏交互提权、经典托盘和其他组合、失效版本行操作、新建向导的目录面板、系统包写入、在线新建及同态图标测量仍开放。 |
| NEW / 延期 | 用户在 2026-12-25 决定保持 PHP 单目标，旧 PHP 项目与目录授权导入留给独立迁移。外部 PID 文件启动仍受项目进程所有权保护。 |
| 门禁 | `python3 -B scripts/check-migration.py --target module.php --self-test` 退出 1，缺目标验收索引。`php.fpm-owner` 已补独立计划，Nginx 旧公共模板行为仍属未决差异。 |

[入口及八条行为记录](php-entry.md) · [项目行为](php-projects.md) · [原有 FPM 记录](php-fpm.md) · [本轮实测](../evidence/macos/php-goal-final/README.md) · [独立审查](../reviews/module.php-delta-review.md)

恢复时先处理 PHP-FPM 启动与 Nginx 通用 `enable-php.conf` 的差异，核对手写站点消费旧文件或套接字的实际结果。外部 PID 文件需有可验证的进程归属。系统包写入等待用户指定操作。旧项目导入的恢复入口见 [应用旧数据目标](legacy-data.md)。

默认全库迁移检查退出 1，既有 `node.project-registration` 缺已审核目标计划绑定。PHP 目标检查与该问题分别记录。
