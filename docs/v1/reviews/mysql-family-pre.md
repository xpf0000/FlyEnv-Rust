# MySQL 与 MariaDB 普通服务前审

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，产品基线 `6d86df9`。MySQL 和 MariaDB 独立注册为 `mysql`、`mariadb`，数据库侧栏顺序 6、7，各有一份服务偏好及普通实例。MySQL 的 Group 是另一个实例管理入口。本次准入 Unix 普通前台实例、安装表与实际登录。系统服务、软件安装、数据库管理、备份、密码重置、命名组、复制及数据大版本升级独立验收。

| 行为 | 固定版入口/历史 | 首段判据 |
| --- | --- | --- |
| DB-INSTALL | `src/fork/module/Mysql/index.ts::allInstalledVersions` 在 Unix 发现 mysqld_safe，探测同目录 mysqld -V，并排除 MariaDB；`Mariadb/index.ts` 从 mariadbd-safe 找 mariadbd。包含自定义目录和 MacPorts /opt/local/lib/{mysql*,mariadb*}/bin。Windows 发现 .exe；MariaDB 压缩包还兼容旧嵌套结构，在线/Port 10.5+ 才具备相应命名命令集。 | 使用两个独立 owner，按实际供应商品牌、可信扫描结果、兄弟文件身份绑定。普通命令启动前台 daemon，而旧偏好/组若用 safe wrapper 路径，应有明确兼容或迁移。 |
| DB-PROFILE | 两个 fork、各自 Config.vue、Logs.vue 均按 major.minor 命名 my-X.Y.cnf、data-X.Y，PID、error.log、slow.log 由各模块共用。原版可编辑 port/socket/innodb/cache 等；5.x 的 query_cache_size 和新引擎不通用。 | 每个模块一个活动 owner；跨 minor 或两模块使用独立私有数据。配置、日志、保存/重启用完整 bin+version 与受管文件身份；保持数据库内用户自己的数据。 |
| DB-INIT-AUTH | MySQL 根据安装包和工具选择 install_db 或 --initialize-insecure；MariaDB 明确找 mariadb-install-db/mysql_install_db，Unix 使用 normal root 认证。空配置绑定 loopback、3306，Unix 旧 socket /tmp/mysql.sock。初始化后以真实客户端设置 root 默认密码。#773 的历史脚本见 `885e2c2b^:scripts/mysql-init-password-port-test.ts`，已恢复并对固定源码通过。 `8b24415a` 和 `0c5d79cb` 修复客户端与服务端应使用该版本配置指定的 socket/端口；`96a8f0bf` 中的 `MacPortsResources.ts` 保留 MacPorts 安装目录，使用私有视图解决旧工具缺少 share。 | 首次初始化只在新建、受管目录执行。SQL 账号 root 的首次口令按原版定为 root；数据对外监听前在私有阶段完成，密码不经 argv/报告。连接同时核对真实服务 PID、实际 datadir、端口和品牌版本。进程退出和凭据初始化任何一步失败均不能误删既有目录。 |
| DB-STOP | 原版普通实例通过精确 defaults-file 参数区分同 bin 的 group；Windows 结合工具绝对路径、PID 创建身份、当前 stop 快照及真实原生 shutdown。独立的 mariadb-stop-test.ts 在本 macOS 实跑为 skipped，其可选真机部分要求 .exe。Unix 启动前台 mysqld/mariadbd，普通账号权限即可。 | 复用 OwnedService，保持单一主管、明确 generation 与精确子进程。错误版本、外部 PID、端口占用、校验失败都不能停止他人的实例。收尾后真实 SQL 重开查询；私有 TLS/加密兼容策略须由相应版本实测。 |
| DB-ADMIN | AccountSession.ts、DatabaseDump.ts 与管理面板另有创建库、账户、校对规则、备份和还原。 `7f510231`、`ac1285c3`、`4df146d3` 涉及密码/字符集和 SQL 参数化，`fa020056`、`694e7ef8` 涉及备份进程、凭据及按实例配置读端点。维护专用 socket 与 skip-grant-tables 只属密码救援流程。 | 此段覆盖认证正常服务及拒绝错误登录。不得借普通实例入口开启跳过授权、接管系统数据库、导出密码或宣称已覆盖账户管理、旧数据迁移与备份。 |

## 普通用户实机

```sh
python3 tests/parity/verify-original-mysql-family.py \
  /opt/homebrew/opt/mysql/bin/mysqld \
  /opt/homebrew/opt/mariadb@11.8/bin/mariadbd \
  /opt/homebrew/opt/mariadb/bin/mariadbd \
  /opt/local/lib/mysql57/bin/mysqld
```

该脚本沿用两个原版各自的初始化/前台二进制和版本配置布局，仅使用新建临时目录、私有 Unix socket、临时回环端口、各自的真实 SQL 客户端。先仅启用私有 socket 初始化账户，再对非默认 TCP 端口验证登录、当前版本与真实 datadir，最后重开实例查询原行。本机已有 9.6.0 和 5.7.44 MySQL，11.8.8 和 12.3.2 MariaDB。应用级实现仍须复跑正常 Rust 路由、错误身份、外部端口争用、配置修订和退出收尾；Windows/Linux 另验。

macOS arm64 原版参数实跑通过 MySQL 9.6.0、5.7.44 和 MariaDB 11.8.8、12.3.2。逐个以空私有目录初始化，通过私有套接字设置初始凭据，用 loopback TCP 创建表、写入 7，终止受管进程后重开，以套接字读回 7，并验证无密码被拒。命令为 `python3 tests/parity/verify-original-mysql-family.py /opt/homebrew/opt/mysql/bin/mysqld /opt/homebrew/opt/mariadb@11.8/bin/mariadbd /opt/homebrew/opt/mariadb/bin/mariadbd /opt/local/lib/mysql57/bin/mysqld`。
