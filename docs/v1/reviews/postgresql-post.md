# PostgreSQL 双版本服务与文档后审

行为项 `postgresql.service-profiles`，审查人 visual。macOS arm64，生产窗口冻结版本 `d96517f`，后端初验版本 `110c2e3`，原版固定 `c39c72d`。对象是已安装 PostgreSQL 的服务、数据目录、配置与日志。见[原版历史及服务前审](postgresql-pre.md)、[生产接口与数据约束](../evidence/macos/postgresql-service.md)。

**结论**：macOS 已安装双版本、单实例监管及按安装绑定的配置和日志通过。

## 两个安装与单实例

- 通过正常侧栏和已安装表选择 Homebrew keg 中的 PostgreSQL 17.10、18.4，在临时应用根里逐个初始化。两次通过配置编辑器指定不同的回环端口，点击配置检查，再由对应行启动。各自的 `psql` 连接私有 0700 socket，核对 `SHOW server_version`、`postmaster.pid` 的数据目录与端口，写入不同的 SQL 标记。逐行停止后实际 PID 和监听消失。关闭再打开窗口，保留上次选择，两库重新启动后读回自己的标记。
- 单独给运行中的 17 配置写入 `max_connections = 42`。原 PID 退出、同一集群新 PID 就绪，SQL 实际读到 42。18 运行期间改选 17，目录操作禁用；配置页读到 17 文件第一行的专属标记，在编辑器保存后仅 17 的实际文件发生变化；日志页读到 17 的监听端口。期间 17 没有 postmaster，18 的 PID、配置字节和 SQL 标记保持一致。
- 独立执行 `postgresql_service` 的真实双引擎用例 1/1，验证私有自选目录、默认配置副本、目录版本冲突及保留既有文件、端口占用、过期资料目标、服务切换与未提交事务回滚、关闭再开。原生系统目录选择器的交互没有包含在本次自动化；允许选择私有 profiles 下目录的判断由 Rust 实测。

## 同一批数据上的原版和原生窗口

以英文、浅色截取 1200×800 点的各版本服务/配置/日志及 860×640 点的交叉状态。原版重放使用原始 PostgreSql/Index、ServiceManager、Config、Logs 和 Monaco。适配层提供这次正常窗口的两个安装、目录、选中/运行状态及当时的配置/日志文件。原版不会从此重放启动数据库。用原版的铅笔提交夹具目录，验证停止时可写回、任一实例运行时禁用。外壳预留侧栏宽度，截图左侧空白。18 日志在窄窗切回宽窗后截取，两端均沿用折叠侧栏。原版重放中的环境标记和行菜单未接系统状态。

| 同态 | 原版 Electron | 原生 AppKit |
| --- | --- | --- |
| PostgreSQL 17.10 | [服务](../evidence/macos/postgresql-parity/original-postgresql-17-service.png) · [配置](../evidence/macos/postgresql-parity/original-postgresql-17-config.png) · [日志](../evidence/macos/postgresql-parity/original-postgresql-17-log.png) | [服务](../evidence/macos/postgresql-parity/postgresql-17-service.png) · [配置](../evidence/macos/postgresql-parity/postgresql-17-config.png) · [日志](../evidence/macos/postgresql-parity/postgresql-17-log.png) |
| PostgreSQL 18.4 | [服务](../evidence/macos/postgresql-parity/original-postgresql-18-service.png) · [配置](../evidence/macos/postgresql-parity/original-postgresql-18-config.png) · [日志](../evidence/macos/postgresql-parity/original-postgresql-18-log.png) | [服务](../evidence/macos/postgresql-parity/postgresql-18-service.png) · [配置](../evidence/macos/postgresql-parity/postgresql-18-config.png) · [日志](../evidence/macos/postgresql-parity/postgresql-18-log.png) |
| 选中 17、运行 18 | [原版窄窗](../evidence/macos/postgresql-parity/original-postgresql-running.png) | [原生窄窗](../evidence/macos/postgresql-parity/postgresql-18-owner-with-other-selection.png) |

服务图在引擎运行期间截取。配置图在同一版本第一次保存、配置检查通过、启动前截取。日志在该版本就绪、读取后、停止前截取。原版重放采用相同的选中与运行标志。两版各自的 Monaco 配置和日志模型逐字校验所提供的文件。17 的配置/日志分别为 30932/1901 字节，SHA-256 前 16 位为 `4b3093ab40d51434`、`d05b90efffba3e2d`；18 的两份为 32633/561 字节，对应 `2e5b68aebeb68b7b`、`b4481520897838cf`。完整摘要由重放脚本写入输出目录。

原版目录标签、可打开路径和铅笔位于服务表头同一行。正常窗口另有初始化、选择目录、恢复默认（仅自定义目录时）以及运行时的 socket 行和表底 PID。原版 `Index.vue` 维护 `runningDataDir`，但目录显示的 getter 仍采用所选安装；原版窄窗在 18 运行时显示 17 的目录，新版明确采用活动实例的目录。原版 `Config.vue` 固定使用大版本默认目录，`Logs.vue` 优先采用所选安装的自定义目录；新版按已选安装及其受管目录绑定两类文档。

宽窗服务表均有版本、路径、备注、环境、别名、服务及行操作。窄窗原版保留这些列，路径较早省略；新版将表收为版本、路径、服务与行操作。新版选中行铺蓝底，运行行另有停止/重启与底部进程状态。此冻结版的长目录尾部会被省略，实际截图单看路径难以分清 17 与 18。可访问文本含完整路径。随后核对修订 `b362f9d` 的源码与[同一交叉状态的新版宽窗](../evidence/macos/postgresql-parity/fixed-directory-18.png)，表中 17 仍选中，18 在运行，目录标签直接标注 (18)，中间省略后仍看得到 `/postgresql18`。此补图由实施者另一轮正常窗口生成，我已独立查看。

配置比较从同一文件第一行开始。原版 Monaco 的注释是绿色、右侧有整份文件的缩略预览；原生配置编辑器显示灰色斜体注释，没有该缩略预览，右下增加搜索、检查和刷新。在日志视图，两端都有行号、折行和缩略预览，折行位置及每屏数量随字体和可用宽度而异。

原版公共表单独记录实例的运行状态与操作进行状态。已稳定运行 18 时其他行的 Start 可用，数据目录铅笔仍锁定。初次重放适配曾把活动实例误作进行中的操作；修订适配后用同批快照重新运行并断言 Start 可用，替换了三张原版运行图。相应冻结原生图中该行 Start 仍被禁用。

原版还有 Version 与 pgAdmin 入口，本轮产品和截图的覆盖范围为服务及文档。[原版停止状态的可编辑目录](../evidence/macos/postgresql-parity/original-postgresql-service.png)另有截图。Windows、Linux、外部已有数据库导入、操作系统文件管理器与 pgAdmin 均未实测。

## 重开后从运行行直接切换

在 `8b6a98c` 的独立正常窗口，两份私有数据目录各自保存了本 major 的 SQL 标记。重开后逐个启动读取。随后用配置页给目标 17.10 保存一个由夹具持续占用的随机回环端口，启动 18.4，直接点 17.10 的 Start。端口错误可见，18.4 的既有 PID 83350 继续执行 SQL，17.10 未产生 postmaster.pid。18.4 行保持选中，盘上 `preferences.json` 指向 18.4 的 pg_ctl。

释放该端口后，再次点 17.10。旧 PID 和 PID 文件退出，目标 PID 83418 实际读到 17 的 SQL 标记。17.10 行、盘上 bin 与运行实例一致。截图显示 17 的数据与 socket 目录、活动服务开关、底部 PID，18.4 行的 Start 仍可用。随后通过该行的 Stop 停止 17，确认 PID 退出。[直切后的正常窗口](../evidence/macos/postgresql-parity/postgresql-direct-switch.png)。

第一次运行发现 NSH 查询尚未出现的 Stop 会立即报错。用例现等待目标按钮存在且已启用，再检查进程和数据。这里检验的失败发生在停止旧实例前，尚未覆盖偏好写入失败或切换中断电。

## 复验

在仓库根运行，两个 `pg_ctl` 及旁边的 `postgres`、`initdb`、`psql` 需要存在。每次流程新建自己的临时数据根。原版读取从该次窗口导出的文件快照。

```sh
out=$(mktemp -d)
pg17=/opt/homebrew/opt/postgresql@17/bin/pg_ctl
pg18=/opt/homebrew/opt/postgresql@18/bin/pg_ctl
python3 tests/ui/verify-postgresql.py --pg-ctl "$pg17" "$pg18" \
  --screenshots-dir "$out/native" --original-fixtures "$out/input"
python3 tests/parity/verify-original-renderer.py --views postgresql \
  --original-checkout ../FlyEnv --postgresql-fixtures "$out/input" \
  --screenshots-dir "$out/original"
FLYENV_TEST_PG_CTLS="$pg17:$pg18" cargo test --locked -p flyenv-application \
  --test postgresql_service -- --include-ignored
```
