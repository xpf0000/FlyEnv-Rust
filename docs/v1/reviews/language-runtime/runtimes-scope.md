# 八项运行时独立前审

review_runtimes 独立前审。原版 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 连同当时 dirty.json 和 base/。先从原版正式窗口和历史调查，在 runtimes-original.md 冻结 R01–R17 并发送，再对照起点源码形成 runtimes-comparison.md，最后交换主审处置。仅进行只读审查和计划静态自检。没有把 UI、构建、系统操作或测试记为已执行。

## 前审处置

PASS 指下列已对齐的范围可以实施。没有签发后审或认可未验证效果。macOS 为本轮实测平台。下面的“正向”和“反向”都是待运行的用例和期望。既有保护依 AGENTS.md 原文“涉及既有安全保护、数据保护或强制平台约束的冲突，保留相关保护，明确记录差异及影响，单独处理。” 原版保护冲突不得记录成相同行为。源路径相对固定的原版根，起点路径相对 Rust 根。

| 独立项 | 原版入口及作用 | 起点差异和处置 | 正向核验 | 反向核验 |
| --- | --- | --- | --- | --- |
| R01–02 | src/render/core/AppModules.ts:7–22、components/Aside/Index.vue:352–367 先按 asideIndex 注册，最终语言侧栏按小写 typeFlag 排。各自 Module.ts、aside.vue、Index.vue 决定图标、标题和标签。 | PASS。src/core/AppModules.ts:113–138 最终顺序已一致，保留。入口的三页和图标按原版还原，Swoole 28 含四边各 1 内边，实际图形 26。 | 同尺寸双语核对正式入口、首屏项目、服务、版本管理和返回记忆。 | 其它模块和自定义顺序不变。空项目、未初始化、执行中禁组控，禁止单版本启停。 |
| R03 | src/render/components/ServiceManager/base.vue:27–159、EXT/index.vue 只有路径、备注、PATH、别名等操作，版本是文本。 | PASS。src/components/ServiceManager/Index.tsx 及 LanguageProjects/Module.tsx 沿模块能力移除纯版本点击选中持久化和空表切换。保留路径、错误、显式 PATH 与非语言消费者的现有行为。 | 加自选目录、刷新、错误行开目录，200 字备注 Enter/失焦保存，Esc 取消，PATH 和 Alias 只更改目标。 | 纯版本、空白处不写选择或发 IPC，空结果不加跳转。错误识别不产生授权，Windows 专属删除不进入 macOS。 |
| R04–05 | src/render/components/VersionManager/{index.vue,setup.ts}、static、brew、port 各自 index.vue 和 setup.ts，src/render/util/Brew.ts:50–82、src/fork/module/Base/index.ts:715–855。 | PASS。按各自实际来源，菜单、标题链接和变更动作核验。既有摘要、白名单、受管目标、所有者、私有临时目录、安装回执和授权边界保留。不借公共默认值加请求。 | 首开按 LibUse 或可用默认源。静态表可复制 URL、看进度和装态、安装卸载并重新扫描。校验本地缓存命中、过期和刷新。包管理器可复制命令和执行。 | 不点发布页不打开，复制不安装。未提供的分段不探测。下载失败不得呈现已装，卸载只处理原受管版本。缓存、网络和装态分别观测。 |
| R01、R05、R14 | src/render/components/LanguageProjects/{ASide.vue,ProjectItem.ts:277–286,index.vue,ProjectEdit.vue} 和 src/fork/module/LanguageProject/index.ts。 | PASS。crates/modules/{js-runtime,interpreters}/src/lib.rs 要按模块启用交互 sudo 和受管 PID。src/components/LanguageProjects/{Module,ProjectRow}.tsx 传递交互来源和正确 revision。保留后台无弹窗、进程归属、失败和授权保护。专属抽屉无 PID 按钮。 | 普通行启动、重启、侧栏和显式启动组逐项核实授权，普通抽屉受管 PID 与实际子进程一致，停止回收。侧栏同端口取首项。 | 后台组无凭据不弹窗。取消无残留。外来、旧 PID 不杀，停止失败不改正在用的配置，独立成功项保留。无 user action 不新增提权。 |
| R05、R06–07 | src/fork/module/Version/index.ts 和各模块 allInstalledVersions，多项目可独立并发。 | PASS。crates/modules/js-runtime/src/lib.rs:161–166 和 discovery.rs:88 共用扫描会相互失效。锁内等进行中的同模块扫描后重查绑定，保持请求期限和取消语义。 | 两个已绑定项目不同端口，冷启与慢刷新交错，两者各运行自己的版本，核对探测次数。 | 一个失败不连带另一项，等待取消或期限到期不启动、不重置期限。Bun 和 Deno 不互锁。 |
| R11 | src/fork/module/Perl/index.ts:131–142 MacPorts 按 /opt/local/bin/加当前名字判断。 | PASS。crates/modules/interpreters/src/lib.rs:551–577 与 crates/core/src/package_manager/catalog/port.rs:126 需补 Perl 专用 presence，沿用 Erlang 已有支持。Ruby 历史按端口自身登记判断，与原版用 erl 路径有别，单列待决。 | perl5 和 perl5.x 各自有无目标时动作和复制命令一致。 | 构造 port installed 与目标存在互相矛盾的两例，不影响 Ruby、Erlang 或其它端口。 |
| R15–17 | src/render/components/LanguageProjects/index.vue:586–609 与 Project.ts:84–167,347–371。专属项目快编同版本也走 setDirEnv。 | PASS。crates/modules/interpreters/src/lib.rs:294–300 缺 quick_environment，crates/core/src/language_projects/mod.rs:416,523,629 需只给两者补启用。 | 移走 .flyenv，改备注及端口后还原。RR 先同步已有配置。Swoole 非 Custom 重算命令。 | Ruby 相同备注不增写。无关字段保留。停止失败不改绑定、文件或运行者。仅备注不得引发重启。 |
| R15–16 | src/render/components/RoadRunner/{ProjectEdit.vue:244–561,project.ts:142–154}。选择配置不推项目目录，同项目新增主配置只在未登记时前插，切到非配置才去主项。 | PASS。src/components/LanguageProjects/ProjectEditor.tsx:144、src/modules/RoadRunner/Project.ts:93–99 需修正。保留根路径和受管文件保护。加号仍立即处理，常规保存校验和停止后才写。 | 空目录选择配置仍空。已含同名及其它配置切换后保留，重复选择不重列。Worker/Fileserver 创建和 Existing 局部更新。 | Custom/Octane 不生成默认 YAML。无关字段、注释、未托管的 command 不动。跨根、旧授权或停止失败不写。 |
| R17 | src/render/components/SwooleCli/{ProjectEdit.vue:264–521,project.ts} 编辑打开即补存在的预设配置。仅选脚本且目录空才推目录。 | PASS。src/components/LanguageProjects/{ProjectEditor.tsx:144,163,190,262,ProjectDraft.ts} 应补首次检查并处理 Windows 反斜杠、混合分隔符。 | 已保存 Hyperf 未登记 routes.php，初次编辑即显示，重开不重复。原生 Win 路径取父目录、文件名和相对命令。 | 取消不落盘。切 Custom 后延迟结果不覆盖新值。已有项目路径不变，RR picker 不代填目录，脚本缺失不自动创建。 |
| R13 | src/fork/module/SwooleCli/index.ts:87–117。仅受管安装时按缺失取 Composer、CA，逐个非致命。 | PASS。crates/modules/interpreters/src/swoole_release.rs:195–209 当前无条件请求，补每项独立检查。保留受管文件身份及禁止越界、覆盖编辑的保护。 | 缺两项按 Composer 后 CA 请求，首项失败仍尝试 CA。分别缺一项只请求该项。 | 完整包零附加请求，已有文件字节不变，软链接不越界。外部发现和普通探测均不取网络。 |

## 必须保留的未决项和归属

- 非 Windows 的 sudo 项目在 src/render/components/LanguageProjects/ProjectItem.ts:277–286 对所有非交互启动直接返回失败，即使已有凭据也不弹窗或新建终端。只有交互动作进入终端。另在 Windows 分支检查是否已有密码。预留旧绑定或更新版本时，保留现有可执行文件重验，区分标签和授权。
- RR6 独立 MCP 服务需要自己的配置、启动、PID、停服和日志证据。原版 src/main/core/mcpToolMetadata.ts 还列出 Swoole CLI 生命周期，SwooleCli 模块没有独立 FPM 启动。不能据清单在正式窗口添加服务控件。代码运行工具、MCP、托盘、启动组和系统终端若不在本轮实测范围，相应条目继续待验。
- 隐藏 additionalPort 旧数据可能令专属项目无法保存。src/components/LanguageProjects/ProjectDraft.ts:25–48 与 ProjectEditor.tsx:238–240 应验证有效旧值不丢、非法旧值不形成隐形且不可修复的阻断，不得为消除提示直接丢数据。
- Ruby 旧误判、.NET 目录提示与实际授权、RR 保存写入时序、Swoole 探测时原版覆盖受管配置而现有 macOS 扫描不覆盖也不补缺项、受管文件和进程保护等差异逐项核实。缺少决策依据保留未决。Swoole 旧扫描未补缺失文件的影响不能用安装时补文件替代。Windows 有已安装入口与专属路径处理，尚无同等安装和受管项目启动链。Linux 入口未验。不得把 macOS 证据外推。
- 按已有行为 ID 优先。BD1–5 和 R1–4 分别拟显式绑定 module.bun 和 module.ruby，拆出的 DENO1–5 和 PERL1–4 沿用对应旧条目的 source 并显式绑定 module.deno 和 module.perl。旧共用记录中该部分的历史和证据保留引用。脚本要求一项一目标，不能用同一行为 ID 同时签两个目标。四目标必须显式 acceptanceTarget。其它沿既有 ID。计划中的 reviewer 仅对应本次独立审查，迁入原前审文件后按本次身份更新 reviewDecisions.pre，保留原审查历史。
- 正向从原版到系统结果，反向从 TSX 到 Rust、子进程、文件、网络和拒绝路径。每组中命名的子场景须分别给出可定位的实测结果，不能以一个通过代替整组。每项 dirty 仅引用本项相关的起点改动，完整清单另有 dirty.json。下面的行仅为 pre 计划，未生成任何通过回执。
