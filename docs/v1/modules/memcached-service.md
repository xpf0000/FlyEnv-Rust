# Memcached 普通服务

| 范围 | 首段验收 |
| --- | --- |
| MEM-INSTALL | 缓存及消息队列中的原生服务表，真实 `-V` 安装探测、目录及备注、手选版本、服务控制及启动组委派。规范路径和指纹确认工具身份。 |
| MEM-RUN | 前台 -P、详细日志和私有进程组。默认回环 11211、UDP 关闭，启动以 version 和 stats.pid 核对当前进程；配置重启遇到外部端口时保持旧服务与旧缓存。 |
| MEM-FILES | 新增每安装路径的启动选项文档，直接解析独立参数。显示和清空共享启动器已有的两个 stdout/stderr 日志。所有读写绑定当前选择和修订；更换二进制后先重新扫描。 |
| MEM-UI | 真实窗口完成选行、保存、检查、启动、查看日志、停止和重开；已选择且运行的服务面板与固定原版同状态截图对照。 |
| 剩余 | 原版 Versions 的具体内容、Homebrew/MacPorts 包来源行和 Windows 静态包安装，Linux/Windows 真机，SASL/TLS 等专用配置及非回环网络访问另验。原版没有选项文件或专属日志页，原生新增的三个页签覆盖本包工具。 |

[固定原版前审](../reviews/memcached-service-pre.md) · [macOS 实测及同状态截图](../evidence/macos/memcached-service.md)
