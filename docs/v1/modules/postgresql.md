# PostgreSQL 服务与数据目录

对照固定原版 `src/fork/module/Postgresql/index.ts` 和 `src/render/components/PostgreSql`。安装探测以精确 `pg_ctl` 及同一前缀的服务、初始化、SQL 客户端为准。正常页面、侧栏和启动组共用前台进程监管。切换版本先确认上一实例退出，每个 PostgreSQL 数据格式沿用自己的数据库。[原版调查](../reviews/postgresql-pre.md)

服务页显示正在运行的实例实际使用的数据目录与 Unix 套接字。停机时跟随已选行，可在私有根选择同数据格式目录或显式初始化，再设置配置端口。配置和日志跟随当前所选目录，两者的读写均校验目标身份。运行中选择另一行时，配置和日志仍按所选行打开，运行信息仍指向实际进程。初始化、端口校验和独立停止通过两个真实版本验收。[后端](../evidence/macos/postgresql-service.md) · [原生窗口](../evidence/macos/postgresql-window.md)

版本页接入 Homebrew 和 MacPorts。macOS 系统目录只读，受控终端核对安装和卸载，已创建的数据库文件保留。[软件源实测](../evidence/macos/postgresql-package-sources.md)

旧状态查询晚于一个新实例启动返回时，由已持有服务操作锁的流程收尾。两份真实测试数据库复现过新实例仍能执行 SQL、Restart 却报 `inUse` 的竞态。修复后重启和读回均通过，新增修订待独立复核。[并发回归](../evidence/macos/postgresql-status-retirement.md)

剩余原版范围包括 pgAdmin、扩展、外部数据目录、Windows 静态包和服务。Linux 的入口与 Unix 共享，尚待实机验收。当前没有执行跨 major 自动转换；原版真实 `pg_upgrade --copy` 的结果及前提列于前审。
