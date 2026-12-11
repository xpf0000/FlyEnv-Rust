# MySQL 与 MariaDB 普通服务后审

行为项 `mysql-family.service-profiles`，独立审查人 visual，macOS arm64。原版固定 `c39c72d`，首先审查 Rust `201681f`，正常窗口与修订后的配置兼容性对应 `848f542`。使用已有 MySQL 5.7.44（MacPorts）、9.6.0（Homebrew）和 MariaDB 11.8.8、12.3.2（Homebrew）。数据库、凭据、日志、socket 及进程全归本轮临时应用根。[原版历史与普通实例前审](mysql-family-pre.md)。

**结论**：普通实例的四版服务、跨品牌并行、独立数据及配置和日志在 macOS 通过。

## 身份、凭据与停启

- 安装表用绝对守护程序得到实际版本，启动前重新核对同一个安装前缀内的守护程序、客户端及 MariaDB 初始化器的文件身份。受管数据使用品牌及 major.minor 区分。MySQL 和 MariaDB 各自有服务主管与代数。
- 初次认证在私有 0700 staging 进行。MySQL 首次初始化文件、MariaDB 建立 socket 管理员后，使用关闭 TCP 的临时实例完成初始认证，再发布数据目录。正常运行时由受管子 PID、PID 文件、私有 socket 的内核 peer PID 及经认证的 SQL 版本、端口、datadir 核对就绪。健康账户通过单独的 0600 凭据工作。
- 独立路由用例在每一版实际查询健康账户的 `SHOW GRANTS`，验证唯一一项为 USAGE；数据目录 0700、凭据 0600，服务端命令行、公开目标、两类日志均不含该随机凭据。空密码和错误密码被拒。各库以 SQL 改管理员密码后，按已保存配置与正确 generation 重启，同一表的数据保留、旧密码失效，探活仍成功。这里的改密经数据库客户端完成。
- 测试还验证其他行的停止、过期文档令牌、未知数据、已占用端口及外部 PID 记录。MySQL 与 MariaDB 争用同一回环端口时保留前者，分别分配端口后两者同时运行。独立停止一个，另一个仍以原 PID 完成 SQL。正常窗口检查各自的有效进程、监听和 socket；重开应用后四个 profile 都能读回各自写入的行。
- 原版 MariaDB 的 `Config.vue` 生成 `[mariadbd]`。初版 Rust 只接受 `[mysqld]`，修订版恢复原版默认值，并继续支持此前生成的配置。正常窗口分别以 `[mariadbd]` 启动 11.8、以 `[mysqld]` 启动 12.3。MySQL 两版使用 `[mysqld]`。

独立后端运行三组均通过。正常窗口首次复验发现原脚本只等待 Start 按钮出现，停止中该按钮已经显示但被禁用。改为同时等待按钮存在且可用，再立即断言 OS 进程、PID 文件和回环监听均已退出，四版和同根重开均通过。

## 原版与正常窗口

原版在隔离 Electron 内实际挂载 Mysql/Index.vue、MariaDB/Index.vue、公共 ServiceManager、两个品牌的 Config.vue 和 Logs.vue。安装行和运行/选中状态来自同次正常测试，提供同目录名及一致的配置与日志快照。原版 PhpMyAdmin、管理弹窗及系统服务动作没有运行。原版左侧预留侧栏宽度，原生为完整的 App.tsx。

原版两族按 major.minor 打开 `my-X.Y.cnf`，错误日志与慢查询日志则在各自品牌目录共用 `error.log`、`slow.log`。原生把两类日志再按系列分开。重放把原版所要求的固定文件名映射到该版本截图时的字节，完整 Monaco 模型分别与正常窗口的 12 份快照校验，在对应错误日志和慢日志上定位相同 SQL 标记。两端均使用英文浅色、1200×800 点。本次截图未检验窄窗或深色。公共表的备注、别名及环境状态在原版夹具中为空，未用来判定这些功能。

| 版本 | 运行页 | 配置 | 错误日志 | 慢查询日志 | 选中另一行 |
| --- | --- | --- | --- | --- | --- |
| MySQL 5.7.44 | [原版](../evidence/macos/mysql-family-parity/original-mysql-5.7-service.png) · [原生](../evidence/macos/mysql-family-parity/mysql-5.7-service.png) | [原版](../evidence/macos/mysql-family-parity/original-mysql-5.7-config.png) · [原生](../evidence/macos/mysql-family-parity/mysql-5.7-config.png) | [原版](../evidence/macos/mysql-family-parity/original-mysql-5.7-error-log.png) · [原生](../evidence/macos/mysql-family-parity/mysql-5.7-error-log.png) | [原版](../evidence/macos/mysql-family-parity/original-mysql-5.7-slow-log.png) · [原生](../evidence/macos/mysql-family-parity/mysql-5.7-slow-log.png) | — |
| MySQL 9.6.0 | [原版](../evidence/macos/mysql-family-parity/original-mysql-9.6-service.png) · [原生](../evidence/macos/mysql-family-parity/mysql-9.6-service.png) | [原版](../evidence/macos/mysql-family-parity/original-mysql-9.6-config.png) · [原生](../evidence/macos/mysql-family-parity/mysql-9.6-config.png) | [原版](../evidence/macos/mysql-family-parity/original-mysql-9.6-error-log.png) · [原生](../evidence/macos/mysql-family-parity/mysql-9.6-error-log.png) | [原版](../evidence/macos/mysql-family-parity/original-mysql-9.6-slow-log.png) · [原生](../evidence/macos/mysql-family-parity/mysql-9.6-slow-log.png) | [原版](../evidence/macos/mysql-family-parity/original-mysql-9.6-other-selection.png) · [原生](../evidence/macos/mysql-family-parity/mysql-9.6-other-selection.png) |
| MariaDB 11.8.8 | [原版](../evidence/macos/mysql-family-parity/original-mariadb-11.8-service.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-11.8-service.png) | [原版](../evidence/macos/mysql-family-parity/original-mariadb-11.8-config.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-11.8-config.png) | [原版](../evidence/macos/mysql-family-parity/original-mariadb-11.8-error-log.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-11.8-error-log.png) | [原版](../evidence/macos/mysql-family-parity/original-mariadb-11.8-slow-log.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-11.8-slow-log.png) | — |
| MariaDB 12.3.2 | [原版](../evidence/macos/mysql-family-parity/original-mariadb-12.3-service.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-12.3-service.png) | [原版](../evidence/macos/mysql-family-parity/original-mariadb-12.3-config.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-12.3-config.png) | [原版](../evidence/macos/mysql-family-parity/original-mariadb-12.3-error-log.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-12.3-error-log.png) | [原版](../evidence/macos/mysql-family-parity/original-mariadb-12.3-slow-log.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-12.3-slow-log.png) | [原版](../evidence/macos/mysql-family-parity/original-mariadb-12.3-other-selection.png) · [原生](../evidence/macos/mysql-family-parity/mariadb-12.3-other-selection.png) |

原版 `ServiceManager/setup.ts` 的整列锁只覆盖转换中的操作。已稳定运行一个系列时，另一行仍可启动。重放直接断言运行行的 Stop 和已停行的 Start 均可用。原生 `848f542` 的公共表在该状态禁用另一行的 Start；此版本的交叉截图记录实际差异。

配置页的原版 Monaco 有右侧缩略预览，原生 INI 页可用搜索与配置检查；两端都有真实行号。两种日志在两端均可见行号、缩略预览、折行及相应匹配位置，受字体与折行策略影响，每屏行数不同。

原版表头包含 phpMyAdmin，行菜单有数据库管理。MySQL 另有 Group 页；两族均有版本目录和 INI 常用设置表单。此服务段采用正常安装表、运行 socket、配置编辑/检查、错误与慢日志，保留公共系统控件的视觉差异。具名组、账号管理 UI、备份恢复、自动升级、软件源和 Windows/Linux 真实系统均不在本段独立验收范围。

## 稳定运行时直接切换系列

在 `8b6a98c`，两族的正常安装表均能在旧行保持运行时直接点另一行的 Start。独立复验先在重开的正式窗口给目标系列保存一个由夹具持续占用的随机回环端口，再启动旧系列。点击目标行后，窗口显示对应端口的绑定错误。旧行继续选中，盘上 `preferences.json` 仍指向旧 bin，原 PID 和该系列的 SQL 数据均可查，目标系列没有产生 PID 文件。

释放占用后，再次点击同一行。MySQL 从 5.7.44 的 PID 81023 切至 9.6.0 的 PID 81120；MariaDB 从 11.8.8 的 PID 81246 切至 12.3.2 的 PID 81341。两次均验证新行选中、盘上选择更新、旧 PID 文件与监听释放，以及新实例读取该系列自己的测试行。截图中运行行提供停止和重启，已停行提供启动，底部 PID 与各自进程一致。[MySQL 直切](../evidence/macos/mysql-family-parity/mysql-direct-switch.png) · [MariaDB 直切](../evidence/macos/mysql-family-parity/mariadb-direct-switch.png)。

本次覆盖的失败发生在旧实例停止前。目标启动后的偏好写入失败、切换中途失电尚未实测。

## 复验

```sh
out=$(mktemp -d)
mysql57=/opt/local/lib/mysql57/bin/mysqld
mysql96=/opt/homebrew/opt/mysql/bin/mysqld
maria11=/opt/homebrew/opt/mariadb@11.8/bin/mariadbd
maria12=/opt/homebrew/opt/mariadb/bin/mariadbd
python3 tests/ui/verify-mysql-family.py --mysql "$mysql57" "$mysql96" --mariadb "$maria11" "$maria12" \
  --screenshots-dir "$out/native" --original-fixtures "$out/input"
python3 tests/parity/verify-original-renderer.py --views mysql-family \
  --original-checkout ../FlyEnv --mysql-family-fixtures "$out/input" --screenshots-dir "$out/original"
FLYENV_TEST_SQL_BINS="$mysql57:$mysql96" cargo test --locked -p flyenv-application --test mysql_family two_series -- --ignored
FLYENV_TEST_SQL_BINS="$maria11:$maria12" cargo test --locked -p flyenv-application --test mysql_family two_series -- --ignored
FLYENV_TEST_SQL_PAIR="$mysql96:$maria12" cargo test --locked -p flyenv-application --test mysql_family both_module -- --ignored
```
