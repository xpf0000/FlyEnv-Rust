# 原版 MySQL 与 MariaDB 账户和备份调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `mysql-family.database-accounts` 和 `mysql-family.logical-backup`。本记录由实施代理调查，待独立前审。普通服务已有单独验收。[普通服务前审](mysql-family-pre.md)

| 原版调用链 | 行为及历史 |
| --- | --- |
| MySQL 和 MariaDB `Index.vue` 的服务行菜单 → `Mysql/Manage/index.vue` → `manage.ts` | 同一面板按选中安装的 `typeFlag` 路由。列表、密码记录、备注及备份目录按二进制路径读取原版设置。新增库和备份按所选安装启动服务后调用 fork。备份支持多选，目录选择取消结束该次调用。返回部分失败时仍显示结果并打开目录。 |
| 两 fork 的 `getDatabasesWithUsers`、`addDatabase` 和 `AccountSession.ts` | 从所选系列配置读端口；管理员访问本地实例。列表排除系统库，将库级完整授权和全局授权合并为每库可用账号。`b12e1355` 固定权限查询的校对，`4df146d3` 分开处理数据库标识符与账号值，`7f510231` 在专用连接移除 `NO_BACKSLASH_ESCAPES` 以保留反斜杠，其他 SQL mode 仍生效。已有账号由新增表单路径更新口令并保留库级授权。 |
| `Mysql/Manage/addDatabase.vue` | `7e39c2da` 加入可选校对规则，变更字符集清空选择。常规选项为 `utf8`、`utf8mb4`、`gbk`、`big5`。MySQL 8+ 的 `utf8mb4_0900_ai_ci` 和 MariaDB 10.10.1+ 的 `utf8mb4_uca1400_ai_ci` 有各自的供应商及版本条件。表单验证数据库名、用户名和口令。 |
| 两 fork 的 `backupDatabase` → `Mysql/DatabaseDump.ts` | `694e7ef8` 按所选安装找到兄弟 dump 程序和系列配置，把 `--defaults-file` 放在首位，以固定回环和配置端口连接。采用 UTF-8、一次事务和引擎专属参数。源代码通过独立子进程参数传递库名，口令通过该子进程环境传递。每个成功文件从目标内的私有 staging 发布；失败库返回对应错误并继续处理其他库。 |

## 实际原版复跑

```sh
python3 tests/parity/verify-original-mysql-family.py --management-original ../FlyEnv \
  /opt/homebrew/opt/mysql/bin/mysqld /opt/local/lib/mysql57/bin/mysqld \
  /opt/homebrew/opt/mariadb@11.8/bin/mariadbd /opt/homebrew/opt/mariadb/bin/mariadbd
```

Python 以真实二进制创建临时 0700 数据根、私有套接字及随机回环端口。Node 加载固定原版两 fork 的实际方法、`AccountSession`、`DatabaseDump`、`ForkPromise` 和版本比较，通过原版 mysql2 连接实际服务。夹具适配 Electron 外围导入和翻译；renderer 交互来自源代码核对。新增库指定 `utf8mb4_bin`，允许的反斜杠口令实际可认证，普通账号仅对自己的库有权限，换密后原口令被拒。服务器默认 SQL mode 保留 `NO_BACKSLASH_ESCAPES`，账户代码在独立连接内处理。三个备份目标中的一个特意不存在，另外两份 SQL 均发布，staging 被清掉。退出源服务后，每版把实际生成的 SQL 逐字节送入另一新实例同版本客户端，确认中文和 emoji 的数据可完整读回。

版本为 MySQL 9.6.0、5.7.44，MariaDB 11.8.8、12.3.2。默认实装方式下的 MySQL 9.6.0 SQL 带 `GTID_PURGED`。初次探针在源实例内的另一个 schema 导回时收到 MySQL 3546；单独新建同版本实例可直接导回原始 SQL。其余三版这批 SQL 未携带该语句。导回操作是测试探针验证实际导出物，原版管理面板提供的是导出入口。

独立审查需核对普通账号新增/更新与单独的维护型密码重置，确认原版列表、备注与已保存凭证如何映射到现有私有数据边界。备份需核对确定的归属实例、取消和独立错误、同秒同名文件的处理方式，以及用户选择的目标目录。当前仍待独立审查、正式 Rust/NSH 接入及其他平台验证。
