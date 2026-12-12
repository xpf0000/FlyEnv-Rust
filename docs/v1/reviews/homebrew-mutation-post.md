# macOS 普通 Homebrew 公式变更独立后审

审查人 `/root/brew_post`。行为 `shared.homebrew-mutation`。固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。审查了 FlyEnv-Rust `660f843..206baf129cf6c2b5a36c6882daa5026a67c6e8b7`、[前审 BA1–6](homebrew-mutation-pre.md)和[实测记录](../evidence/macos/homebrew-mutation.md)。

**CHANGES_REQUESTED**。已验证的范围包括原版判断、普通服务路由的代码、两类提交入口和隔离管理器的本机测试记录。以下四项仍会影响已审范围中的服务或包操作。请修正后用隔离测试复验，保持实际包变更交由原版已支持的管理器处理。

## 高优先级发现

1. **BA2、BA3 的受管项目服务遗漏。** 原版 `LanguageProjects/ProjectItem.ts:222–236` 发送 `language-project.startService`，项目含 binBin，缺少 bin。`ServiceLifecycle.ts:22–39`、`ForkManager.ts:410` 与 `HomebrewOperationCoordinator.ts:42–96` 在包变更期间拦截此启动。`IPCHandler.ts:374–389` 将项目原参数和 PID 登记，普通变更遇到该运行实例也须拒绝。新版 `crates/application/src/registry.rs::owned_services` 只取 service，Node、Java、Go、Python 的 projectServices 被跳过。且 `routes.rs::invoke` 直接派发 ext，`crates/core/src/language_projects/{mod,run}.rs` 的 projectStart、编辑后重启与保存失败恢复不受约束。应覆盖已受理的项目生命周期和每个真实运行实例。命令模式的 /bin/zsh 不能证明所调用的语言运行时来自独立安装。验证项目先启动、包先提交、编辑和失败回滚三组顺序，停止应可用，普通独立 shell 不应触发项目服务策略。
2. **BA2 站点配置触发的重启绕过准入。** `crates/application/src/composition.rs:131,165,199` 直接调 Nginx、Apache、Caddy 家族的 apply_sites。各引擎触发 RestartSaved 时直接进入 control 或 control_bound，未走新增的路由读锁。原进程停止后 `crates/core/src/service.rs::observe` 可显示 Stopped 且无 PID。在重新启动并登记前，普通包提交可穿过空快照。验证时在停启间隙提交同 Cellar 变更，须等待重启结算后再判断，不能损坏已保存的站点记录或误撤销其他独立引擎的结果。此项源于静态调用链，尚未在窗口复现竞态。
3. **BA3、BA6 取消后的实际进程与结果。** 原版 `NodePTY.ts:195–253,354–419` 对受管包操作的 Ctrl+C 和停止统一核对进程组及脱离的子进程，`ForkManager.ts:203–239` 将取消和回收未知区分。新版 `crates/terminal/src/session.rs` 直接写入 Ctrl+C，close 在直接进程退出后即返回，其余情况只处理前台组和直接子进程。running 只查直接进程。`HomebrewCoordinator` 会据此提前解除互斥，`src/components/Terminal/{Session,Sessions}.ts` 看到退出码即派发，`VersionManager/brew/Controller.ts` 会将取消后退出 0 视作成功。应用应按原版限定在包会话上处理，确认回收失败需保持未知和占用。用临时管理器覆盖同组和脱离子进程、关闭和 Ctrl+C、捕获信号后退出 0、无法确认回收、应用退出。对照原版 `scripts/homebrew-package-runner-test.ts:42–50,91–136`。禁止凭进程名清理。
4. **BA1、BA3 关闭过程中迟交命令。** 原版 `ForkManager.ts:189–199` 在初始化和提交前重查关闭状态。新版 `crates/core/src/package_manager/catalog/operation.rs::command_at` 在 macOS Homebrew 分支提前返回，跳过末尾 check_active。两条入口都可能在 `homebrew.rs::admit` 等待已受理启动和读取服务快照时收到关闭请求，随后直接调用 terminals.open。应在等待完成后、提交前重新核对当前请求。测试用受控的等待点触发 shutdown，释放等待后断言管理器变更次数 0。本项为静态时序发现。

## 已核实的差异与证据边界

- BA1、BA5 使用绝对 bin/brew 查询前缀与 Cellar，对返回目录规范化。普通变更使用该入口、固定参数、默认补 homebrew/core，带 tap 公式保留。交互环境三项为 1。没有新增第三方软件构建或自动停服。新版按顺序共用 25 秒读取两项，原版 `UpgradeCatalog.ts:27–49,135–147` 并发读取且单项允许 120 秒。慢查询体验还需核对。
- BA2、BA3 的标准服务启动、重启与带版本启动经过读锁，停止可独立操作。提交前写锁等待启动完成，PHP 覆盖未选中的实例。实际路径、同前缀别名与相似路径在新代码及用例中可区分。新版对不存在且含父目录分量的外部路径更保守。标准启动并发晚登记、非当前 PHP 实例、管理器快照失败仍需独立测试。
- BA4、BA6 版本表显示可复制的短命令，确认对话框使用管理器路径和实际参数，取消确认不调度。重新读取目录并核对目标、版本、安装状态及调用者提供的管理器路径。旧 Nginx 按钮仍显示短命令，具名和无模块参数旧客户端均进入同一互斥。相同会话优先恢复，未确认不能新建。完成后分别刷新目录和已装列表，失败分开记录。新增拒绝原因仍为英文原文。审查提交尚未包含 Etcd 版本页行操作。中英文主题、实拍、跨页和重开应在整合后复核。
- 查阅原版历史 `325e4fbf`、`a9c8714d` 及前审对应脚本。macOS arm64、Node 24.14.0，临时 HOME 和 TMPDIR 下独立执行 `node_modules/.bin/tsx scripts/homebrew-upgrade-admission-test.ts` 与 `node_modules/.bin/tsx scripts/homebrew-upgrade-controller-test.ts`，均退出 0。另以 tsx 直接调用固定原版的 serviceLifecycleAction 和 HomebrewOperationCoordinator，构造无 bin 且含 binBin、id、pid 的 language-project 项目。install 和 uninstall 两次都在运行项目存在时拒绝，在途反向启动被拒，清空登记后两次重试各调用一次模拟执行函数。
- 独立查阅本机 `dist/.v1-work/brew-mac-{red,green,legacy,regression}.log`。初次错误放行，修正后真实 etcd PID 83356 和 90651 对应测试退出 0。覆盖已运行服务、同一 PTY 重入、四条标准服务路由、独立相似目录及终态后再次启动。受控管理器记录包命令，真实系统包写入未验。后审未启动 GUI、Cargo 或任何包变更。静态发现和前述原版实测分别列出，新版修正后需补录复跑结论。

## 返修复审 206baf1..ea9d42d

复审人 `/root/brew_post`。原版仍为 `c39c72d`，本轮只核对 macOS 普通 Homebrew 公式操作。复核 `2cbbfb0`、`ea9d42d` 与其间集成的实际源码、测试和运行日志。**CHANGES_REQUESTED**。前次四项中的前三项已有对应修订，第四项仍有一处等待窗口需要处理。

1. **项目服务已接入。** `routes.rs::invoke` 对声明 projectServices 的模块将 projectStart 作为未知 bin 交给同一准入检查，允许 projectStop。saveProject 和 removeProject 经 with_restart 持有到提交或恢复完成。`registry.rs::owned_services` 覆盖已激活的 Node、Java、Go、Python，`LanguageProjects::owned_statuses` 枚举每个项目，不把启动器 shell 误认作独立安装。与原版缺少 bin 的保守策略一致。前测的临时包 PTY 1874 被错误放行，复跑中真实受管进程与包两侧都拒绝冲突，停止后可重试。项目用例经 Node 模块运行 `exec /bin/sleep 60`，四语言入口均验证包在途拒绝。其他三种语言未各自运行项目，编辑和回滚核对限于源码。
2. **站点重启已接入。** `composition.rs` 对 Nginx、Apache、Caddy 和 FrankenPHP 各自的 apply_sites 使用同一 with_restart。重启只有运行中的实例可以发起。状态快照的写锁等待其读锁结算，正常启动另受 HomebrewCoordinator 的启动锁约束。后续引擎和已保存站点独立保留。ownership_snapshot_waits_through_a_restart_gap 核对真实锁等待，使用没有实例的注册表。四种引擎的慢重启窗口仍待实机并发验证。
3. **受管包终端回收已修正。** 仅 macOS 普通 Homebrew 公式变更走 open_managed。用 waitid WNOWAIT 保留根 PID，核对私有组或父子关系并记录出生时间，取消时重新核实身份，退出或回收未知时不释放占用。普通终端保持既有路径。关闭、Ctrl+C、直接进程先退出、同组和已观测的脱离子进程、应用退出以及自然结束后再关闭均有对应测试。canceled 独立传递给可见和隐藏会话，退出码 0 的取消仍显示为取消，已知结果刷新各来源一次。实际子进程消失由测试查询 PID 断言。首次观测前已脱离且失去父子关系的进程仍无法追溯，此限制已在实测记录披露。
4. **关机检查仍待收口。** 身份查询改为并行、各限时 120 秒，取消状态传入子线程。admit 在快照返回后检查关闭状态，shutdown_during_ownership_check_prevents_pty_submission 已覆盖在登记回调内取消。但检查之后，`crates/terminal/src/lib.rs::open_with` 仍会等待 lifecycle 锁，同一把锁由 close 或 close_all 持有到回收结束。若管理器查询完成时恰有另一会话正在结束，在排队取得该锁期间进入关机，原请求在获锁后仍直接执行 Session::start。对应原版 `ForkManager.ts:189–199` 在终端初始化完成、命令提交前再次检查。应在此等待后和启动前重新检查。可用受控锁等待触发取消，断言执行次数为 0 且无新会话。此窗口依据静态时序发现，尚未实机复现。

另核对到版本表和标准服务拒绝原因已连接中英文词典。旧 Nginx 直达 `terminal.open` 将服务占用错误映射为通用 terminal，`src/bridge/index.ts` 对 serviceInUse 的翻译不会生效。需要保持旧请求兼容并核对中文提示。

复审只读现有运行材料，包括 `/tmp/flyenv-brew-pty-{red,final}.log`、`dist/.v1-work/brew-mac-project-{red,green}.log`、`guarded-combined.log`、`Homebrew.test.tsx.log` 与 `TerminalProviders.test.tsx.log`。可见终端红测三项失败，返修后终端 4 个单元测试、5 个受管用例及 4 个普通终端用例通过，集成实测记录中私有 Cellar 的 etcd PID 为 4198。复审人未启动 GUI、Cargo 或系统包变更。上述测试通过范围不包含实际系统软件写入。

## 最终返修复核 2fe5b90

复审人 `/root/brew_post`。**APPROVED**，范围为 macOS 普通 Homebrew 公式 install、uninstall 的准入、受管终端回收与旧客户端占用错误传递。前两轮提出的四项问题和旧入口错误码问题均已修正。

- **关机与锁等待。** 原版 `ForkManager.ts:189–199` 在终端准备完成后再次检查关机。新版 `HomebrewCoordinator::admit` 在读取服务登记后先检查，再将同一请求的 check_active 传入 open_managed。`crates/terminal/src/lib.rs:127–155` 持有 lifecycle 锁后，确认需要新会话才调 before_start，成功后方可调用 Session::start。拒绝时不会建立会话或登记新包操作，恢复已有会话不会重发命令。普通终端保持原有行为。测试 draining_while_waiting_for_lifecycle_cannot_open_a_package_session 在控制锁期间设置关闭标志，断言回调持锁、返回关闭错误且会话表为空。另有 shutdown_during_ownership_check_prevents_pty_submission 使用实际请求取消令牌并核对无变更标记。
- **旧客户端。** `HomebrewCoordinator::open` 和 `TerminalRuntime::open` 保留原始结构化错误。已核对 `terminal.open` 带 nginx、无模块两种旧请求与 `terminal.catalogOpen` 在同一 Cellar 服务运行时均返回 serviceInUse。原进程 PID 不变，夹具的 install 和 uninstall 均未调用。`src/bridge/index.ts` 据此选择 `src/lang/common.ts` 的中英文提示。旧入口对 terminal.brew_busy 的处理仍保留。
- **证据范围。** 独立查阅 `dist/.v1-work/brew-lifecycle.log`，终端 5 个单元测试、5 个受管用例、4 个普通终端用例、12 个包管理器用例和服务目录行测试通过。`dist/.v1-work/brew-mac-settled.log` 记录真实 etcd PID 21023 与私有包管理器的集成测试通过。复审未运行 Cargo、GUI 或真实系统包变更。中文窗口提示、真实系统前缀写入和各引擎的慢重启实机并发仍按对应工作流另验。首次采样前已完全脱离的子进程限制仍如上所述。
