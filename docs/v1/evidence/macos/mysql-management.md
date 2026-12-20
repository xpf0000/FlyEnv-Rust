# mysql 账户与备份 · macOS 15.0.1 arm64

对应 [前审](../../reviews/mysql-pre.md) 和 [原版 SQL 对照](../../reviews/mysql-family-management-pre.md)。Rust 起点 a7fd953a，本次 management.rs、accounts.rs、backup.rs、reset.rs Git blob 分别为 a34a80da、195e40a4、860dd0d3、7334b1ec，依赖本次 SqlModule 注册与安装指纹。直接通过 flyenv_application::AppContext 生产请求，临时应用根、受管服务、动态回环端口、私有 socket，未使用现有数据库。普通服务旧证据仍按原索引。

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cargo clippy -p flyenv-mysql-family --all-targets -- -D warnings
FLYENV_TEST_MYSQL_BIN=/opt/homebrew/opt/mysql/bin/mysqld cargo test -p flyenv-application --test mysql_management -- --ignored manage_owned_server
FLYENV_TEST_MYSQL_BIN=/opt/local/lib/mysql57/bin/mysqld cargo test -p flyenv-application --locked --test mysql_management -- --ignored
```

- Clippy 退出 0。初始 cargo check 拾取 MacPorts Rust 1.86，按 README 恢复 PATH，并修正随机数 API、补齐目录状态字段后编译。
- MySQL 9.6.0，manage_owned_server PASSED，24.62s，退出 0，测试二进制 mysql_management-61f7fad471a2c7ce。测试 Git blob a7c51892，后因备份诊断、取消和跨代断言变更重测。
- DB-ACCOUNT.1 目标拒绝系统库和非法名称，开启 NO_BACKSLASH_ESCAPES 的实例重复建库更新账号，原口令拒绝、反斜杠新口令可登录，校对 utf8mb4_bin，demo_one 的授权不会匹配 demoxone。
- DB-ACCOUNT.2 仅列三份业务库，直接授权优先全局 root，保存备注、目录和显式取密，列表不含口令。错误保存值使列表失败，真实 root 原口令不变。
- DB-RESET.1 保存错误 root 后确认可经独立无 TCP 维护进程恢复密码，旧 generation 请求被拒绝，普通账号重置后可认证，配置重启后列表一致。
- DB-BACKUP.1 两个库成功、缺库及路径注入独立失败。新实例直接执行原件后读回中文及 emoji，避免在源库上回灌 GTID。
- 管理设置沿数据归属按私有 X.Y 系列落盘，0600 明文，不进入普通快照。仅显式取密返回口令。备份使用同安装经指纹核验的 dump、首参私有 client 默认文件与已验证实例 socket，单事务、utf8mb4、无 tablespaces，8+ 禁列统计。文件名时间为 Unix 秒，碰撞保留已有文件。未测跨平台、外部数据导入、应用强退期间的数据库维护，Finder 与原生交互另计。

### 增量验收

- 最终测试 Git blob 0322f83d。DB-BACKUP.2 针对 backup.rs 初版 9cedc553 仅显示退出码的问题补脱敏数据库错误码，补发布前取消检查。DB-RESET.2 追加同一实例过期代次拒绝 saveMark、savePassword、resetPassword。MySQL 5.7.44 首跑 manage_owned_server 和 protected_records_and_no_clobber 均通过，退出 0，23.44s。
- 5.7 DB-BACKUP.3 重复导出同一库，首份保留，第二份报错，0600 且无 staging 残留。DB-ACCOUNT.3 私有设置文件外链被拒，外部文件内容不变，正常设置为 0600；拒绝备份到受管目录、空表选择以及重置探活用户，PID 不变。应用关闭并重新打开后停服状态下取回已保存的独立测试值。
- 取消路径源码核查：flyenv_platform::command::isolated_output 每次监督检查运行 check_active，调用结束发布前复核。未模拟实际导出中杀宿主。连接默认文件由 tempfile 的 Unix NamedTempFile 默认以 0600 创建，置于 0700 私有临时目录。文件发布和设置文件的实际权限由上述测试读取。
- MySQL 9.6.0 以同一测试二进制（SHA-256 2cd852e450d69d70565f3186fa277ed502838b5837877c36cb3f36896715deda）和上述命令增加 `--locked` 复跑 manage_owned_server，20.81s 退出 0。两个版本均验证缺库 1049 与认证错误 1045，结果不含测试口令。针对诊断代码修改后的 clippy 加 `--locked` 退出 0。

### DB-ACCOUNT.4 后审增量

11b26e8d 上新增 account_reconciliation，9.6.0 真机确认同库第二次授权后备注由“保留”变为空。accounts.rs (blob 79abc0e7) 改为只更新库关联账号。清理分支对照原版 manage.ts 的 users.length，空用户结果保留密码和备注。测试文件 blob 73dfabf1。

- `FLYENV_TEST_MYSQL_BIN=/opt/homebrew/opt/mysql/bin/mysqld cargo test --locked -p flyenv-application --test mysql_management -- --ignored account_reconciliation` 通过，8.12s。同一二进制 mysql_management-61f7fad471a2c7ce 以 /opt/local/lib/mysql57/bin/mysqld 实测 5.7.44，7.72s 通过。验证同账号重复授权、换授权账号保留备注、撤销部分权限回落至完整授权者、仍存在的账户保留密码、删账户清除其密码、删库重建无旧备注。只在独立临时数据根建删测试对象。
- `cargo test --locked -p flyenv-mysql-family account_reconciliation` 通过。空用户集合由单元用例输入，没有在真实服务器删除管理员。`cargo clippy --locked -p flyenv-mysql-family --all-targets -- -D warnings` 退出 0。
