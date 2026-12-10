# Node 项目配置、日志与 npm scripts 独立前审

Reviewer visual。对照 c39c72d 的 LanguageProjects/{Project,ProjectEdit,ConfigViewer,LogViewer,config,index}、Conf/{drawer,setup}、Log 和 Nodejs/projects/{package,scripts/index}，准入以下两个可单独验证的子段。历史 623371a8、28373a21 建立 Node 项目与软件包入口，36e08db5 迁移到公共语言项目，96a8f0bf 收紧 macOS helper 入口。已有项目登记、前台运行、package.json 只读清单均可复用。[登记前审](node-projects-pre.md) · [运行前审](node-project-run-pre.md)

| 原版入口与实际状态 | 可执行的迁移与验收边界 |
| --- | --- |
| 已登记配置 | 菜单仅在 configPath 非空时开放，75% 抽屉依原登记顺序显示名称，默认首项；切换时按已存在文件重新加载，扩展名决定编辑器语言，只有原文。ProjectEdit 的选择器允许选择隐藏或项目外文件，空名称自动取 basename，取消不改草稿。共用 Conf 提供打开、保存、自定义导入/另存；原版非 Windows 对 /etc、/private/etc、/opt/local 下文件禁用。项目的 .flyenv 编辑入口另走固定路径。|
| 目标与保存 | Rust 从本项目 id 与已存登记决定目标；不能把界面传入的任意绝对路径直接当成授权。私有/项目根内无别名文件可先实装。原版可选择外部文件；若先限定根内，需明确标出外部目标暂不可用；后续按真实选择授权文件身份。相同 basename、同名项目、改动或删除登记、在 A 打开期间切 B、草稿取消、旧 revision、文件链接或替换、编码/换行、保存期间关窗都要按实际目标区分。缺文件、空文件、权限错误有各自状态。配置保存不能借用模块默认 Node 去重启无关项目；原版 Conf 的 module.isService/current.run 判断和具体项目运行身份不同。 |
| 项目日志 | 所有项目均有日志菜单。原版 LogViewer 的 75% 抽屉固定前两项是 module-customer/<id>-out.log 与 <id>-error.log，再附加该条登记的 logPath，并默认选 stdout。每个来源进入公共只读 Log 和工具。新产品以实际受管项目 stdout/stderr 为准；另列自定义来源。缺失、已存在空文件、增量追加、轮转、读取失败、清空后新的增量、切换 delay 都需覆盖；清空与打开按当次项目/文件身份执行。取消、失败、删项目或并发换文件均须保全其它文件。真实项目应分别写 stdout/stderr 以验证二者没有串流。 |
| package.json scripts | 原版直接读该项目根的 package.json 并按 Object.entries 保留脚本顺序。按钮各有 npm、yarn、pnpm；命令正文点击复制。点击行内执行时传给工具的语义为在项目 cwd 运行 npm run NAME、yarn NAME、pnpm NAME。原版调用 runInTerminal，没有写回 manifest、安装依赖或启动服务实例。缺文件或坏 JSON 原版显示空对象；已有新版可保留区分错误和重试。 |
| 命令身份与进程 | 以登记 ID、manager 枚举及清单中的准确名字定位，在 Rust 启动前重新读取并复核当前 manifest；带空格和特殊字符的有效名字应保持一个 argv，传给对应 manager。运行项目已选 Node 应按原版终端环境与新版受管策略记录归属；未绑定时按已声明策略，缺 manager 给出明确可重试错误。保留真实退出码、stdout/stderr、取消或关闭、同一项目与不同项目操作的确定身份。原版使用外部终端；若新版先交付受管任务，保留外部终端/交互式 PTY 的差异。scripts、依赖变更、服务 Start 和全局包管理各自留有独立入口。 |

独立运行从固定版 scripts/index.vue 实际提取并执行 scriptsData 与 runScript，隔离 IPC 收到三次 app-fork:tools/runInTerminal，顺序与参数逐项相符。在临时带空格项目、私有 HOME、空 npm 用户/全局配置及隔离缓存，以 MacPorts Node 调真实 npm 和 Yarn 分别执行清单的 local-proof，两次均得到预期输出。pnpm 仅验证原版实际分发，未运行本机 pnpm；验证没有改个人项目、包管理器配置或全局安装。

追踪条目 `node.package-scripts`。本次独立审查人 visual。
