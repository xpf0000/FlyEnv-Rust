# macOS 语言项目「在终端中运行」独立前审

**APPROVED**。审查人 `/root/consul_impl`，原版 FlyEnv 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。仅审 macOS 公共语言项目。先从原版独立追踪 T1–T8 并发送清单，再核对主审回传。主审逐项接受，特别确认有无 PID 的分流、一次性意图、普通运行、监管和密码边界。以下为准入依据，尚未验收实现。组件文件相对原版 `src/render/components/LanguageProjects/`。

## 入口与生命周期

- **T1 · REUSE**。 `index.vue:243–314` 行末深色菜单左侧展开，模块自定义操作后、项目环境设置前放 13 px play 图标和 `host.runInTerminal`（在终端中运行 / Run in Terminal）。只有 `isService` 行显示。启动、停止中或已运行时置灰，点击处理器同时拦截。停止行点击一次调用 `start(true, true)`。分别保留只打开项目目录的 Terminal 和 Node 包脚本入口。
- **T2 · REUSE**。 `ProjectEdit.vue:320–334,371–408,507–523,573–576` 新建默认 `runInTerminal=false`，没有对应持久化开关。服务项按命令或文件校验必填，PID 文件可留空、手填或选文件。选运行文件才同步项目目录。`Project.ts:234–257` 把项目数组序列化至 `flyenv-${flagType}-projects`，但 `ProjectItem.ts:101–110` 重建时强制清除此标志并重置运行状态及 PID。兼容旧 true，不据此改变下次启动，单次终端操作不改登记。重启、运行中编辑后的重新启动、侧栏批量和启动组都不继承上次终端意图。见 `Project.ts:191–210`、`index.vue:581–606`、`ASide.vue:29–57` 和 `../StartupGroup/class/StartupGroupRuntime.ts:54`。
- **T3 · ADAPT**。 `ProjectItem.ts:116–287` 同项目同时启动共享首个请求，同步停止等启动成功，反向也等停止成功。已有运行 PID 或非服务不重复执行。普通重启停止失败即中止。交互性、提示与本次终端意图分开，启动参数为项目快照、语言、密码位和 `openInTerminal || runInTerminal`。macOS 的 sudo 项目交互启动强制走可见终端，后台拒绝且不打开密码框。不得从无交互请求发起认证。保留现有项目身份与操作互斥，旧页面请求不能换到另一条登记。`src/render/util/ForkTerminalRequest.ts` 忽略中间进度 200，只接受 0/1 终态，默认 360 秒超时解除监听，迟到结果不覆写。停止失败保留 PID 和重试入口。
- **T4 · ADAPT**。 `src/fork/module/LanguageProject/index.ts:68–156` 先拒绝未指定运行文件，再清理本次终端项目的旧 PID 文件，防止读到上次 PID。只操作明确授权的项目 PID 文件，不能照搬原版对任意已有路径直接 remove 的风险。环境取 none、指定文本或文件，原版文件读取失败忽略。按行识别 `export KEY=value` 或 `KEY=value`，值至少一个字符，去首尾引号，同名后值覆盖。Swoole CLI 在对应文件存在且变量未设置时补 PHP 与 CA 环境，只属该消费端。主、附加端口不自动生成其它命令或服务。
- **T5 · ADAPT**。 `src/fork/util/MacTerminal.ts:15–57` 对真实 Terminal.app 发 activate 和 do script。先 cd 到引号包裹的项目目录，失败退出，再校验环境名 `[A-Za-z_][A-Za-z0-9_]*` 并按字面值导出。选定 binBin 存在时把其目录前置 PATH。运行文件路径作为单个 shell 字，命令保留原文和换行。仅 sudo 项目在可见终端用 `/usr/bin/sudo -- /bin/zsh -lc` 接收一份完整负载，应用不接收或保存密码。脚本层转义反斜杠、双引号、回车和换行，缓存目录唯一私有 .scpt 文件权限 0600，文件路径作为 /usr/bin/osascript 的单个参数。成功失败均清理，清理错误不能覆盖派发结果或导致重放。防止命令和环境值进入诊断。
- **T6 · ADAPT**。 `src/fork/module/LanguageProject/index.ts:157–182` 和 `src/fork/Fn.ts:357–404`。派发失败立即返回原错误，不再等待 PID。派发成功但未配置 pidPath，显示 `setup.module.hadOpenInTerminal`（已从终端执行，无法获取执行结果），项目不标记运行，不能推断外部命令成败或承诺退出回收。配置 pidPath 时等项目自己写入。立即读一次，缺失或空再每 500 ms 等待，最多重试 20 次。读取异常或最终仍空返回失败。Terminal、osascript 及其退出码均不能代替项目 PID。终端输出留在系统终端，不能假定已重定向到应用日志。
- **T7 · ADAPT**。 `src/fork/module/LanguageProject/index.ts:42–90`、`src/shared/ServiceProcessIdentity.ts:75–214`、`src/main/core/{IPCHandler,ServiceProcess}.ts`。项目 PID 进入普通服务生命周期，复用现有 OwnedService 监管。按项目和启动代次隔离相同运行时的多个项目。fork 对十进制 PID 大于 4 才生成 [PID, 语言, 启动身份]，创建时刻在本次启动与登记间，macOS 采样精度为秒，最多三次。原版 UI 仅查正安全整数，采样失败仍可能显示运行。停止时根消失、证明缺失或不符均过滤为空集，成功终态可清掉原代次。新版不得把无证明的 PID 当作可信所有权，不能凭端口、进程名、旧文件、后来重新采样的同号 PID 或终端进程组接管。确认根后才收集同一快照的后代，TERM 后等 500 ms，复查仍属原目标才 INT，最多 10 秒确认退出。查询失败或残留不能按已停处理。
- **T8 · REUSE / ADAPT**。 `setup.ts` 按模块共享项目，换页不结束服务。`src/main/configs/page.ts:18–27` 和 `src/main/ui/WindowManager.ts:276–287` 主窗口关闭只隐藏。外部终端标签关闭和命令自然退出没有专属回调，原版 `ServiceProcess.statusOf` 仅读内存。沿用现有真实进程状态复核，不能用窗口消失推断服务已停。`src/main/Application.ts:1229–1252,1308–1316`、`src/main/core/{ServerManager,ServiceProcess}.ts` 真退出先封闭新请求，再排空已受理生命周期和 fork 请求，最后并行停止冻结代次的登记实例。超时撤销、迟到登记无效。一项失败保留诊断，其余继续。重开应用不按历史 PID 自动恢复。无 PID 或结果未知的外部命令无登记可供清理，不能关闭用户 Terminal 窗口或杀无关会话。

## 历史与必须延续的回归

在原版以 `git log -S` 追踪 runInTerminal、startOperations、captureServiceProcessIdentity、retryEmpty 和 runMacTerminalCommand，结合 `git show` 核实。 `1f3ddda2` 一次性意图，`7c23438a` 批量停止共享首次进程表，`f84aed13` 启停互锁、清旧 PID、空文件重试和启动身份证明，`1a276797` Unix 创建时间，`96a8f0bf` macOS 终端与凭据边界，`bae40f9f` 附加端口保持一次启动。现存 `scripts/language-project-ports-test.ts:220–241,519–532` 执行后台启动和按返回 PID 停止，检查终端参数、主端口去重及共享停止入口。`scripts/renderer-operation-boundaries-test.ts` 导入该测试。

`885e2c2b` 删除前可用 `git show 043533fa:scripts/macos-custom-terminal-test.ts` 复核。第 85–204 行覆盖带引号与反斜杠的路径、多行命令、环境字面值、工作目录、PATH、单份 sudo 负载、普通命令无 sudo、单参数脚本路径、私有权限、派发失败不等 PID、双重失败保留原错、清理失败不重放。该测试模拟 osascript 和 PID，用真实 zsh 检查解包后的负载。同期 `scripts/unix-process-list-test.ts:68–105` 复核创建时间一致、复用 PID 过滤和匹配后回收。同期 `scripts/windows-privilege-edge-test.ts:209–236` 的共享 ProjectItem 断言覆盖进度未结束、失败留 PID 和停止失败不重启，只取跨平台项目行为。

## 对照结论与待验

核实主审回传与独立清单一致。原版 UI 和 fork 对 PID 的信任程度不同，按现有监管收紧真实归属。普通启动、已登记项目的显式终端运行与单纯打开目录分流。上述补充不增加终端管理、密码存储、关窗代停或跨启动接管能力。前审仅阅读源码及历史断言，没有执行服务、打开 Terminal 或进行权限认证。

后审用临时登记和独立回环项目复验非服务、停止、忙碌、运行的菜单顺序与禁用，记录中英文同状态截图。分别验证单次派发、旧 true、重开、并发启停、默认重启、无 PID 提示、旧 PID、迟写、空文件、读错、超时、PID 复用、相同运行时的独立项目、自然退出、隐藏与真退出。派发成功后无 PID 或超时仍可能存在真实命令，夹具必须能自行结束并验证回收。模拟派发与真实系统 Terminal 的证据分列，未实际验证的授权或 GUI 状态保留待验。
