# Typesense 已安装服务

Typesense 从搜索引擎组进入标准服务表。真实安装探测识别 29.1 和 30.2，支持这两版成功打印版本却返回退出码 1 的行为。正在运行的服务需要同一派生进程拥有 API 和 peering 两个回环监听，并以有凭据的版本响应完成确认。

共用 INI 支持实际可运行的本地选项。API 密钥在原生编辑、错误与清空回执中保留占位格式，私有配置使用 0600。两套真实发行分别验证鉴权、索引写入、读回、端口占用及候选启动失败后的索引保留。读取与清空日志要核对当前文件身份。索引目录以发行记录防止跨版本直接打开，首启失败遗留空目录标记的边界正在修正。

其他环境的 Static/Homebrew/MacPorts 安装、外部数据和集群、跨版本升级与 Windows/Linux 实机另有验收。

[固定原版前审](../reviews/typesense-service-pre.md) · [独立后审](../reviews/typesense-service-post.md) · [双版窗口实测](../evidence/macos/typesense-service.md)
