# Apache 普通用户服务

Web Server → Apache 提供已安装版本、私有主配置、错误日志和访问日志。每个版本选择绑定到已扫描的真实 httpd 或 apache2。模块共用公开的扫描缓存、版本偏好、服务表、文档与日志控件，以及普通用户进程监管。点启动前会调用选定二进制检查私有配置，并等待实际 PID 和专属 HTTP 回执。

应用初始使用 127.0.0.1:18089。用户可在配置页编辑高端口 Listen 及 LogLevel。每个实际二进制有独立配置，访问/错误日志共用。保存后重启使用服务代次；新端口被占时原服务仍可访问。用户手动停止或退出时回收本实例和工作进程。[前置审查](../reviews/apache-service-pre.md) · [正常入口与真实 HTTP 验收](../evidence/macos/apache-service.md)

## 后续范围

原版 Unix 的 #resetConf 用选中 bin 的 -V 读取 SERVER_CONFIG_FILE，按其内容调整 ServerRoot、Timeout 120、Mutex posixsem、proxy/SSL/headers 与 IncludeOptional，并维护按命令路径 MD5 命名的实际配置和备份。原生首段在本应用根按规范二进制路径的 SHA-256 保留监听配置，生成本次启动专用 httpd.conf，按安装位置及 -l 解析必须的原生模块。配置页的默认模板来自版本化应用模板。既有第三方 httpd.conf、原版 MD5 主配置导入和任意 Apache 指令尚未迁移。

原版 #handleListenPort 在没有站点时保留原有 Listen/User/Group；本段从私有回环监听开始。Host 的普通网站可配置独立 Apache HTTP/HTTPS 高端口、名称与别名、证书及所属 PHP-FPM。不同虚拟主机可共用一个监听，Nginx 拥有自己的端口。配置变更先检查语法、证书公钥配对及新的高端口。站点运行配置按代次保存于应用数据根，站点日志按稳定 ID 区分。详见[站点验收](../evidence/macos/apache-host-sites.md)。复杂 Linux wrapper、envvars、其他 MPM/安装布局、Linux 低端口授权、Windows service、来源管理及静态安装仍需各平台证据。
