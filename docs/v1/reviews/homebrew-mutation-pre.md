# macOS Homebrew 普通公式安装与卸载独立前审

审查人 `/root/brew_admission_pre`。行为 `shared.homebrew-mutation`。固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。FlyEnv-Rust 基线 `4a86e9e9e2979897d4c8f90bd8d11650c222ce09`。

**前审结论 APPROVED**。先独立提取原版行为并反馈 BA1–3，再与主清单交叉核验，补充 BA4–6。主清单已接纳下列边界，包括固定实际执行入口和保留新版明确确认。可开始实现。升级、清理、管理器引导安装和扩展后处理仅核对共享资源，另行验收。只审 macOS 普通 formula 的 install 和 uninstall。

## 独立行为和交叉复核

以下路径相对原版 `src/`。

| ID | 入口、输入与可断言结果 | 处置 |
| --- | --- | --- |
| BA1 | `main/core/ForkManager.ts:125-151,266-286` → `fork/module/Brew/index.ts:42-51` → `UpgradeCatalog.ts:7-49,135-147`。用可信绝对 BrewBin 查询 `--prefix`、`--cellar`，并发读，分别取真实路径。普通安装可能更新依赖或重建其他包，范围是整个 Cellar。两个操作与其他 Homebrew 包变更共享唯一所有者。 | REUSE。快照查询或身份核实失败，实际变更次数为 0。不能从界面传入的 bin、模块名或当前包名推定影响范围。 |
| BA2 | `main/core/HomebrewOperationCoordinator.ts:42-96,221-256`、`ServiceProcess.ts:289-313`、`ServiceLifecycle.ts:22-39`、`ForkManager.ts:410-501`。取得快照后同步占位，阻止相关新启动，等已受理生命周期及直接派发请求结算，包括 PID 登记，再检查未知启动与全部已登记、非 companion 的服务。队列和直接派发的 startService、startUiServer、startGroupServer、open* 等均守卫。Etcd 运行可阻止同 Cellar 其他包变更，反向亦然。任一相关服务在跑则提示用户先停，提交 0 次。允许用户停止。 | ADAPT 到原生生命周期与登记表。覆盖所有启动入口及排队后才登记的服务。普通操作不自动停服或重启，不扩大到系统范围进程探测。 |
| BA3 | `HomebrewOperationCoordinator.ts:222-256`、`ForkManager.ts:161-245`。缺少或相对 bin、同 prefix 下不能解析的非 Cellar 别名无法证明独立。可解析链接以真实路径判定，失效的 Cellar 内直接路径按词法归属，外部绝对路径按组件边界区分。dns、ftp-srv 排除。相关或不可确认的早先启动会阻止提交。准入失败为 failed，释放本次占位。已提交后丢失结果或回收无法确认则 unknown，保持占用并禁止重放和相关启动。 | REUSE。预检失败只释放本次操作，先前的未知启动仍须核实。覆盖另一前缀、独立静态目录、相似路径名、别名、未知和重试。 |
| BA4 | `render/components/Etcd/Index.vue`、`fork/module/ETCD/index.ts:63-88,180-190`、`fork/util/Version.ts:527-579`。Etcd 服务用 version.bin 和配置文件。版本页默认 Static，Homebrew 仅查 `brew info etcd --json --formula`，用 full_name、stable、installed 数组。无 MacPorts 或额外 tap。单项查询异常原版可能返回空列表。`render/components/VersionManager/brew/{index.vue,setup.ts}` 和 `render/core/Module/ModuleHomebrewItem.ts` 显示并复制短命令 `brew install etcd` 或 `brew uninstall etcd`，600 ms 悬停提示，点击库名只复制。普通行按钮直接执行，PHP 专有的同 rack 来源冲突判断不套用到 Etcd。 | ADAPT。保留新版显式确认，取消不派发。对目录行复核管理器、公式、版本和安装状态，同时覆盖已注册模块直达命令和旧客户端。 |
| BA5 | `fork/module/Brew/UpgradeCatalog.ts:7-26`、`main/core/ForkManager.ts:161-227`。执行参数为 `install\|uninstall --formula --verbose homebrew/core/etcd`。裸名补 homebrew/core，带 tap 的合法全名保留。环境 HOMEBREW_NO_AUTO_UPDATE、HOMEBREW_NO_INSTALL_CLEANUP、HOMEBREW_NO_ANALYTICS 置 1，交互执行不主动加 HOMEBREW_NO_ASK。普通用户，无 sudo。 | ADAPT。原版普通命令由终端 PATH 选取裸 brew，检查与执行可能分属不同前缀。固定准入时选择的绝对 bin/brew 入口，避免切换管理器。保留入口路径，勿把它解析成仓库内脚本。 |
| BA6 | `render/components/VersionManager/brew/{Controller,UpgradeController}.ts`、`PackageTerminal.vue`、`main/core/NodePTY.ts:195-285,354-419`。在途同请求共用，冲突变更拒绝。页面离开只分离视图，回来接原会话，独立终端可用，同 PTY 拒绝二次执行。输入、尺寸、日志及退出结果按会话归属。取消与 Ctrl+C 等待进程组和分离子进程实际退出，关机停止并等回收。零退出且未取消才成功。成功或有退出结果的失败（含 signal 对应 code 为 null）独立刷新本模块已装列表与包目录，保留当前选择、备注和用户配置。已提交结果未知不刷新。 | ADAPT。保留原有会话身份与旧回包隔离。刷新等待旧请求后取新结果，局部失败单独提示，不重跑包命令。确认关闭终端不能消除未知状态。 |

新版基线 `crates/application/src/terminal.rs` 的 `open` 和 `catalog_open` 分别进入 `crates/core/src/package_manager/homebrew.rs` 和 `catalog/operation.rs`。两路已经共享确认和在途 PTY 互斥，但只用会话运行状态判定，尚未覆盖 BA1–3。原有 `brew.sh` 和目录行组参也未提供 BA5 的共同执行约束。保留 `src/components/VersionManager/brew/Controller.ts` 的跨页任务、确认和独立刷新。普通版本只读查询、独立 shell 与其他来源不应误入 Homebrew 服务守卫。

## 历史与回归证据

- `9a80af44` 纳入已派发启动与未知结果，`2fc22ce9` 区分准入失败和提交后结果未知，`325e4fbf` 补普通包变更前的运行服务检查。见 `scripts/homebrew-upgrade-admission-test.ts:165-268` 和 `scripts/homebrew-upgrade-lifecycle-test.ts:200-291`。
- `a9c8714d` 恢复共享终端，`0304251e` 取消执行前身份复核并改回裸 brew。固定提交中的 Cellar 二次比对只用于 cleanup 或允许自动清理，普通操作不经过此分支。只读核对 `scripts/homebrew-package-runner-test.ts` 的 TTY、交互、重复执行、退出信号、取消、分离子进程断言及上述 lifecycle 脚本。未运行这两个脚本。
- `885e2c2b` 删除了 `scripts/brew-formula-conflict-test.ts`、`brew-formula-tap-installed-test.ts` 及 `brew-info-json-fallback-test.ts`，最后保留提交 `043533fa`。只读检查来源冲突、receipt 归属与多公式部分失败断言。

macOS arm64 原版仓库根执行下列四组夹具，分别退出 0。确认普通装卸等待已受理启动、同前缀跨包拒绝、独立服务放行、预检失败可重试、未知保持占用、迟到回包无效、刷新保留偏好。

```sh
export HOME="$(mktemp -d /private/tmp/brew-tests.XXXXXX)"
export TMPDIR="$HOME"
for name in admission controller transport refresh
do
  node_modules/.bin/tsx "scripts/homebrew-upgrade-$name-test.ts" || exit 1
done
```

另用 `node_modules/.bin/tsx -e` 直接调用原版 `HomebrewOperationCoordinator.mutate`，以临时 A 为 prefix，A/Cellar 为影响范围，公式为 `formulaName('etcd')`，模拟执行函数只计数。对 install 和 uninstall 各传七种 Redis 登记目标。A/Cellar/redis/8/bin/redis、指向它的 A/opt/redis、失效 A/opt/broken、相对路径和缺失的 A/Cellar/etcd/unk 各拒绝。真实 A/Cellar-like/bin/unrelated 与缺失 /another/Cellar/redis/missing 放行。每次等待期间同步断言同别名新启动被拒且相似目录可启动。退出 0，14 次准入仅 4 次调用模拟执行。

未调用真实包变更、第三方构建或特权操作。新版后审仍需复验两条入口、并发和退出时序、取消与回收、刷新失败、跨页和重开。涉及交互时核对中英文、主题、键鼠、焦点和同尺寸同状态截图。本文不承担新版实现或系统验收结论。
