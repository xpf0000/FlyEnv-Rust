# Elasticsearch

搜索引擎 → Elasticsearch 的顶栏依次为服务、版本管理、elasticsearch.yml、jvm.options、log4j2.properties 和日志。版本文字展示当前选择，启动另一行才切换。无有效选择首次进入版本管理。macOS 仅 Static，原目录为 `app/elasticsearch/vV`，缓存文件为 `server/cache/static-elasticsearch-V.tar.gz`。受管删除会复核安装位置与二进制身份，含索引的 data 受保护。

原包探测启动器、同版主 JAR 和发行自带 JDK。解包阶段禁止通用链接，完成普通文件写入后只还原 JDK legal 中指向相邻 java.base 同名文件的许可链接。macOS 8.19.27 实测保留 JDK 签名。官方 9.6.0 和 8.19.27 分别通过运行时、账户、HTTP 与 transport TLS、索引重开验证。

发行配置从本安装的 config 读取。启动目录为 bin，传递 ES_HOME、ES_PATH_CONF 与模块 PID 文件，前台观察五秒并核实进程。没有额外 HTTP 前置请求。普通编辑保留已有认证和 TLS，外部数据或日志目录遵守原有归属保护。只停止受监管进程组，未按 PID 文件直接发信号。保留私有 launcher.log 用于启动诊断。因 JVM 关闭可能超过 30 秒，普通停止仍等 60 秒。超时后可对存活的原实例重试。

旧版 Rust 明确初始化过的私有开发配置继续使用受保护的回环及进程检查，保留其索引和失败恢复。正常发行目录没有开发模式开关。仅在整个 config 目录缺失且没有既有私有配置时，保留本轮起点的手动授权入口。实测取消不会生成数据库，确认后仅在独立私有目录创建模板。[既有开发节点](../evidence/macos/elasticsearch-service.md) · [认证基线](../reviews/elasticsearch-auth-pre.md)

探测失败行保留原版错误提示、备注和更多操作。显式启动组可按路径保留没有版本号的候选。已保存的路径仍在时，启动失败按组内的继续策略处理。未验证的程序不能启动、抢占当前服务或改写环境。配置保存后如需重启，按每次成功写入等 800 毫秒，手动操作与换代会取消旧请求。

[本轮范围和复现](../evidence/macos/search-engines/README.md) · [窗口与系统结果](../evidence/macos/search-engines/elasticsearch/checks.md) · [逐项反查](../evidence/macos/search-engines/elasticsearch/parity.md)
