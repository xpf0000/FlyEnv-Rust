# PHP 行日志与禁用函数前审

独立 reviewer php_logs_pre 先从固定 c39c72d 提取行为，再核对[主清单](../modules/php-ini-rows.md)。PHI1、PHI2 采纳空路径与空文件差异、FPM 两种日志、操作和提权边界。PHI3、PHI4 区分候选持久化与按行保存，保留独立 ini 及不重启语义。

php_logs_pre 复核批准 PHI1、PHI2 开工。原版 Error Log 标题包含版本和路径，另两个日志仅标题。04e7f0a3 后读写的 ConfStore 键有新旧差异，使用同一 Rust 行身份解析。原版可配置外部 error_log，当前沿用 Rust 私有日志根，暂不授权外部文件。原版清空写空串，保留 Rust 二次确认与文件身份检查。

php_logs_pre 复核批准 PHI3、PHI4，实测原版 CRLF 与其他段中的相似键被误改，采纳只改目标键。相同段取最后一条。未发现当前或 043533fa 的专项脚本。候选外项仍绘制图标，点击无操作。禁用函数允许遮罩关闭。
