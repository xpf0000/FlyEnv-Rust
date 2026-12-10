# MongoDB 软件包目录和操作

MongoDB 的版本页声明 Homebrew 和 MacPorts 来源，使用模块自己的来源选择、读取缓存和模块安装列表。macOS 有两个来源及官方下载链接，Linux 有 Homebrew。没有明确选择的服务安装时，第一次扫描成功进入版本页。手动选择页签优先于晚到的扫描结果。

Homebrew 查询前先检查 mongodb/brew。用户按“添加官方 tap”并确认后，标准终端执行固定 tap。读取已有 tap 时遇到 Homebrew 信任拒绝，显示命令诊断。注册的两个公式族为 mongodb/brew/mongodb-community 和 mongodb/brew/mongodb-enterprise，包括其数字点分后缀，服务行逐项读取已安装版本。MacPorts 按服务包名和摘要查询，并显示 active 或 inactive 安装记录。

界面通过 terminal.catalogOpen 传递模块、来源、操作、名称和可用版本。Rust 在应用的包变更准入锁内重新读取该来源，验证最新的完整行、已安装状态及确认，再启动 PTY。回到已知会话时使用原来会话的所有者和编号。卸载 MacPorts 前的确认显示清理与 --follow-dependents 参数。系统 /opt/local 前缀通过交互 PTY 的 /usr/bin/sudo 调用固定的系统 port，自定义前缀按照当前用户执行。退出后分别刷新来源及安装列表，同时保留命令返回码和局部刷新错误。

[原版前审](../reviews/mongodb-sources-pre.md) · [Nginx 与 Redis 行操作接入前审](../reviews/package-row-actions-pre.md) · [平台验收](../evidence/macos/mongodb-sources.md)
