# Node 项目普通前台进程监管独立前审

Reviewer visual。行为编号 `node.project-foreground`。**允许实施 macOS 普通用户、私有登记项目、前台命令或文件的多项目监管子段。** 项目用稳定 ID 关联元数据、状态和操作，已有运行进程保留启动时绑定的 executable、进程组、身份及代次。基础运行既不等同外部系统终端，也不含 sudo、系统服务及未迁移的历史 PID 控制。

原版固定 c39c72d。LanguageProjects/ProjectItem.ts 将同一项并发 start/stop 合并，并等待已经在途的相反操作。ASide、启动组、项目表格与退出都会调用同一 owner；Project.ts 只有 stop 成功才对运行项目执行编辑/删除，并决定是否重启。fork/module/LanguageProject/index.ts 将 path、runCommand/runFile、binBin、环境、PID 和日志配置转给 fork/util/ServiceStart.ts。原版 Unix 普通执行以用户 shell 处理 command，file 按路径执行；选中的 Node 的父目录前置 PATH。非空项目路径是工作目录。envVarType 为 none/specify/file，原版按行接收 KEY=value 或 export KEY=value；会剥离外侧引号。端口字段还负责展示和打开地址，默认 3000 并不会隐式生成 PORT 变量。

- 调用必须引用本模块已登记项目。启动前确认工作目录、输入文件、项目绑定的已验证 Node 和环境来源均可用；失效路径或旧选择给出可操作错误。项目 A 没有运行权限或配置错误时，项目 B、其绑定和 shell 环境应维持。遇到不支持的 env 文件/终端/提权模式需返回明确失败，不能以默认 Node、宿主个人登录 shell 或静默空环境成功。原版会忽略部分 env 文件读取异常，这里应校验用户实际选择的依赖。
- command 与 file 明确区分。用户明确登记的 shell 命令按其语义运行，工作目录、文件路径、环境值作为独立数据。file 验证真实解释器和执行方式，保留原文件权限；原版普通 file 分支可能 chmod/chown，应有意避免改用户文件。输出日志/状态由当前项目拥有。普通运行的调试诊断避开完整环境、口令或命令正文；不要据回显/旧 PID 或端口占用认领外部进程。
- 启动回执是本次直接启动进程/受管进程组的可核验身份，不是持久化展示状态。原版 captureServiceProcessIdentity、stopRegisteredServiceProcesses 检查启动时间和登记，支持真实后代退出；7c23438a 复用停止快照，96a8f0bf 是 macOS 权限边界修复。验证同启去重、并发 A/B、停止 A 后 B 仍监听、子进程回收、自然退出、非零退出、停止失败/超时保留可重试、晚到代次、应用退出/宿主异常的清理。外部 PID（包括回环响应进程）和未知旧 PID 绝不能作为随意终止句柄。外部用户配置的自定义 pidPath 单独验收，严禁默认覆盖旧文件。原版 openInTerminal 无可认证 PID 时可能返回无受管 PID 的终端结果；不得作为已运行按钮的成功回执。应用内 PTY 与系统终端需要另验 session 的真实生命周期。
- 真实验收选两套不同 Node，私有项目 A 使用命令、B 使用真实启动文件；通过各自回环服务回读 cwd、process.execPath、项目环境、父/子进程身份。至少一次选择变更、坏文件启动、无权限/停止失败及另一个项目继续响应。运行中编辑/删除应拒绝或采用真实 stop 成功后再继续的策略并说明，不能删登记后遗留运行进程。被隐藏项目仍由它的 owner 监管。禁用 sudo、后台守护自行脱离控制范围、未实现的其他 shell 模式和其他 OS 应逐项记录。

**独立执行。** 从固定原版 ServiceStart.ts 提取真实 buildUnixCustomerServiceStartScript 及其引用的两个引用函数。以两个临时无副作用脚本、隔离 HOME/ZDOTDIR、真实 Node 22.23.3 与 22.14.0 分别运行 command 与 file 分支。两者的真实 PID 和原版输出标签相等，实际可执行文件、cwd、合成环境与预期相同；两子进程自行结束。原版 scripts/language-project-ports-test.ts 已通过其 PID、停止和快速编辑回归。未使用个人项目、全局 npm、外部终端或提升权限。

PARITY {"target":"module.node","behavior":"node.project-foreground","platform":"macos","reviewer":"visual","categories":["PROCESS","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/LanguageProject/index.ts","expected":"普通前台项目按登记 ID 归属进程，独立停止、组控、失败恢复和退出回收保持原行为。","scope":"普通前台项目按登记 ID 归属进程，独立停止、组控、失败恢复和退出回收保持原行为。","forward":"node.project-foreground.forward","reverse":"node.project-foreground.reverse","start":"3cca37462e839e5d330dd2ed3ff314ec2deebfe0","dirty":{}}
