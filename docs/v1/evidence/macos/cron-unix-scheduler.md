# Unix Cron 调度器验证

macOS arm64；原版固定 `c39c72d`。测试运行自己的可执行 crontab 夹具，命令只在有标记的 0700 临时目录内读写私有表。所有实际执行的作业均在临时目录，未运行本机 `/usr/bin/crontab`，也没有创建系统任务或等待真实 cron daemon 的定时触发。

- 原版执行 `node tests/parity/verify-original-crontab.cjs /absolute/path/to/FlyEnv`。加载固定源码和路径生成函数，仅替换系统调度命令。真实原版 shell wrapper 捕获 stdout、stderr、退出 7、Host ID；重复外部任务得到不同出现序号。原版在注册/删除时会去掉外部空行，新实现保持其原始字节。
- `cargo test --locked -p flyenv-cron --lib` 的 Rust 与私有进程用例覆盖空表、拒绝读取、外部 CRLF/空行/注释、同文双行、精确 ID/根路径、旧 wrapper、外部引用、被替换的文件、失败回滚和发布后回执丢失。普通用户执行真实 `/bin/sh` wrapper，在包含单引号及百分号的应用根下核对实际 cwd、两路输出、退出 7 和 Host 27；另测慢作业重叠、工作目录消失和拒绝日志软链。只测试生成的调度行和脚本，没有让系统 daemon 解析它。
- 许可用例覆盖默认所有任务、正数站点及全局三种范围。旧存储同一站点已有两条仍能编辑、执行和删除，省略原站点字段的编辑保留旧归属。读取和编辑这些未启用作业均未调用私有 crontab 命令。
- 正式模块路由测试将相同 Cron 注册绑定到私有命令；旧客户端未带 `applySystem` 时无法启用或删除已登记任务。启用后系统列表同时出现 FlyEnv 与外部行，停用后只保留外部行。Wire 门禁从这条路由收集成功样本。普通未启用作业走 AppContext wire 运行真实 shell，系统表没有被读取。
- `cargo clippy --locked -p flyenv-cron --tests -- -D warnings`、`python3 scripts/check-wire.py --write --self-test`、TypeScript 类型检查，以及架构静态、运行和负例门禁均用于本段。两个 Cargo 锁均包含相同的调度依赖。

后续 macOS arm64 工作区运行中，私有表的拒绝读取用例有一次先返回 `inUse`。用复制的文件描述符模拟并发 fork 尚未 exec 的情况，修复前稳定复现旧持有者结束后仍无法重入。Unix 用户调度器现在在离开写入作用域时显式解锁。新用例还确认真正持锁时仍返回 `inUse`，关闭旧副本不会释放下一次写入的锁。修复后 `cargo test --locked -p flyenv-cron --lib` 的 11 项通过，以 8 测试线程复跑 15 轮通过，`cargo clippy -p flyenv-cron --all-targets --locked -- -D warnings` 退出 0。验证仍使用私有调度表，未动本机 crontab。

普通 AppKit 窗口以生产模块和页面加载私有桥接夹具。确认前编辑器保留草稿，取消后写入次数仍为零，确认启用后为一次。首次进入系统页遇到权限错误，刷新后同时展示外部和受管行；行内停用后再查只余外部行。首次截图发现尝试添加第二个任务后的许可提示带入既有任务编辑器，修正后重新启动窗口并逐步复验，全部断言通过。系统执行部分由前述独立 Rust 路由和私有命令用例覆盖。[调度编辑器](cron-system-editor.png) · [系统任务](cron-system-tasks.png)

[行为范围与系统 API 的限制](../../modules/cron-unix-scheduler.md)
