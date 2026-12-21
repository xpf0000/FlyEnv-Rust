# MySQL 与 MariaDB 普通服务

以下为普通服务初验时的记录。当前 MariaDB 服务入口、默认 socket、配置和管理以 [MariaDB macOS V1](mariadb.md) 为准。

[固定版原始流程、历史修复和四版实跑](../reviews/mysql-family-pre.md) · [macOS 后端验收](../evidence/macos/mysql-family.md) · [原生窗口](../evidence/macos/mysql-family-window.md)

| 行为 | 用户入口与受管边界 | 可复验结果 |
| --- | --- | --- |
| DB-INSTALL | `application.installed` 按两个注册项分别扫描前台引擎，通过本身的版本输出区分供应商。识别同一安装下的客户端与 MariaDB 初始化工具，支持目录偏好、备注、手选版本和按具体 bin 启停。 | 5.7/9.6 MySQL 和 11.8/12.3 MariaDB 四个真实 canonical bin 均返回；同名 MariaDB 兼容链接不成为 MySQL 候选。 |
| DB-PROFILE | 模块目录及 `data-X.Y`、`my-X.Y.cnf`、error/slow 日志均按品牌、主次版本绑定。同系列共享原版数据格式；打开文档的修订另含 bin、文件身份及完整版本。 | 更换系列后旧修订/日志无权修改新系列。私有数据、socket 和端口从真实 SQL 确认，同一根重开后表中行仍在。 |
| DB-INIT-AUTH | 空 profile 先在同文件系统的 0700 临时目录初始化。MySQL 使用 `--initialize-insecure` 仅生成初始文件，MariaDB 从单一 socket 管理员开始。后续阶段关闭 TCP 和二进制日志，通过私有初始化 SQL 设置原版初始管理员口令、建立独立无管理权限的探活账号。 | 提升为正式数据目录前，两个真实账户分别通过实际 SQL。管理员之外的 root 来源及匿名用户数必须为零。正式启动拒绝无密码及错误密码；用户改了管理员口令仍能正常重启。 |
| DB-START/STOP | 两种注册各有一份服务主管及 generation。前台子进程使用验证过的配置快照，TCP 为 127.0.0.1，默认 3306；MySQL X 额外监听关闭。短 Unix socket 位于该应用根对应的 0700 目录，重开地址稳定。 | PID 收据、服务 PID 文件、Unix peer PID、SQL 返回版本、端口及数据目录一致才发布 running。另一版本的停止请求、不属于该目录的数据、活动 PID、目录内外链及已占用的端口均可独立验证。 |
| DB-CONFIG/LOG | `ext.documentTarget({bin?})` 返回 `{series,kind,socket,errorKind,slowKind}`。显式 bin 可获取另一条可信安装的元数据；配置读/默认/保存、日志读/清空仍绑定当前选择。原版模板的 socket 和 datadir 显示实际私有位置。支持普通调优和慢查询开关，按实际引擎校验。 | 初次打开即可读模板，日志不存在时保留缺文件状态。修订陈旧或含不支持选项的写入保持原文件；用户保存的文档和日志 DTO 不包含探活凭据。 |

原版选用公共 `/tmp/mysql.sock`，普通启动和具名实例可能争用同一路径。当前 Unix 服务给每个应用根、模块和系列分配私有端点，用户可从 `documentTarget.socket` 查看和连接；默认端口仍为 3306，同开两个服务须先更改其中一个版本的端口。每份私有 profile 的初始 root 密码沿用原版，用户可通过数据库客户端更改；探活凭据以 0600 权限存放于其 0700 数据目录。前台服务只接受当前支持的普通选项以及分配的 socket 和 datadir，原版自定义任意路径、具名组、账号界面、备份恢复、升级、安装包来源和 Windows 服务分别跟踪。原版 safe wrapper 偏好的导入和 Linux 分布式软件布局仍待真实环境验证。

MySQL 与 MariaDB 的正常页面分别提供服务、配置、错误日志和慢查询日志。运行信息跟随实际拥有监听的安装，文档跟随所选安装。MariaDB 的默认模板使用原版 `[mariadbd]`，既有的 `[mysqld]` 文件也能继续打开、校验与启动。
