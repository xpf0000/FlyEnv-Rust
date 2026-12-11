# MySQL 与 MariaDB 两类四版本原生窗口

2026-12-11，macOS arm64，正式 App.tsx 集成提交 `848f542`。测试操作在临时应用根、四个动态回环端口以及各自的私有 Unix socket。每个实际版本用与自身安装匹配的真实 SQL 客户端。

```sh
python3 tests/ui/verify-mysql-family.py \
  --mysql /opt/local/lib/mysql57/bin/mysqld /opt/homebrew/opt/mysql/bin/mysqld \
  --mariadb /opt/homebrew/opt/mariadb@11.8/bin/mariadbd /opt/homebrew/opt/mariadb/bin/mariadbd \
  --screenshots-dir /tmp/flyenv-mysql-family-native-final
```

- 按行选择并通过配置页保存端口、慢查询选项，真实引擎校验通过。正常窗口先同时运行 5.7.44 和 11.8.8，再同时运行 9.6.0 和 12.3.2。每组两套 SQL 连接和 PID 同时存在，端口分别为 49760、49762 及 49761、49763，查询核对自身版本、端口、套接字和数据目录。
- 每个实际客户端通过 TCP 验证连接身份、错误口令被拒，再经私有套接字各写同名数据库及表。四个实际 log 文件记录上游引擎就绪及测试 SQL。原生窗口分别打开错误日志和慢查询日志，用阅读工具跳到并核对实际文本。第一次试跑查找的目标位于可视区域之外，修订用真实搜索并按原生编辑器的折行核对。
- MySQL 5.7 和 MariaDB 11 在线保存 `max-connections = 66`，各自换代，旧 PID 退出，真实 SQL 返回新值。12.3 用已生成过的 `[mysqld]` 头部，11.8 用原版 `[mariadbd]`；启动、检查与日志均通过。两类新系列运行时选择旧系列，服务栏仍显示新系列套接字，活动进程保持。
- 停止后回收四个已知 PID。在第二个正常窗口中保留选中版本，并分别查回四份数据库的不同测试行。完整脚本退出 0。实际窗口截图和临时配置、错误/慢查询日志的同字节副本由上述参数输出。

`nsh check`、TypeScript、架构运行时、架构负例、共同调度及 Wire 通过。Wire 匹配 31 类 DTO、46 项专属方法。实际改管理员密码、拒绝外部 PID 并重启等另见[后端证据](mysql-family.md)。账号管理面板、备份还原、包来源、Windows 与 Linux 仍待对应入口实测。
