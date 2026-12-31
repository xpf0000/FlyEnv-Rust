# 服务治理增补前审 · macOS 暂停与退出

2026-12-31，governance_review，实施前 APPROVED。沿用[独立前审](governance-pre.md)的原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 和 Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`，起点 dirty 均为 `{}`。本次补核 TM6、TM7 与公共进程回收的影响范围，保留[原 36 项计划](governance-plans-pre.md)。

## 独立提取

先只读原版和历史，发出以下结论后才接收复现及方案。路径以 `../FlyEnv/src` 为根。

- `shared/Process.unix.ts`、`Process.ts`、`ServiceStop.ts` 按停止前的进程树和 PID、创建时间核对退出。macOS 暂停态 T 仍在进程表。约每 200 ms 重查，原身份消失或 PID 已复用才排除。已确认目标后来缺可比时间时继续等待，10 秒届满以 `ServiceProcessExitTimeoutError` 报残留。发送失败后如重查确认目标均消失可结算。查询失败、取消或超时不能据此扩大目标、自动恢复、强杀或清登记。
- `fork/module/Temporal/index.ts` 只向所属 UI 根发 INT，等原子树。面板停失败保留 UI 和父服务以便重试，uiOnly 不停父服务。面板已停、父服务失败时不重开面板。`f84aed13` 补所有权与单停路径，`1a276797` 传入停止前快照和 10 秒期限。
- `fork/module/RoadRunner/index.ts` 直接服务沿用 Base 的 INT 和 10 秒等待。`render/components/LanguageProjects/ProjectItem.ts` 经 LanguageProject 到 `shared/ServiceProcessIdentity.ts` 则按登记身份核根，先 TERM，500 ms 后只对仍同身份者发 INT，等树退出。失败留 PID、阻止替换启动。两条路径不能互套信号顺序。
- `main/core/ServiceLifecycle.ts` 的请求期限 360 秒、退出排空 30 秒与 Unix 停服期限分开。过期撤销发送登记，拒绝迟到变更。`ServiceProcess.ts` 按代次并行结算，失败保留、独立项继续、下次可重试。`885e2c2b` 删除前的 `scripts/unix-process-list-test.ts` 覆盖 PID 复用、时间缺失和真实子进程，未覆盖 Darwin 的暂停事件。

## 交换与处置

核读主执行者的 `/tmp/fly-gov-5bf84/panel-timeout-5.log` 第 12–17 行和 `check-finish.c`。已就绪 UI 暂停后显示 T，停父约 1.13 秒即报 stopped，原 UI 已消失。主执行者在 macOS 15.0.1 复现 waitid 即使指定 WEXITED 仍返回该子进程和 CLD_STOPPED。

Rust 起点 `crates/platform/src/command.rs::finished` 自 `f18afa9f` 仅查非零 PID，导致 `process.rs::OwnedProcess::try_wait` 提前回收私有组。RoadRunner 直接服务与本轮改用前台组的 Temporal UI 都受影响。核对 Darwin SDK 和 libc 常量后，同意仅在 macOS 要求目标 PID 匹配且事件为 CLD_EXITED、CLD_KILLED 或 CLD_DUMPED。无事件、暂停、跟踪停止及继续均按未退出处理。保持 WNOWAIT 防组号复用、系统错误传播、宿主死亡回收及其他平台逻辑。

## 实施后待验

1. 暂停自有前台子进程，多次观察不回收。由测试恢复，分别验证正常、非零和信号退出。普通命令超时、取消仍终止私有组并报告原失败。
2. 正式入口暂停已就绪面板再停父，等满 10 秒报残留，父子进程和归属登记保留。轮询不重发，测试恢复后显式重试仍核成员，成功后清理且旁进程不受影响。应用不发送 CONT。
3. 回归 RoadRunner 直接停服与宿主退出回收。本次仅审阅原版、起点、相关调用和复现材料，未运行构建、C 例或服务测试，实测与后审另记。
