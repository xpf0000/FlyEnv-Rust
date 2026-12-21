# MariaDB 实机 SQL 与管理

原版 c39c72df，新版起点 9cab0963。macOS 15.0.1 arm64，Homebrew MariaDB 11.8.8 和 12.3.2。测试通过 AppContext 的正式扫描、配置、服务和模块请求，使用临时数据根、动态回环端口和同安装客户端，退出后回收。这里不覆盖 AppKit、浏览器登录、系统包变更和真实用户数据。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
a=/opt/homebrew/opt/mariadb@11.8/bin/mariadbd
b=/opt/homebrew/opt/mariadb@12.3/bin/mariadbd
export FLYENV_TEST_SQL_BINS="$a:$b"
export FLYENV_TEST_SQL_PAIR="/opt/homebrew/opt/mysql@8.4/bin/mysqld:$b"
cargo test -p flyenv-application --locked --test mysql_family -- --ignored --test-threads=1
FLYENV_TEST_MYSQL_BIN="$a" cargo test -p flyenv-application --locked --test mysql_management -- --ignored
FLYENV_TEST_MYSQL_BIN="$b" cargo test -p flyenv-application --locked --test mysql_management -- --ignored
FLYENV_TEST_MYSQL_BIN="$b" cargo test -p flyenv-application --locked --test mariadb_site -- --ignored
```

复验原因是默认套接字与可编辑路径改变，原 mysql-family.service-profiles 中私有套接字结论只适用于旧版。管理操作此前只开放给 MySQL。本次测试公共代码在 crates/application/tests/sql_server，断言分别位于上列同名 Rust 测试文件。

- mysql_management-61f7fad471a2c7ce，11.8.8 退出 0，3/3，45.62s。初次生产 Git blob lib 19c3cc9f、document cf9de5ed、discovery af9ccc70、management 9fa78cee、backup 0728f639、reset c1c051e5。
- DB-ACCOUNT.1–4 PASSED。新配置 [mariadbd]，去掉 port 与 socket 后 [mysqld] 兼容节返回默认 /tmp/mysql.sock。启动实用带空格的独立 socket，改文件后仍连运行端点。NO_BACKSLASH_ESCAPES 下建库、更新反斜杠口令、校对 utf8mb4_bin、下划线授权隔离、备注、撤权与删用户后清理、保存记录重开及符号链接防写均通过。
- DB-RESET.1–2 PASSED。错误保存口令拒绝读取与备份且不改真实 root，维护重置管理员及普通用户可登录，拒绝旧代次写入和重置探活账号。
- DB-BACKUP.1–3 PASSED。多库两成功、缺库 1049 与越界失败；错密 1045 脱敏、重复导出不覆盖、权限 0600、清理 staging，原件导入独立新实例读取中文与 emoji。未模拟强杀。
- mysql_family-400d5043331fca6c，DB-PAIR PASSED。MySQL 8.4 与 MariaDB 12.3 在隔离地址分别启动，先占端口与先占 socket 两个失败均保留 MySQL 查询能力，停 MySQL 后 MariaDB 仍可查询，退出后连接失败。
- 同一 mysql_family 实例退出 0，2/2，53.61s。DB-PROFILE、DB-CONFIG/LOG、DB-START/STOP 两系列均通过。动态回环端口与默认 /tmp/mysql.sock 在 SQL 读回；冲突修订、危险选项、非法路径、外来数据、活跃 PID、链接拒绝，错误和慢日志存在且无探活口令，管理员改密后重启、关闭重开数据可读。
- mysql_management-61f7fad471a2c7ce，12.3.2 退出 0，3/3，35.12s。DB-ACCOUNT.1–4、DB-RESET.1–2、DB-BACKUP.1–3 同样 PASSED。
- mariadb_site-3b5df6bdd50383c7，12.3.2 退出 0，1/1，30.69s。DB-SITE PASSED。取消未发布目录，重试真实上游 phpMyAdmin 5.2.3 并校验、复用，绑定真实运行 socket 与 inode 守卫，用户自改配置拒绝覆盖。三个入口 rustfmt --edition 2024 --check 通过。
