# A7.0 调查记录 · 终端、包任务与退出

对照版本为 FlyEnv `c39c72df` 与 FlyEnv-Rust `6c971095`。下文的旧版路径相对相邻的 `../FlyEnv` 根目录。新版本地复现结果与原版脚本结果分别记录，均限本次 macOS arm64 环境。

## A7.4 · 从点击到 PTY 退出

- **旧版会话身份。** `src/main/core/NodePTY.ts:initNodePty` 为每次创建分配 UUID，主进程的 `pty[key]` 持有真实 PTY、等待中的任务和取消状态。`src/render/util/XTerm.ts:mount` 可按返回的 key 接回 `NodePty:data:<key>`，`stop` 才发停止请求。`XTermExec.ts` 另以执行项 id 缓存对象。`components/XTermExecDialog/index.vue` 重开时 mount 原对象，卸载时 unmount，只有显式取消或设置了 exitOnClose 才执行 taskCancel。旧版这条路径没有“模块 namespace + 可复用业务 key”约定；新版允许调用者指定业务 key，因而需要独立作用域。
- **旧版结果边界。** `src/render/util/ForkTerminalRequest.ts` 的普通 fork 请求用 200 表示进度，0/1 表示有终态，两者都交回上层判断；格式错误、发送失败或默认 360 秒超时均失败并解绑。包操作实际走 `VersionManager/brew/Controller.ts:brewRequest` 的单独 IPC 适配，再进 `main/core/ForkManager.ts:homebrewRequest` 和 `HomebrewOperationCoordinator.ts`。不能把普通 fork 的计时器误记为包操作的 OS 终止保证。
- **旧版包任务。** `UpgradeController.ts:prepare/confirm/package/finish` 持有跨页 flight、输出和刷新状态，`dismissTerminal` 与 `cancelTerminal` 分开。`HomebrewOperationCoordinator.ts:beginUpgrade/execute/mutate` 校验预览快照、相关运行实例及其代次；同一执行令牌复用同一 flight，已知完成可回放结果。已确认的前置失败未提交子进程，释放占用；提交后传输丢失返回 unknown 并保留互斥，禁止自动再执行。正常退出、信号、取消与后续刷新分别有证据。保留实际命令成功，再显示刷新警告。升级专属的停止条件不自动扩展到新版未提供的升级功能。
- **真实取消。** `NodePTY.ts:execAndWait/stop` 对托管包操作记录 started、终端 id、输出及最终 exitCode/signal。stop 取得进程树，向该组发 TERM，设置 5 秒 KILL 升级，处理另起进程组的后代。退出回调还校验组消失并等待已记录后代，查证失败会 reject；`ForkManager` 把提交后的未知终态传给上层。普通交互 PTY 的 `exitPtyByKey` 路径不同。旧版的每个退出入口并非都有上述确认。
- **新版断点。** `crates/terminal/src/lib.rs:Registry::find` 按 (namespace,key) 找会话，再核验 owner，具体 I/O 用数字 id。`src/components/Terminal/Provider.ts` 仅在 open 闭包中传 module；`Sessions.ts:opened/tick`、`Presentation.tsx` 的视图与 chooser、`VersionManager/brew/Controller.ts:run` 用裸 key。第二个模块登记同 key 会挤掉第一个会话的 UI 记录，后台查询也可能被抑制。[同 key 两个打开回执 31/47 仅保留 47 的基线](baseline.json)。Rust PTY 测试已覆盖 namespace；原先的 `tests/ui/TerminalProviders.test.tsx` 使用不同的 alpha/beta 键，覆盖的是同数字 handle、不同通道。
- **重试断点。** `HomebrewController.finish` 以 job 对象去重、汇总刷新，已区分 failed/partial/succeeded；但完成后只删除 job，保留 known session。`run` 首先按 key 返回现存终端，`Registry::find` 也会返回已退出尚未 close 的 id。复现步骤为打开 version、观察退出、隐藏、再次点 version；代码路径会恢复上次记录。后续明确区分“查看上次输出”和“重新执行”，用只读 fixture 统计实际执行次数。输入/尺寸串行、detach 后撤销轮询、保留 ANSI、有限输出以及代次保护继续沿用。
- **迁移落点。** 全局 shell、模块 shell 与模块包任务必须带可结构化比较的作用域和业务 key；具体会话仍用 provider 通道和后端 id，另区分操作代次。旧 `terminal.open` 省略 module 的默认包请求继续由 `application/src/terminal.rs` 归入默认 formula。用同 key 的两个真实 PTY 加独立全局 shell，在 NSH 内交叉隐藏、恢复、结束、重试，覆盖打开中隐藏及迟到结果；伪造回调测试不能替代该工作流。包变更 fixture 记录实际子进程启动次数、退出、刷新次数及取消后的存活情况。

## A7.5 · 从退出确认到资源回收

- **原版调用链。** `src/main/Launcher.ts:handleAppWillQuit` 防重入并等待 `Application.ts:doStop`。后者同步关闭 ServiceProcess 和 ForkManager 两层准入，先排空服务操作及其 PID 登记消费者，再排空底层派发，之后分别回收 PTY、服务及其他独立资源。`ServiceLifecycle.ts` 用异步上下文标识已接纳/退出清理许可，普通请求含排队最多 360 秒，服务排空窗口 30 秒。终态撤销许可；超时触发取消 hooks，`ForkItem.ts` 退休关联 worker 并拒绝迟到消息；`ForkManager.ts` 派发与 `ServiceProcess.ts:addPid` 等登记点分别检查有效性。等待包 flight 的 `Promise.allSettled([...this.brewFlights])` 在 service drain 计时器之前，不能由 30 秒推出整次退出上限。
- **原版已停/未知。** `ServiceProcess.ts:stopRegisteredInstances` 从最终登记提取模块、根 PID、generation 与停止参数。进程首表获取失败逐项报错；逐一核对当代登记、fork 终态码、返回 PID 列表，失败实例留存，独立实例继续处理。`fork/module/Base/index.ts:stopUnixServicePids` 在信号调用后核验目标退出，已自然退出可以幂等成功，残留或无法核验报错。`ServiceProcess.stop` 可复用进行中一轮并允许再次清理。顶层 Launcher 即使 stop 报错仍记录后继续退出，ServiceProcess 的 quit 批次也可把失败写日志；新版用户主动退出应展示可重试失败，不能宣称旧版顶层已经保证所有进程退出。
- **已有修复与回归来源。** `git -C ../FlyEnv show e4bd5551` 移除会误伤终端的退出查杀，`7c6c8128` 校验命令快照，`8bb7b95f:scripts/service-process-exit-safety-test.ts` 用 nginx、php-fpm、无关交互进程与错配 PID 检查集合；`885e2c2b` 删除该历史脚本。可用 git show 取得，历史测试数据断言不代表真实 OS 进程测试。生命周期许可见 `f84aed13:src/main/core/ServiceLifecycle.ts`。包操作历史按 `9a80af44`、`2fc22ce9`、`325e4fbf`、`a9c8714d` 追踪关联服务门禁、提交边界、目录查询失败和共享 PTY 的修复。

### 新版的阻塞点与既有保护

1. `src/app/Composition.ts` → `Lifecycle.ts` 先询问 dirty、串行 stopForExit，任一失败即返回；成功才请求 Rust shutdown 并 Application.quit。`crates/application/src/lib.rs:request` 在同步业务 I/O 期间持有 closed 读锁，shutdown 必须先获写锁才可开始清理，且成功后才置 closed。失败后普通请求恢复受理；`tests/runtime.rs` 明确断言失败后仍可 settings.get。Rust registry 逐个停止已实例化模块，保留首个错误，terminal.close_all 也会被尝试；同时失败的诊断可能被首错遮蔽。
2. Nginx/Redis 的扫描与服务启动共用 `platform/src/process.rs:version_output`，同步 `Command::output` 缺少退出期限、取消、输出量上限。Nginx `scan.rs` 另会同步执行 brew --cellar；`service.rs` 的配置检查、非 Unix 停止命令也用 output。目录遍历、配置/日志和偏好文件 I/O 也在请求栈内。已实际用等待释放文件的候选程序调用旧基线 version_output，750ms 仍阻塞，fixture 主动释放后才正常回收。[可运行探针](probe.py) · [结果](probe.json)。该探针测的是外部命令等待，shutdown 卡在读锁的判断来自调用链。
3. Nginx 服务以私有前缀/PID 文件及 OwnedProcess 持有子进程，Unix supervisor 通过私有 stdin EOF 通知自己的服务，Nginx 使用 QUIT、Redis 使用 TERM；宿主异常退出也能关闭该管道。Nginx 就绪/停止轮询各限 8 秒，Redis 对应 6 秒，带连接/读取时限的回环探测。计时起点不能约束前面的阻塞 probe/config check。模块拥有的 wrapper 退出也不能单独证明全部后代退出。已有 `platform/src/process.rs` 的 unrelated child 测试仅覆盖普通受控子进程。
4. Nginx 下载/目录接口在 `modules/nginx/src/download.rs`，HTTP 客户端连接 12 秒、读 30 秒，在线列表走同步 block_on；读超时约束单次等待。下载 worker 在部分 HTTP await 上用 watch 取消，`core/src/download/task.rs:publish` 与取消共锁，已发布保留成功，关闭最多等 8 秒后可报告未结束。同步 gpgv 校验用 output、归档展开/磁盘操作和校验阶段之间的检查均需纳入取消核算，不能由网络超时推定全部工作已停。
5. `core/src/package_manager/homebrew.rs` 通过单个 mutation id、实际 PTY running 与确认约束 install/uninstall，信任 formula 来自模块。包操作的控制点在 PTY；`terminal/src/session.rs` 的 write_all/flush、child.wait 都可能等待 OS。Unix close 只向当前控制终端前台组 HUP、重查后 KILL，再 kill/wait 直接子进程；leader 已退出会提前返回。没有覆盖脱离前台组的后代的普遍保证。生命周期互斥串行 create/close，读写其它 session 用独立锁。非 Unix 缺少该前台组路径，不能外推 macOS 结果。

### 后续验收边界

先确定 Rust 运行时唯一清理所有者；前端保留确认取消、dirty 提示、进度和重试。短持锁登记准入与任务 id，关门阻止新副作用，已受理任务持可撤销许可；请求返回/超时、真正子进程终态、已发布产物三者分别记录。迟到完成按操作代次处理。按实例汇总停止结果并保留失败 owner，等待和终止策略必须能在 deadline 后交代残留，不能只丢弃后台线程。

以临时数据目录、可控 ready/release 信号和独立存活对照进程，分别测试启动与退出交错、卡住的版本探测/配置校验、丢失 worker、重复 shutdown、部分停止失败后的重试；对下载分别卡在发布前后，对包任务构造前台组及另起组的后代。超时断言同时检查受控 PID/身份、残留与无关进程存活。Windows 与 Linux 的工作组/进程树、宿主异常退出和可靠回收须分别记录。在这些断言通过前，A7.5 仍待实施。

## 本次原版复测

在干净的旧版检出目录中用已有依赖运行 `./node_modules/.bin/tsx scripts/<名称>.ts`，以下六次均退出 0。没有运行真实 brew 安装、卸载或升级。

- `homebrew-upgrade-admission-test`：陈旧确认、单次执行、已提交 unknown 保留门禁。
- `homebrew-upgrade-controller-test`：跨页、部分失败、刷新失败保留成功。
- `homebrew-upgrade-transport-test`：迟到/未知终态、清理监听、禁止重放。
- `homebrew-upgrade-refresh-test`：新查询等待旧 flight，保留配置与版本选择。
- `homebrew-upgrade-lifecycle-test`：模拟关门经全局 NodePTY stop、raw start 排空、generation 更换、worker 退休为 unknown。
- `homebrew-package-runner-test`：临时 fake brew 接入真实 node-pty，逐项断言 TTY、输入、resize、退出码 7、信号与取消等待；含顽固后代 fixture。以上模拟生命周期的 PASS 不等于真实 Electron 退出或跨平台验证。
