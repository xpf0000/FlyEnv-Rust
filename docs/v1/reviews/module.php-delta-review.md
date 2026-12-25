# PHP 本轮独立审查记录

## PHPJ4 项目 PID 文件前审

`/root/php_pid_pre` 独立核对原版 `c39c72df` 与增量起点 `c622ed52`。原版 `LanguageProject/index.ts`、`ServiceStart.ts:310–460` 和 `Fn.ts:357` 在启动前清理旧文件，最多等待 20 次，每次 500 ms。f84aed13 修正空文件误判，普通启动回写去空白的 PID，停止使用已登记身份。脚本 `language-project-ports-test.ts` 覆盖正 PID 和停止派发。终端分支另行派发，缺 PID 时只显示派发回执。

起点实测 `php.ext.projectStart` 返回 `unsupported_config`。普通 PHP 项目由现有实例操作锁持有启动和回收，项目内独立 PID 文件只提供就绪证据，必须属于本次受管进程组。使用项目工作目录解释相对路径，拒绝外部路径、链接、活动 PID 和非 PID 内容。失败或取消通过原实例停止整组，停止不再读取用户文件。Terminal 和脱离监督组的进程仍待独立处理。

独立 reviewer 使用固定原版 c39c72dfa 和 Rust 起点 e022165d。以下记录其实际审查范围及结论。

## 前审

- PHP 五个页签、默认项目页、Composer 与服务开关已接入。共用 FPM 安装、配置和进程所有权，PHP-FPM 有独立注册。
- 原版异常版本行仍允许安全的目录入口。Rust 异常行仅显示路径和诊断。保留失效程序操作保护，目录行为仍待核。
- 原版 macOS 项目可交互式 sudo，并可等待外部 PID 文件。起点的 PHP 运行时未启用交互式 sudo，外部 PID 仍排除在受管启动之外。旧项目与目录授权使用 localForage。
- PHP 日志保留现有私有目录保护。扩展移除针对指定动态库。系统目录权限、托盘、文件面板、在线新建、同态图标测量以及 FPM 双向门禁记录继续开放。

## 增量后审

- 初审发现单测只检查能力开关。主审补查项目行实际路由并修正 PHP 工作区选项，替换为 PHP 操作层派发测试及中英文 AppKit 行点击回归。
- 补审认可 PHP 工作区显式启用 Terminal 派发，其他调用方保持各自默认设置。AppKit 代理收到项目 ID 与保存修订。Rust 操作测试捕获一次 `sudo` Terminal 调用，同一项目后台返回 `unsupported_config` 且无 PID。
- 公共探针回执的十条命令与摘要均可复用。真实授权、侧栏和启动组提权、外部 PID 与旧版导入尚无关闭证据。补审仅批准本轮项目行增量。

## 2026-12-25 验收增量复核

独立 reviewer `/root/php_pre` 核对真实目录选择、取消和持久化的测试路径，以及现代托盘从隐藏主窗停掉所点 PHP 项的断言。按补审建议，追加第二次取消前后存储字节相同，以及停服后同一宿主仍存活两项，均已复跑通过。此前开放的项目行真实 sudo 由本轮用户授权实测补证。[原生验收结果](../evidence/macos/php-goal-final/README.md#2026-12-25-增量验收)

## PHP 模块开关和全局手动启停前审

`/root/php_pre` 独立对照原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 与本次增量起点 `c15a293f9f37b77100693e442d451616193db296`。原版 `LanguageProjects/ASide.vue` 按项目顺序选择主端口的首项，并行启动普通项目和 sudo 项目，模块开关显示结果中的首个失败。两种托盘的 PHP 项通过 `APP:Tray-Command` 到同一个模块开关。未配置 PID 文件时，`fork/module/LanguageProject/index.ts` 在 Terminal 派发后返回无法获取结果，停服只处理登记了 PID 的项目。旧式全局手动启停同样调用项目模块，聚合各模块的失败。Rust 起点所有项目走托管启动，sudo 在后端被拒绝。

本次计划给 PHP 显式启动传入已保存的修订，复用项目行的 Terminal 操作。模块开关和全局入口分别使用已有的错误展示。验证同端口选择、独立普通项目同时启动、后台拒绝、派发异常和再次点击时实际停掉的进程。原版命名启动组对这项回执记录失败，后续成员按继续策略执行。PHP 工作区可在现有成员读取时一并请求 sudo 成员的修订，供手动执行复核，避免另读会写入 shell 列表的项目入口。原版 macOS 登录时在 helper 就绪后允许交互，Rust 宿主自动启动的差异单列。

## PHP 分组派发后审

`/root/php_pre` 核对实际 diff 和测试入口。按后审意见恢复只去重正端口的现有 Rust 行为，旧记录中归一化为 0 的端口可继续分别操作。命名组的新回执字段限定到 PHP 后端，保留旧请求形状和保存修订复验。补测全局开关、命名组顺序及共享端口的两种排列后复审通过。真实侧栏回执只证实派发，UID 结果仍开放。[运行证据](../evidence/macos/php-goal-final/README.md#2026-12-25-php-分组派发)

独立追踪确认，原版在 FPM 成功启动后从 macOS 模板覆盖 Nginx 通用 `enable-php.conf`。原版受管站点会改用版本专属 include，静态站点删掉该 include。Rust 受管站点直接用对应安装的私有套接字，Nginx 的版本专属兼容文件仅在缺失时创建。手写配置的通用文件已补验。[后审](php-fpm-post.md#通用-nginx-include-增量后审)

## PHP 失效安装行补审

`/root/php_nginx_pre` 对照原版 PHP/List.vue 的路径点击与 Rust 的扫描记录、规范化路径及 Finder 入口。目录验收通过。按审查意见在 PHP-FPM 页独立验证失效行的禁用操作，补测通过。[实测](../evidence/macos/php-goal-final/README.md#php-失效安装行)

## PHP 托盘和侧栏补审

`/root/php_nginx_pre` 核对两个托盘入口与 PHP 开关、真实 HTTP 进程身份及退出回收。侧栏与两种托盘分别触发隔离项目的 Terminal 派发，回执内容和文件属主共同证明实际 UID。两种托盘在隐藏主窗口后操作，原宿主仍在。此次审查通过普通单项目经典托盘启停与三个入口的一次性 sudo 命令。[实测](../evidence/macos/php-goal-final/README.md#php-经典托盘与-terminal-sudo)

## PHPJ4 普通服务后审

独立 reviewer `/root/php_pid_pre` 复审准入范围为 macOS 的 PHP 普通受管服务、项目内 PID 文件、同组进程。按初审意见增加运行中编辑预检，排除项目环境、脚本、解释器、配置、日志及同一文件的别名。按后审意见在十秒截止时再读一次，增加旧文件原位恢复、恢复冲突保留新内容与报告旧备份路径。后台启动脚本退出后由监管进程继续等待。macOS 复现组内只余僵尸时 EPERM，改为宿主在组长存活期间清理，宿主退出由管道观察进程兜底。独立复核批准上述增量。

原版按登记进程树发 TERM、INT 并逐个确认退出。Rust 复用私有进程组，TERM 后两秒清理整组。外部 PID 仅用作就绪和存活判断。保留进程归属和文件保护，拒绝活动外组、非数字旧内容、项目外路径和链接。相对路径跟随项目 cwd。Terminal、脱组服务、空旧文件及启动错误的 stderr 呈现仍有差异。宿主暂停超过三秒时观察进程可能先清组，EPERM 仍待覆盖。派生进程创建失败或停服本身失败时，析构恢复冲突的提示也待补验。

## PHP 新建项目在线补审

独立 reviewer `/root/php_pid_pre` 确认正式向导与 AppKit 原生目录、实际 Composer 创建、站点草稿和未自动登记的成功路径。按补审意见，临时配置清理常见 Laravel 外部连接覆盖项，另用不同 PHP 版本与 PATH 下的 Composer 副本，追踪两条命令的解释器、程序路径和自更新前摘要。四组合逐一有成功退出，间歇 EPERM 和应用内代理保留开放。[实测](../evidence/macos/php-goal-final/README.md#php-新建项目在线运行时矩阵)

## PHPJ4 Terminal 前审

独立 reviewer `/root/php_pid_pre` 对照固定原版 fork/module/LanguageProject、MacTerminal、ServiceProcessIdentity 与停止分支。Terminal 无 PID 文件时只有派发回执。配置后清旧文件，立即读并以 500 ms 间隔再读至十秒，记录 PID 的启动时间和关联进程。停止按应用权限发信号，root 拒绝时需保留运行登记。Rust 普通服务依赖受管组与子进程，Terminal 由系统应用创建独立会话。需要验证本次派发来源和服务进程的关联，覆盖超时、替换及拒绝信号，单次 UID 回执只支持派发结论。

## PHP 侧栏图标前后审

独立 reviewer `/root/php_nginx_pre` 前审核对原版图框与内距，后审目视六张整窗的两行并核对 Electron 布局记录。22pt 等比缩放和展开时右侧留 8pt 符合原版，两个定义共同继承。按全行纵坐标，展开标志边界为 (8,31,44,28)，折叠为 (23,31,44,28)。批准停止态的形状与位置。原版深色、运行色与整栏同态继续开放。[度量](../evidence/macos/php-goal-final/README.md#php-与-php-fpm-侧栏图标)

### Terminal PID 实现前反查

增量起点 e0151be0。补前审 /root/php_pid_pre 指出 tty、前台组和时间窗口仍可能把登录 shell 或同一窗口的后续任务登记为项目。沿用原版 f84aed13、MacTerminal、LanguageProject 和 ServiceProcessIdentity 的交互执行、可选 PID、创建身份及普通权限停止。起点两次 check_launch 对有 PID 的 Terminal 一律拒绝。仅在 PHP 启用 PID 文件且本次选择 Terminal 时，使用系统 zsh 和私有一次性本地套接字取得派发进程的内核身份，确认后才执行用户命令。以 macOS 进程创建时间和核实的父子链约束 PID，复用项目内文件保护及已有进程查询。私有握手用于补足 Terminal 跨应用没有 OwnedProcess 的归属证明，不新增联网、持久化配置或提权入口。登记后停止只对原身份树发送 TERM 和 INT。拒绝无关联、脱组后无法证明来源或文件属主不符的 PID，保留权限失败和超时证据。其余语言使用原能力默认值。普通受管 PID 的编辑和回收、无文件派发及 PHP 行操作均需回归。

## PHPJ4 Terminal PID 后审

独立审查 /root/php_pid_pre 复审通过 macOS PHP 普通权限 Terminal 项目内 PID 文件的派发根与可证明后代。按意见修正私有目录权限、登记冲突时保留停止入口、操作失败刷新及停服中轮询丢失重试句柄。复审后增加停止中轮询断言和第二次真实启动、侧栏退出取证。超时或身份失败时仍可能有已派发的命令，由界面提示检查 Terminal。root 文件属主保护、信号拒绝、失联后代和 sudo 运行中编辑仍开放。


## PHPN3/4 Composer PTY 修正后审

独立 reviewer `/root/php_pid_pre` 复核当前 diff 后通过。PHP Composer 创建改用 `reserve_interactive`，消除对 macOS 子进程身份查询的依赖。交互会话仍保留输出、取消和成功后发布。关闭运行中会话时先登记取消，关闭已退出且正在发布的会话时等待发布收尾。回归覆盖成功、Ctrl-C 与关闭抑制发布，以及关闭等待发布完成。其他模块的受管终端路径不在这次改动内。
