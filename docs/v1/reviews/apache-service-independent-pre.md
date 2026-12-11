# Apache 普通服务独立前核

对照 `c39c72d` 的 `fork/module/Apache/{index,Launch,Host}.ts`、五个主页签和前审 `5fc952d`。以普通用户分别运行 `/opt/homebrew/opt/httpd/bin/httpd` 2.4.66 及 `/usr/sbin/httpd` 2.4.59。各自使用同发行版的 mpm_event、unixd、authz_core、log_config、dir 动态模块，`-d <临时根> -f <私有文件> -t` 通过，`-D FOREGROUND` 提供真实 HTTP 200；PID 文件等于直接子 PID，访问日志含 200，两进程均通过 TERM 回收。

两个引擎在候选 Listen 的端口已被外部 TcpListener 占用时仍返回 Syntax OK。运行配置重启不能只依赖 -t：作者已在开发树为新端口保留监听至替换边界，并报告 2.4.66/2.4.59 的实际重启回归。独立前核证实端口现象，最终产品窗口与正式修订由后审验收。

固定原版 Unix 首次使用所选 binary 的 -V / SERVER_CONFIG_FILE，原配置派生 Timeout 120，按条件加 Mutex posixsem、解注释 headers/deflate/proxy/proxy_fcgi/ssl/access_compat/rewrite，并加管理的 IncludeOptional。既有配置若含 Define SRVROOT，将当前文档和默认副本同时写回。没有 Host 记录时 #handleListenPort 直接返回；有 Host 时才重写 vhost Listen、User、Group 及原/新标记段。原版明确分开 Linux 包装器的选择身份、可执行文件和环境。本首段的最小高端口模板、Linux wrapper/envvars、完整派生默认、Host/TLS/PHP 收口和 Windows 启停应分别标明。
