# MySQL 与 MariaDB 普通服务实测

macOS arm64，标准用户。前审基线为 `c39c72d`，真实产品入口为 `201681f` 的 `AppContext::open` 和 IPC 路由。使用 Homebrew 中已有的 MySQL 9.6.0、MariaDB 11.8.8 和 12.3.2，以及 MacPorts 中的 MySQL 5.7.44。所有数据、临时客户端配置、socket 和服务子进程均归本次独立目录。四个引擎在每次验证中重新初始化。

```sh
FLYENV_TEST_SQL_BINS=/opt/homebrew/opt/mysql/bin/mysqld:/opt/local/lib/mysql57/bin/mysqld \
  cargo test --locked -p flyenv-application --test mysql_family two_series -- --ignored --nocapture
FLYENV_TEST_SQL_BINS=/opt/homebrew/opt/mariadb@11.8/bin/mariadbd:/opt/homebrew/opt/mariadb/bin/mariadbd \
  cargo test --locked -p flyenv-application --test mysql_family two_series -- --ignored --nocapture
FLYENV_TEST_SQL_PAIR=/opt/homebrew/opt/mysql/bin/mysqld:/opt/homebrew/opt/mariadb/bin/mariadbd \
  cargo test --locked -p flyenv-application --test mysql_family both_module -- --ignored --nocapture
```

| 观察面 | 验证 |
| --- | --- |
| 守护进程身份与工具 | 通过实际扫描、明确选行、配置、启动和停止路由进入。真实服务以选定的前台二进制执行。引擎子 PID、受管 PID 文件与内核 socket 对端一致后，私有客户端验证版本、数据目录及绑定的 TCP 端口。 |
| 四个系列 | 5.7.44、9.6.0、11.8.8、12.3.2 各从 TCP 客户端建库、建表、插入不同值。root 改密，`restartSaved` 后读回原值。关闭应用、从相同目录重新打开，重新扫描后用 `startVersion` 再次读回原值。 |
| 凭据与日志 | 两种错误凭据均拒绝。实际检查匿名用户或非 localhost root 账号数为零。管理员改密后依旧可探活。引擎命令行、错误/慢查询日志和公开目标 DTO 均不含内部随机探活凭据。 |
| 工具栏绑定 | 已扫描的其他行可读元数据；旧 target 配置读取和另一行的日志读取/清空被拒。保存使用旧 revision 或含未经允许的初始化指令均维持原文件。错误日志和实际打开的慢日志由不同 kind 标识。 |
| 失败与收尾 | 非空未知数据目录保持原字节，现存的外部 PID 记录保持不变，目录内指向其他文件的链接阻止启动。错误行发出的 stopVersion 保留当前 PID。MySQL 已绑定的端口使 MariaDB 启动失败且 MySQL 仍可执行 SQL。分配第二端口后，两者同时服务；独立关闭 MySQL，MariaDB 的 PID 与 SQL 读数保持，应用退出回收最后一个服务。 |

工具检查包括 `cargo clippy --locked -p flyenv-mysql-family --all-targets -- -D warnings`、多 manifest 静态负例、空根列出实际注册信息及 macOS 平台 NSH 锁文件的离线解析。独立后端工作树包含同批新增 Rust 注册；最终前后端声明核对和真实界面验收由集成提交执行。整仓 ohmyrust 严格门在该基线仍报告既有静态审计、依赖 deny 及无服务模块的 start 错误优先级；局部 Rust Clippy 通过。

本页验证普通 Unix 服务和配置，Windows/Linux 运行、账户管理 UI、数据库备份还原、数据大版本升级、共用网络主机访问及具名多实例另验。
