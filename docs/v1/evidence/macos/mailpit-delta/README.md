# Mailpit 增量证据 · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 58dcf162，首版 20242305，入口 14c2b8fb，安装校验和 MCP 8d4b8d9a。NSH 0.8.1 (98b97b1)，Rust 1.100.1。使用本机 rustup stable，默认 PATH 先找到的 rustc 1.86 低于锁文件所需版本。只验开发宿主，非发行包；包含起点已有公共 UI、Homebrew 及 wire 工作区差异。窗口使用独立 HOME、ZDOTDIR、FLYENV_POC_HOME、回环端口，测试期间不编辑宿主源码；AppKit 驱动的 frozen 检查拒绝 rebuilt、二次连接与热重载。第一轮复用的 [服务证据](../mailpit-service.md) 和 [日志反例](../../../reviews/mailpit-service-post.md) 只覆盖仍相同的生命周期、文件所有权和游标逻辑。

## 复现

从仓库根运行。BIN1 与 BIN2 指向本机 1.30.1 和 1.31.2 的 mailpit 可执行文件，OUT 是仓库外空目录。系统 Homebrew、MacPorts、用户 PATH、真实邮箱和外部接收者不参与写操作。

```sh
export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable
export FLYENV_TEST_MAILPIT_BINS="$BIN1:$BIN2" FLYENV_MAILPIT_BIN="$BIN2"
cargo test --locked -p flyenv-mailpit --test releases -- --include-ignored --nocapture
cargo test --locked -p flyenv-mailpit --lib
cargo test --locked -p flyenv-application --test mailpit_service -- --include-ignored --nocapture --test-threads=1
cargo test --locked -p flyenv-application --test mailpit_mcp -- --ignored --nocapture
nsh test tests/ui/Mailpit.test.tsx --target macos
python3 -B tests/ui/verify-mailpit.py --mailpit "$BIN1" "$BIN2" --screenshots-dir "$OUT"
python3 -B tests/ui/verify-mailpit-delta.py "$mode" "$OUT" --bin "$BIN2"
python3 scripts/check-migration.py --probe module.mailpit --include interaction --include files --include panels --include terminal --include cache --include wire --output "$OUT/probes.json"
```

## 入口、服务、配置与日志

- 14c2b8fb 初测、8d4b8d9a 持久链重拍的 [首次服务页](first.png) 只预置两个扫描目录、空偏好，未向展示进程注入 Mailpit PATH。先读取 1.31.2 的持久选择和选中状态，再点 1.30.1。旧脚本直等虚拟侧栏超时，改为滚动查找。第二次磁盘已选 1.31.2，组合断言超时；移除借用的 label-only 禁用策略，保留原生直接选版，拆开默认与手选。首次 SMTP .invalid 投递、API 读回、停止再启动临时箱为空均通过。最初只等 SQLite 文件出现的后续投递遇到 ECONNREFUSED。
- 8d4b8d9a 的持久部分改等两个监听同 PID 和 HTTP readyz。PID 5335 已恢复收件，随后旧日志按钮 log-tools 不存在。改用当前 ⌘F 搜索，--persistent-only 只准备重启链所需状态，完成两次窗口。Web 62838/capture/ 与 SMTP 62839，首个 PID 5765，配置重启 5812，换版 5850，重开 6026。实际正文与同一条消息 ID 保留，最后两端口关闭。见 [服务](mailpit-service.png)、[配置](mailpit-config.png)、[日志](mailpit-log.png)。
- direct 在失效偏好下不点版本，受控 socket 占用同一 Web 端口。两次失败均只有一条顶部错误、无旧通知，居中 y=16。第一次手关，第二次 6.5 秒后自动消失，释放监听后可直接重试启停。见 [错误](error.png)、[运行](running.png)。common 从 [常用配置](common.png) 输入 217 立即保存，切回[原文](edited.png)后磁盘 MP_MAX_MESSAGES=217；再次保存 mtime 不变。两项均退出 0。
- 源模板 44 项、12 个文件入口、14 个布尔项。最初测试误计 16，按固定 Config.vue 的 options 重新枚举为 14。NSH 字段测试覆盖同前缀、重复末项、混合换行、值内等号、禁止换行注入与全部字段启停。后审指出两个保护项重勾值不一致，改 true 后复测通过。此阶段的私有路径及强制布尔限制已被末节的原版对齐替代。
- 20242305 对应 Rust 服务验证首轮 5/6。1.30.1、1.31.2 的双监听 62314/62315，PID 97838、97904、97938；端口冲突保留原 PID，迟发失败回滚保留首封邮件。异常退出后两版 PID 分别 97988 → 98000、98017 → 98030。旧探测缓存、配置冲突、日志目标切换和轮转均通过。新增 TLS 场景因 MP_TAG=fixture 被引擎拒绝，独立复现定位 tag filter。当时加入的引擎语义校验在最终定界时删除，原测试用 fixture=subject:fixture 单测，HTTPS 62449、SMTP 隐式 TLS 62450、POP3 认证及 STAT 62451 同属 PID 98727。第三端口占用拒启，指定版本启动未改变页面偏好。
- logs 先写旧文件、轮转后写入多字节“rotated-日志”，刷新与取消清空保留原字节，确认仅清空新文件。logs 和 reveal 的 PID 限定 AX 驱动分别在 Finder 见证私有目录内选中的 mailpit.log 和 mailpit.conf，随后关闭本次新开的窗口。

## 界面与消费者

- 固定原版独立 Electron 组件用 [同序两行](rows.json) 复拍，第二行 1.30.1 运行，首行 1.31.2 停止。原版 [截图](original-mailpit-service.png) 与 [日志](mailpit-renderer.log) 对照新版 [服务页](mailpit-service.png)，1200×800 英文浅色，Service / Version / Configuration / Log 顺序一致，运行行显示停止和重启，绿色入口随运行状态出现。原版夹具代替了生产外框与其他页，不能证明整窗同状态；原生行高、悬停环境标记及侧栏存在可见差异。
- frames 的首轮虽执行完毕但检测到 rebuilt App.tsx，废弃。8d4b8d9a 重测退出 0。[800 中文深色](compact.png) 横滚时 Alias 移动超过 20 pt，操作与服务列移动小于 2 pt；[横滚](scroll.png)、[详情](detail.png) 返回、[1440 延续折叠](wide.png) 和 [切换展开](folded.png)，对照原版 [800](original-mailpit-800.png) 与 [1440](original-mailpit-1440.png)。
- 真实 MCP HTTP 工具在独立 HOME 中仅对测试请求逐次批准。list_services 和 get_service_exec_info 命中指定 bin、两份配置和默认日志；启动、重启 PID 3900 → 3913，HTTP readyz 和 SMTP 端口 62740/62741，停止后均不可连。group 从[正式启动组](group.png)创建并启动 Mailpit，PID 6524 同时监听 62898 和 62899，侧栏停止后双端口释放。
- commands 写入备注并确认受管环境与别名，[菜单](menu.png) PATH 在 Alias 前。[别名](alias.png) 在私有 zsh -lic 下运行 maillocal version --no-release-check，解析到 1.31.2，未修改系统 PATH 或个人 shell 配置。

## 版本与公共检查

- 20242305 的 releases 两项退出 0。真实目录 22 行，首项 1.35.1；校验并安装后刷新可执行版本，过期身份和额外文件均阻止删除，确认删除保留模拟用户数据库字节。无收据目录不纳管，拒绝非法版本。后审要求安装校验与扫描同用离线回退，8d4b8d9a 抽出 probe_version；新测试证明退出 0 但 banner 不可解析触发一次回退，取消不重试。模块单测 2/2。
- install 初轮离开再返回时已安装，点击实际打开卸载对话框，不能作为取消通过。改在同一 attach 请求的 0 B 时离开并返回，[取消](cancelled.png) 无安装目录，重试真实网络下载。[空根首入](catalog.png) 自动打开 Static，有 Homebrew 无 MacPorts。2× PNG 在 y=470、x=1016 起 435 px 扫描，[起始](starting.png) 0 B 填充 0/412 px，[接收](receiving.png) 1% 填充 3/412 px。[完成](installed.png) 收据 SHA-256 b4a10f859ceaef30f19aa320571a4ea0c885d127e67dcede2bb4da66dd15443a。强制删除返回再取消保留收据，输入 Force Delete 确认[移除](removed.png)后目录消失。
- [十组公共探针](probes.json) 分套退出 0，覆盖配置、别名、安装表、日志、包目录、分段控件、服务表、静态下载及终端隔离。架构 --runtime 和 --self-test 分别通过。check-wire.py --self-test 匹配 82 个 DTO/枚举与 602 个模块方法。未改变专属 webUrl 的 wire 类型。ohmyrust doctor 退出 0 但可选工具 degraded，未执行全仓 gate。nsh check 在已有 Neo4j/Module.tsx:76 报 ProcessStatus 缺 generation，未改其他模块。

## 后审增补

- 09f6c9e7 增加异常退出通知和消费者验证。exit 用延迟两秒后 exec 的测试包装器见证[启动禁用](starting-service.png)，核实运行收据、真实监听后终止 PID 9957，出现[一条提示](exited.png)，关闭后等待三秒没有重放，新 PID 10042 正常停止。tray 首轮菜单超出可见范围，夹具只显示目标服务后关闭主窗，真实菜单停止 PID 9754 并释放 63179/63180。
- files 在真实打开与保存面板分别取消两次、导入后核对未保存源、另选目录导出 mailpit-custom.conf、重开检查定位。覆盖 Cancel 保留 protected，Replace 后读回导入字节。logs 的[新文件](rotated.png)覆盖多字节轮转。公共 LogReader 补充长行和滚动边界。
- 同一 Rust 命令仅筛 authenticated_local，PID 9420 的 63158/63159/63160 分别验证 HTTPS 未登录 401 与登录读信、明文投递拒绝及 STARTTLS LOGIN 实投、POP3S 登录 STAT 一封。cargo test --locked -p flyenv-application --test mailpit_cache -- --nocapture 开三个独立进程，同根两个夹具累计探测次数 [1,1] → [1,1] → [2,1]，只重探变动文件。
- 1f02814b 按原版内联终端替换弹窗后复测 brew 和 upgrade。正式[目录](brew.png)确认私有 1.991.27 标识，真实 PTY 运行替身 brew，跨页[重连](brew-reattached.png)，安装后刷新，取消卸载零调用，确认只执行相同私有路径的 homebrew/core/mailpit。两份私有 keg 的[升级预览](preview.png)与清理均取消，零变更。nsh test tests/ui/PackageCatalogUpgrade.test.tsx --target macos 11/11，含 revision、失效快照、元数据失败保留普通操作。没有在系统 Homebrew 实装、升级或卸载。
- 目标类型检查 nsh check -- --project /tmp/mp-only.json 通过。该临时 JSON 继承仓库 .nsh/tsconfig.json，include 只含绝对路径 src/modules/Mailpit/**/* 和 tests/ui/Mailpit.test.tsx。应用三项 Mailpit 测试的 cargo clippy --locked -p flyenv-application --test mailpit_service --test mailpit_cache --test mailpit_mcp --no-deps -- -D warnings 通过。
- recovery 在私有缓存写入 broken，启动后 1.35.1 重新下载 10549683 字节与收据哈希一致。前两次按自带 bin 的 URL 编码定位启动和选中都超时，检查 ServiceManager 的唯一 PoC 行规则后使用 poc-1.35.1。PID 13439 监听 63506/63507，点击收件箱后 lsof 见 Google 浏览器进程 83394 的三个连接与 Mailpit 双向对应。SMTP 实投后取消卸载保留同一 PID 与收据，确认[运行中删除](running-removal.png)后双端口释放、包目录消失，SQLite 只读查询 mailbox 仍有一封。

## 最终边界与定向复测

a336eee2 固化上述观察。用户指定完全对齐原版，FlyEnv 负责交接，不测试第三方引擎或模板本身。b0c80232 替代早期仅回环、强制保护项、私有输入路径及 MP_TAG 等业务选项限制。新建模板与原版 macOS 文件一致，Web、SMTP 和 POP3 默认地址均为 0.0.0.0，使用已有配置时不覆盖。测试只用 127.0.0.1 高端口。早期 SMTP/POP3 等读回仅作为当时的连通证据，不要求复验引擎。GUI 及手工配置共用同一份原文。相对路径继续从模块数据目录解析；读取和确认清空只接受 logs 子目录或 .log/.out，拒绝链接、身份变化及受管元数据。应用不负责用户配置的外部数据库、转发端或 Webhook 的服务质量。

- Fields 与 Hints 按原版更新后 Mailpit.test.tsx 通过。settings 和 launch_command 的新测试对 Command 取实际环境，核对非 MP_ 不注入、重复末项、空值、嵌套等号、未来字段、外部配置文件、远程存储、Webhook 和 TLS 标志，未启动外部通信。handoff 在冻结正式窗口检查[初始配置的常用项](original-defaults.png)，改为回环和自定义字段，经常用与原文往返保存，字节相同，[PID 18022](handoff.png) 同时占用 63804/63805，停止后释放。
- 后审发现通配与具体地址切换误撞旧进程。新增 preflight_only_skips_the_current_listener_range 只允许同族同端口同地址或通配重叠跳过预占，其余继续检查。解除引擎文件后缀限制后，cargo test --locked -p flyenv-application --test mailpit_service -- config_retains log_confirmation 2/2，外部目录带空格、无后缀数据库、.out 日志的目标变化和轮转拒绝旧 ID。模块 Clippy 首次报告冗余 mut，移除后 cargo clippy --locked -p flyenv-mailpit --all-targets -- -D warnings 通过。
- 公共复用另验 cargo test --locked -p flyenv-core --lib package_manager::catalog:: 42/42。缺失元数据的 sample@4 不产生安装行，sample 和 sample@2 保留；第三方 tap 未信任与普通缺失分别报告，独立 core 保留。Mailpit 只有 Direct，无第三方 tap 或额外授权按钮。版本修订、同版误报及链接冲突有共享反例。cargo test --locked -p flyenv-application --test homebrew_upgrade public_routes_verify_cleanup_and_upgrade_boundary 在私有替身通过。
- nsh test tests/architecture/StaticController.test.tsx --target macos 与 Homebrew.test.tsx 各 1/1，发布成功和刷新失败分开，重试不重复安装。cargo test --locked -p flyenv-terminal --test pty providers_can_reuse 通过，同键 console 不同 namespace 不能跨接，真实 PTY 句柄不同。TerminalProviders 补同数字句柄的模拟通道，隐藏的 alpha 结束不影响 beta。
- external 在 b0c80232 冻结开发宿主（附新驱动）验证旧配置原样读取，外部目录文件创建，PID 19643 对应 63942/63943，运行时无附加底栏，停止回收后恢复默认只改草稿，保存后磁盘与默认文件相同。

## 审查对应关系

49cc012d 汇集 b0c80232 的最终开发宿主交接证据。下表中的状态指 Mailpit 所在完整渲染窗口与模块的业务状态。原版使用真实 Vue 组件、原版 CSS 与外框布局，侧栏内容留空；不同应用的原生窗饰、行高及非目标导航不作像素等同。对照代码在 tests/parity/original-renderer/mailpit-*，驱动在 tests/ui/verify-mailpit-delta.py。原版复现使用 python3 tests/parity/verify-original-renderer.py --views mailpit --mailpit-fixture docs/v1/evidence/macos/mailpit-delta/rows.json --screenshots-dir "$OUT"。

- core.entry　首次进入 Email Server 下的 Mailpit，未选行即看到 Service，磁盘与界面同选 1.31.2。

- core.failure　direct 占用 Web 端口连续两次拒启，释放后原行可启动并停止。

- core.scope　固定原版 Index.vue 对照正式 Module.tsx，复用 ServiceManager、VersionManager 和配置日志组件，Composition 只注入共享 sessions。

- ui.frame　原版与原生全窗对照 800、1440 中文深色单行停止，1200 英文浅色双行次行运行，详情返回与侧栏收展见 frames。

- ui.controls　空安装跳版本，安装后服务行出现，启动中按钮禁用，运行才显示收件箱，异常退出恢复启动。

- ui.extras　Index.vue 四页顺序一致，行菜单 PATH、Alias，版本 Static、Homebrew，无 Port、独立右键入口或状态底栏。

- interaction.nested　从常用配置改值立即保存，切原文读回 217，重存跳写，另验别名弹窗与覆盖取消。

- files.write　导入只改草稿，另选目录导出后逐字节等于输入，原配置未动。

- files.collision　已有 mailpit-custom.conf 首次冲突取消保留 protected，再确认替换为完整导入内容。

- panels.native　files 两类面板连续取消和重开定位，reveal、logs 在 Finder 核实配置与日志选中。

- service.direct　external 从正式行按钮启动 PID 19643，回环 63942、63943 同属目标，停止后两者释放。

- service.transition　延迟两秒观察禁用，启动收据匹配 PID 9957，异常退出后新 PID 10042 可正常停止。

- service.consumers　组 PID 6524、侧栏启停、Tray 关闭主窗后停止 9754、MCP 重启 3900 到 3913，浏览器接入 63506。

- messages.error　占用端口错误顶部 y=16 水平居中，仅一条，旧 notice-close 数量为零。

- messages.lifetime　第一次手关，第二次等待 6.5 秒自动消失，异常退出手关后再等三秒不重放。

- installations.first　空偏好首扫先检查 1.31.2 选中，再手选 1.30.1；另验失效偏好、空安装与重开。

- installations.coexist　两套外部版本同屏按版本降序，实测换版 PID 5850；解析不到版本才离线回退，取消不重试。

- installations.path　私有登录 zsh 解析 mailpit 与 maillocal，前者命中目标 bin，别名执行返回 1.31.2。

- installations.rows　横滚时 Alias 位移大于 20 pt，操作和服务列漂移小于 2 pt，另核对备注与命令菜单顺序。

- versions.catalog　实际发行目录 22 项首项 1.35.1，StaticVersions 区分读取失败与重试空结果，Brew 只查询 mailpit。

- versions.change　新装目标经 PoC 行运行，卸载取消保留 13439，确认后删除包并释放监听，数据库保留。

- static.initial　真实 0 B 首帧的 2 倍截图中横向填充 0 像素，另有仅收到 1 KiB 的组件反例。

- static.partial　真实下载 1% 时填充 3/412 像素，完成后核收据摘要，未用完成态替代中间态。

- static.cancel　离页返回取消未发布，重试成功，另置 broken 缓存后重新获取 10549683 字节并核对摘要。

- packages.partial　独立 core 元数据保留，缺失项及未信任 tap 分开处理，ManagerTable.blocked 在 installationKnown 为假时禁用安装。

- packages.trust　单一官方配方无第三方 tap，私有管理器内联安装退出后重读，首次取消未卸载，确认命令限 homebrew/core/mailpit。

- upgrade.preview　两个 keg 的升级与清理预览取消均无写入，公共用例覆盖 revision、同版、链接冲突和失效快照。

- config.persist　旧配置读取后恢复默认仅替换草稿，保存才与默认文件一致，外部修订冲突拒绝旧写入。

- config.effective　原文经常用页往返保留额外字段与等号，启动 Command 保留远程地址，PID 18022 实际监听修改后的双端口。

- logs.rotate　轮转追加多字节新行，取消保留字节，确认只清新文件，路径切换和 .out 轮转拒绝旧身份。

- tasks.owner　Static 在离页时仍可取消，Brew 私有 PTY 离页再连，公共 Homebrew 探针合并同目标请求。

- tasks.partial　StaticController 与 Homebrew 探针验证成功副作用保留，刷新失败单列且隐藏完成仅通知一次。

- terminal.session　不同 namespace 的真实 console 不能互相恢复，模拟同句柄 alpha 退出时 beta 仍可用，Mailpit 内联会话可重连。

- cache.restart　同根三次独立进程枚举两项，探测累计从 1/1 到 1/1 再到 2/1，未改项未重探。

- wire.contract　静态注册走标准服务路由和专属 webUrl，停止时 null、运行时 URL，真实序列化与漂移负例通过，未引入动态注册代次。
