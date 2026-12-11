# Mailpit 已安装服务

Mailpit 从原版 MailPit 模块迁移本地捕获 SMTP 收件和 Web UI。实际 SMTP、Web 需由同一个受管 PID 提供，两组监听、Web 根路径、日志及临时目录随当前服务快照保存。用户修改配置后可以验证、保存并重启。前一版本在候选迟发失败时重新启动，临时箱在恢复期间仍属于原计划。显式私有 SQLite 保留正常重开及新版切换的邮件。

适用首段为普通用户高端口回环收件。静态和 Homebrew 安装、原版全选项、POP3、TLS、外部认证/存储、转发、Webhook、跨平台及系统浏览器交接分别继续验收。

[固定原版前审](../reviews/mailpit-service-pre.md) · [两套真实引擎和正式窗口](../evidence/macos/mailpit-service.md)
