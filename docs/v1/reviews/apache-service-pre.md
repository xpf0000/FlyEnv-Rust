# Apache 普通用户服务前审

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，原生基线 6d50725。首段验收对象是选中的 Apache、私有配置、高端口 HTTP、真实日志及正常桌面入口。

| 原版入口 | 行为、历史修复与验收 |
| --- | --- |
| Apache/Module.ts、Index.vue、Config.vue、Logs.vue | 原版 Web Server 分组 asideIndex 为 1。原版有 Service、Versions、Config、Error Log、Access Log 和托盘。Unix 每个已选命令路径有自己的主配置及默认模板，共用 common/logs/error_log 和 access_log；Windows 的配置与两条日志按版本命名。版本与包管理按平台另行跟踪。 |
| fork/module/Apache/index.ts → allInstalledVersions、Launch.ts | Unix 寻找 apachectl/httpd，以真实版本响应启用。a9fe07d5 在 Linux 区分安装身份和实际 httpd/apache2，接受明确的 wrapper 目标、环境和同安装目录工具。首段探测直接可执行的 httpd / apache2，固定版本 banner、规范路径、当前扫描集合、轻量级文件身份和缓存；不能把目录名或同版本另一套 binary 当启动目标。复杂 Linux wrapper/envvars 应有同 ABI 真实环境验证。 |
| Unix _startServer、#resetConf、#handleListenPort | macOS/Linux 选中二进制及绝对私有 -f，运行前准备配置、PID 和日志。Unix -D FOREGROUND，进程启动与停止归属实际父进程。Windows -k start 和不同 PID/日志路径另验。Linux 低端口交给 Go Helper，契约的真实参数已有 linux_test.go 回归。96a8f0bf 收窄 macOS Helper 边界。 |
| static/tmpl/{macOS,Linux,Windows}/httpd.conf、apache.vhost、apacheSSL.vhost | 识别已选发行版的模块目录及 MPM；首段使用私有回环高端口、普通用户、应用自有文档根、两种原生日志。检查真实解析、端口冲突、配置失败、重启、初始 HTTP 和退出。禁止热读系统 httpd.conf 并按其默认监听启动。 |
| fork/module/Apache/Host.ts、Host/Index 与 PHP-FPM | 原版 Host 管 Apache 独立端口，支持 ServerName/ServerAlias、按站点目录的 HTTP/HTTPS、用户证书/私钥、Unix PHP-FPM 版本 socket 和 Windows TCP。更新、删除和共享端口需要保留其他站点，既有模板的 Auth/Directory 和日志行为须单列验收。首段不接入 Host.saveSite、不写系统 hosts。后续按明确的 PHP-FPM 身份和目标端口验收真实请求，仅生成模块所有的 Apache vhost 文件。 |
| 原生公共设施 | 缓存和扫描用 DiscoveryEnvironment、DiscoveryLayout、ScanControl、VersionCache；目录/文件用 ManagedDirectory、版本条件保存、增量日志；服务用 OwnedService、OwnedProcess、启动回执和已登记生命周期，清理只针对本次拥有的子进程。复用 ServiceManager、Conf、Log；菜单和 manifests 从模块声明发现。 |

## 已确定的差异

原版 macOS 默认配置及站点模板支持主机常规 HTTP/HTTPS；本段默认只绑定 127.0.0.1 的非特权端口。初始配置使用能由实际二进制解析的用户态监听与受管模板。系统 Apache 服务、默认全机配置、证书信任、Helper、外部站点根保持独立。Nginx 当前站点的 HTTP/SSL 字段不自动作为 Apache 端口。版本管理、静态下载、包渠道及其他操作系统分别验收。

## 已核对的本机能力

2026-12-11，macOS arm64，/opt/homebrew/bin/httpd -v 为 Apache/2.4.66 (Unix)，/usr/sbin/httpd -v 为 Apache/2.4.59 (Unix)，两者 -l 均报告 core、mod_so、http_core。Homebrew 在自身 lib/httpd/modules 提供动态模块，Apple 位于 /usr/libexec/apache2。作为后审输入，要求两套独立检查其版本、动态模块归属与配置，不以两份相同路径别名冒充两套安装。原版历史 a9fe07d5、ba4cb5c2、26f18f30 分别涉及 Linux 选择、模块自己的文件列表及模板。

独立前核另用两套真实 httpd 确认了 -t 通过仍可能无法绑定端口。重启应在停止旧服务前检查新端口。原版 #resetConf 的 -V、Timeout、Mutex、扩展模块和 IncludeOptional，以及无站点时 #handleListenPort 的行为，已在[正式范围](../modules/apache.md)逐项记录。
