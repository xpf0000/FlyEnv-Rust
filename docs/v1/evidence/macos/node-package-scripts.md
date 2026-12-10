# Node 项目脚本的 npm、Yarn、pnpm 与原生终端

macOS arm64，正常 App.tsx，两条真实登记记录、两个隔离目录、同名脚本和不同的 Node 安装。固定原版 c39c72d 的 Nodejs/projects/scripts/index.vue 保留脚本名、可复制的命令、三个管理器和项目工作目录。原版交给 runInTerminal，本版打开应用自持的 PTY；跨页继续，关闭应用回收。公开操作接收登记 id、管理器、脚本名和用户看到的命令。Rust 重新读取 package.json，比对命令文本，仅向选定管理器传入脚本名。原版历史及其他待验范围见[独立前审](../../reviews/node-project-files-scripts-pre.md)。

| 正常窗口实测动作 | 实际结果 |
| --- | --- |
| npm 跑第一个项目的 `named check`，等待期间切换 Nginx，再进入另一个项目跑 Yarn 同名脚本 | npm 10.9.9 使用 Node 22.23.3，脚本 PID 31247；Yarn 1.22.22 使用 Node 22.14.0，PID 31345。两次实际进程报告的工作目录与各自登记目录完全相同。 |
| 回到第一项目再点 npm，随后自然退出，再次点击 | 活跃进程继续使用 PID 31247，显示恢复的标准输出及 Exited (0)。再次明确启动得到 PID 31787。 |
| 第二项目运行 pnpm 的 `--hello` | 私有 pnpm 9.15.9 使用 Node 22.14.0，PID 31915。管理器接收 `run -- --hello`，失败码 7 显示在终端。 |
| 打开抽屉后从磁盘修改选定命令，再点 npm | 原生端返回重新加载提示，运行次数未增加。恢复原文后 npm 10.9.0 启用同一登记的 Node 22.14.0，PID 32123。 |
| 在第二项目运行待退出的 npm，切往 Nginx，点击侧栏退出并确认 | 切页后脚本 PID 32237 仍存在，正常应用退出后操作系统查询确认 PID 已消失。两个项目均无新 node_modules。 |

复跑用 `python3 tests/ui/verify-node-scripts.py --manager-bin PRIVATE_BIN --screenshots-dir OUTPUT`，其中 PRIVATE_BIN 为私有 pnpm 的 bin 目录，或包含三种可执行管理器的目录。此轮从 npm registry 将 pnpm@9.15.9 安装于新临时根，覆盖 npm 用户/全局配置、缓存与 Corepack 目录，项目运行设置 npm 离线。正式 App.tsx 完整流程退出 0。[脚本操作](node-package-scripts.png) · [恢复后的真实终端输出](node-package-script-terminal.png)

`python3 scripts/check-wire.py --self-test` 退出 0；Unix 通过真实 PTY 产生 wire 样本，检查 resume-only 空会话、同会话复用、参数边界、标准输出和退出 6。Windows 的跨桥样本由同一结果类型序列化。普通和运行时架构检查、自测、`tsc --noEmit -p tsconfig.json`、`nsh check`、`cargo clippy --locked -p flyenv-node -p flyenv-application --tests -- -D warnings` 均退出 0。Linux、Windows、外部系统终端及依赖升级未在此轮运行。
