# Node 项目行控制与侧栏组控

macOS arm64 正常 App.tsx。服务能力为 projectServices，按项目 id 查询及控制。登记、端口链接与 Node 安装表见 [项目登记工作流](node-projects.md) 及 [安装列表](node-installed.md)。原版边界见 [运行前审](../../reviews/node-project-run-pre.md)。[两个真实服务同时运行](node-running.png)

在冻结的本仓源码根（Rust 为含 69eedba 的 835744e）使用主仓热目标、CARGO_INCREMENTAL=0、CARGO_PROFILE_DEV_DEBUG=0、CARGO_PROFILE_TEST_DEBUG=0，运行 `python3 tests/ui/verify-node-running.py --screenshots-dir /tmp/flyenv-node-project-run-final`。退出 0。测试通过正常 Node 页面建立私有根，写入两条独立登记，再从产品刷新、操作各行与侧栏开关。

| 操作 | 独立观察 |
| --- | --- |
| A 用 command 启动真实 Homebrew Node 22.23.3，B 用实际可执行启动文件运行 MacPorts Node 22.14.0。A 的环境内联，B 从文件读取。 | HTTP 56264/56265 分别返回实际进程 PID 18784/18790、项目 cwd、process.execPath、版本及各自环境值。 |
| 单独停止 A，再使 A 的入口退出 17。 | A 端口关闭；B 继续响应原 PID 18790。启动 A 的错误在该行可见，仍可重试。 |
| 恢复 A 的文件，点侧栏停止当前运行项目，再点开始。进入 Nginx，然后用窗口退出按钮确认。 | 第二轮 HTTP PID 为 18849/18852。离页后仍响应。正常退出后两个端口均不可连接，四个实际 PID 均不存在。 |
| 同一场景的上一轮。 | HTTP 55800/55801；独立 PID 18348/18375，组重启 18483/18485，全部退出。 |

`node --experimental-transform-types tests/architecture/node-project-runs.mjs` 退出 0，覆盖同项目连点、另一行独立、迟到状态回读、组内同主端口去重、非服务排除、部分启动失败和会话销毁。`tsc --noEmit -p tsconfig.json` 与普通架构检查退出均为 0。Linux、Windows、外部系统终端、sudo 与已有自定义 PID 文件不在本次实测内。
PARITY module.node node.project-foreground node.project-foreground.forward baf588f41c287841ae06ab14b3d0d6e1bdb37747 两份普通临时项目分别启动并响应，单停 A 不影响 B，失败只留在本行，恢复后可重启且退出回收所有 PID。
PARITY module.node node.project-foreground node.project-foreground.reverse baf588f41c287841ae06ab14b3d0d6e1bdb37747 两份普通临时项目分别启动并响应，单停 A 不影响 B，失败只留在本行，恢复后可重启且退出回收所有 PID。 反向读取确认项目数据、进程归属和退出清理。
