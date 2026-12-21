# COMPLETE — MariaDB macOS V1

范围为内置 mariadb，macOS 15.0.1 arm64，Homebrew 11.8.8、12.3.2，NSH 开发宿主。相邻原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，master 干净。新版起点 9cab0963c26ebe3c7f2094ef3a606770e83eab64，main ahead 79，保留已有 Tools、主题等改动。首次接入 6ff8c94b，修订后生产冻结 d712da1d0d05abea328713f0654d379d588f4487，测试和证据 0e333d86。最后仅更新清单及文档。

[断言](../migration/mariadb.json) · [独立前审](../reviews/mariadb-pre.md) · [独立后审](../reviews/mariadb-post.md) · [工程命令及复验原因](../evidence/macos/mariadb.md) · [SQL](../evidence/macos/mariadb-management.md) · [原版与 AppKit](../evidence/macos/mariadb-ui/README.md)

7 项 VERIFIED，27 条 PASSED。另沿用 [mysql-family.service-profiles](mysql-family.md) 的 S1，包含隔离初始化、认证、数据所有权、进程回收和日志文件。旧四页和普通服务仅有私有 socket 的结论已替换。旧合并清单两个 ID 按本表账号与备份映射，不重复计数。

| 队列 | 行为 | 断言与归属 |
| --- | --- | --- |
| DELTA | mariadb.entry | E1–5。正式五页、运行行、错误提示、双日志、启动组与托盘接入、MCP HTTP。每品牌独立 OwnedService，直接切版前先校验端点。|
| DELTA | mariadb.common | C1–3。VersionDocuments 按系列持有草稿，13 个字段，兼容 [mysqld]。新配置显式 3306 和 /tmp/mysql.sock，保留旧私有地址和手改配置。运行实例与下次启动分开，冲突不覆盖。|
| NEW | mariadb.packages | P1–5。复用 CatalogOperations、BrewUpdates 和 PTY。离页重挂，取消和退出后回收。仅 MacPorts 过滤低于 10.5 的版本，配对 -server。|
| NEW | mariadb.accounts | A1、DB-ACCOUNT.1–4。管理抽屉按点击行，Rust 独占操作锁校验 bin、服务代次及探活身份。同品牌同 X.Y 共享数据与私有管理记录。10.10.1 起提供 UCA 1400。|
| NEW | mariadb.reset | R1、DB-RESET.1–2。仅保存与实际重置分开，维护进程使用私有 socket、禁网络，验证 localhost 账户后恢复服务。|
| NEW | mariadb.backup | B1、DB-BACKUP.1–3。同安装 mariadb-dump 绑定活动 socket 和临时凭据文件，逐库发布，不覆盖已有文件。独立新实例导入用于检验。|
| NEW | mariadb.phpmyadmin | H1、DB-SITE。两入口共用 Host 的 phpmyadmin.test 查找，既有外部站提示，受管站校验运行 socket 与 inode。Transfer 取消回收，安装与站点保存独立，保留用户配置。|

独立 reviewer /root/pre、/root/post 通过。修复复用界面误指 MySQL、运行端点展示和缺 share 的 MacPorts 资源视图。运行窗口排除热重载。未改系统包、hosts、证书或全局 PATH。包写入为隔离管理器和真实 PTY，MacPorts 初始化为目录夹具；浏览器登录、系统托盘实际点击、输入法候选窗、强杀导出、发行包及其他平台未验。独立集群插件与 Windows ZIP 不在本目标。共享 Registry 的 web group order、全仓 fmt 及 ohmyrust audit 存在范围外失败，目标注册与改动文件通过。无开放目标断言，不启动其他模块。
