# Maven、Elasticsearch 与 MinIO 的发行归档

固定原版的共同来源为 `Base._fetchOnlineVersion`。请求只携带模块名、OS 和架构。三个模块各自生成本地缓存、目标目录和实际可执行路径。macOS arm64 按 `os=mac`、`arch=arm` 查询时，本机配置的代理路径对三个只读请求均返回 HTTP 403，返回目录与产物字段本轮未获在线证实。固定源码仍足以追溯旧客户端的请求和安装行为。

| 模块 | 原版入口和验收 |
| --- | --- |
| Maven | Java 内的 Maven 版本库包含静态包。原版区分 Windows `mvn.cmd` 与 Unix `mvn`，提平归档的发行根目录。真实 Apache 3.9.11 的 SHA512 和 `mvn --version` 已复跑。需保留用户选定 JDK，发布前确认二进制、归档摘要与目标目录。 |
| Elasticsearch | 版本页开放静态包。Unix 为 `static-elasticsearch-<version>.tar.gz` 和 `elasticsearch/v<version>/bin/elasticsearch`，Windows 是 ZIP 和批处理入口。官方归档包含实际 launcher、JDK、模块和库。验收需覆盖完整发行内容和合法目录边界，移除软件时需核实独立索引及用户数据归属。 |
| MinIO | 版本页有静态包与 Homebrew，MacPorts 隐藏。原版按目录 `minio-<version>` 和实际服务程序定位，Unix 安装后设置可执行位。目录提供方、归档格式、完整发行标记与可信摘要需用真实发行核对，现有两个已安装版本的业务证据见模块文档。 |

静态下载继续使用公共任务的取消、摘要核对、私有解包、原子发布和可信安装身份。错误、取消、网络目录恢复、重开后发现及精确卸载各自需要正常产品证据。独立复核仍在排队。
