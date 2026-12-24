# PHP macOS V1 · PARTIAL

目标 `module.php` 的原版基线为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点为 `e022165d4d9f7b7a7f7141b7c4220cb66206e7ff`。起点的四处任务说明改动和一份未跟踪的双向门禁任务书保留在工作区。PHP-FPM 作为 PHP 直连消费者取证，`module.php-fpm` 独立目标保持原记录。

| 本轮队列 | 结果 |
| --- | --- |
| CLOSED | 10 项公共探针命令与摘要可复用。双版本 FPM、按行 ini 重启、显隐隔离、项目 HTTP 和读回已有本轮实测。 |
| DELTA | 项目行交互式 sudo 接入完成。AppKit 2 项与 Rust 派发、后台拒绝回归通过。真实 Terminal 授权、侧栏交互提权、托盘控制、失效版本行操作、原生文件面板、系统包写入、在线新建和侧栏图标同态测量仍开放。 |
| NEW | 固定原版项目数据与授权存于 localForage。尚无 PHP 导入链路。外部 PID 文件启动仍受项目进程所有权保护。 |
| 门禁 | `python3 -B scripts/check-migration.py --target module.php --self-test` 退出 1，缺目标验收索引。`--plan module.php` 另报 `php.fpm-owner` 缺前审计划与反查记录。 |

[入口及八条行为记录](php-entry.md) · [项目行为](php-projects.md) · [原有 FPM 记录](php-fpm.md) · [本轮实测](../evidence/macos/php-goal-final/README.md) · [独立审查](../reviews/module.php-delta-review.md)

恢复时带上已留证据，从原版 PHP 项目数据和授权的兼容范围决策开始。若纳入应用级旧数据迁移，先对齐 [应用旧数据目标](legacy-data.md) 的边界。PID 文件兼容需先确定满足当前所有权保护的语义，再验证不会接管其他进程。任务书要求系统包写入及真实特权验证取得明确授权。其余场景按计划补证并独立复审后再运行目标门禁。

默认全库迁移检查退出 1，既有 `node.project-registration` 缺已审核目标计划绑定。PHP 目标检查与该问题分别记录。
