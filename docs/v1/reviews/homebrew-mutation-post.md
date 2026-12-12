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
