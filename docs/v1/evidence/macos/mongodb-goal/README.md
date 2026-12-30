# MongoDB · 2026-12-21 · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust aefb6185 + 本地已有升级、主题、ManagerTable WIP（未提交这些改动）。PATH 前置 $HOME/.cargo/bin，rustc 1.100.1、Node 24.14.0、mongosh 2.8.3 配 /opt/local/bin/node。独立数据根、临时回环端口。命令从仓库根执行，通过项均退出 0。

## 沿用

- [978d2163](../mongodb-owner.md) 及其中 eae1a62 签名预检沿用原生文件面板、源文件不变、同系列持久化和数据归属，另一行禁用已失效。[6289612a](../mongodb-installed.md) 选择和备注格式沿用，旧详情交互失效。
- [355ec3a3](../mongodb-sources.md) PTY 非零退出与管理器重验仍适用。系统包只读，未授权 sudo 安装、信任 tap 或全局 PATH 写入。[b768cf50](../mongodb-dbgate.md) 私有依赖、凭据、未认证 401、认证 200、插件查库、端口冲突、面板独停与联停。三日志保留既有文件接口，旧日志页证据失效。
- python3 tests/parity/original-renderer/mongodb-probe.py --screenshots-dir docs/v1/evidence/macos/original/mongodb-goal 生成[原版 8 图和度量](../original/mongodb-goal/)。固定原版 Main 子树，侧栏留白，文件和目录查询使用夹具。1200×800 en/light 与 800×600 zh/dark，选 7.0.34，8.2.9 在上，模板路径随数据根替换，日志 Waiting for connections，MacPorts mongodb 6.0.7 未安装。

## 服务与文件

    export PATH="$HOME/.cargo/bin:$PATH"
    export FLYENV_TEST_MONGODB_7=/opt/homebrew/opt/mongodb-community@7.0/bin/mongod
    export FLYENV_TEST_MONGODB_8=/opt/homebrew/opt/mongodb-community@8.2/bin/mongod
    export FLYENV_TEST_MONGOSH=/opt/homebrew/bin/mongosh FLYENV_TEST_MONGOSH_NODE=/opt/local/bin/node
    E=docs/v1/evidence/macos/mongodb-goal
    cargo test --locked -p flyenv-mongodb --test installed
    cargo test --locked -p flyenv-application --test mongodb -- --ignored --test-threads=1

80347f51 S1、S2、Y1、Y2。fixture 1/1 证明同版本路径分离、错误 banner 排除、轮转后旧确认冲突、当前文件可清、三个私有日志接口可读。真实 AppContext 4/4（41.44s），7.0/8.2 均由 mongosh 查询 WiredTiger 0.5 GB、reopen、verbosity 1、512 连接、173 ms、0.5 采样和 slowOp，授权模式未认证读取获 13，独立复制集名 local。拒绝 keyFile、需 keyFile 的授权复制集、fork、非法采样、外部 socket，不改配置。未建用户或初始化集群。其余入口覆盖两版写读、重启、晚到选择和端口冲突。新换版代码改变了运行快照和停止前校验，仅重测相关启动用例，排除 installed_query。

## 增量与影响

- 2e0fe70c 引入换版。先审 Module.ts 的 onItemStart 及 292a6cb0。旧版列表禁止运行中换版，原版先停后切。新实现先检查目标文件、数据、非自有监听，再停止面板与库，重新绑定并验证实际子进程。配置页保留快捷搜索与保存，脏稿可重载；额外检查按钮退回已有 Rust check 接口。
- f6c68b9a、18fd19c0 根据后审对启动组热切换、运行数据标记和旧行停止修订。组冷启动保留[已验的手选偏好](../startup-group-page.md)，热切换走服务行成功后的条件更新。独立 Node 夹具 node --experimental-transform-types tests/architecture/mongodb-startup.mjs 在原始 bound 行为与修订后分别验证，热切换参数改成 false，冷启动及停止保持 true，错误 owner 与未声明切换的消费者仍拒绝。
- 80347f51 的 MCP 运行端点扩展是 Rust trait 默认方法，没有跨桥 JSON 变更。cargo test --locked -p flyenv-application --lib composition::mcp::context::database 2/2，SQL/socket 和停止默认值无回归。18fd19c0 的 python3 scripts/check-architecture.py、相邻原版 node_modules/.bin/tsc -p tsconfig.json --noEmit 通过。此前架构 --self-test、nsh check App.tsx 也通过。原始工作区存在未提交的契约、包管理和工具改动，均保留。

## 最终验收与重测依据

冻结生产代码 20cd66c84c102476bffddf0083b91694bab6be6a，正式 App.tsx 连接 macOS AppKit 开发宿主 target/debug/nsh-app-flyenv-native-macos-host，SHA256 93755d446c922c083a9ec43cced4ffbc57e0c35eaf5c0463d25034406226ee29。包括起点已有公共 WIP，未制作发行包。以下命令 OUT 指向仓库外临时截图目录，避免 dev 热重载。除注明的早期证据，其余适用此冻结版本。测试生成的数据库、登录目录、脚本、监听和配置均隔离。

    OUT=$(mktemp -d)
    cargo test --locked -p flyenv-application --test mongodb -- --ignored --skip installed_query --test-threads=1
    python3 tests/ui/verify-mongodb-installed.py --mongod "$FLYENV_TEST_MONGODB_7" --mongod "$FLYENV_TEST_MONGODB_8" --screenshots-dir "$OUT"
    python3 tests/ui/verify-mongodb-service.py --mongod "$FLYENV_TEST_MONGODB_7" --mongod "$FLYENV_TEST_MONGODB_8" --node /opt/local/bin/node --mongosh /opt/homebrew/bin/mongosh --screenshots-dir "$OUT"
    python3 tests/ui/verify-mongodb-goal.py "$OUT" 1200
    python3 tests/ui/verify-mongodb-goal.py "$OUT" 800

S3 追加运行中换版和标记校验后，4/4（39.72s），同端口重用、目标端口占用、配置错误、数据标记篡改和旧行停止拒绝。预检失败保留原 PID。S4 两次打开验证选择、独立备注与[操作菜单](mongodb-command-menu.png)。S5 实机编辑保存、启动、写读、重开、停服和直接换版，[7.0](mongodb-7.0-service.png) 与 [8.2](mongodb-8.2-service.png) 使用 52691 和 52692，旧监听释放。

S6、P4 初次两尺寸服务页和配置页完成后，大窗遇到包测试文件写入触发热重载，小窗及真实服务和组测试停在日志加载。20cd66c8 将日志改成独立 ServerLog 组件挂载。仅对两尺寸分别追加 --only log 与 --only port，并恢复受影响的实机流程。大窗取消清空保留原文，确认后为空。一次批处理未传第二个二进制路径及面板工作目录错误发生在应用验证前，改用完整路径。与原版逐对核对[服务](mongodb-1200-service.png)、[配置](mongodb-800-config.png)、[日志](mongodb-800-log.png)和[版本](mongodb-1200-port.png)。原版夹具侧栏空白、isInEnv 恒 false，mongodb-page.mjs 强制 vs-dark。正式窗口显示侧栏、环境标记，编辑器随主题，折叠和语法色有别。结构、列序、菜单和操作对照见[后审](../../../reviews/mongodb-goal-post.md)。

    cargo test --locked -p flyenv-application --test mongodb_packages
    python3 tests/ui/verify-mongodb-sources.py --mode controlled --screenshots-dir "$OUT"
    python3 tests/ui/verify-mongodb-sources.py --mode system --screenshots-dir "$OUT"

P1 初测预期 tapMissing 得到 managerFailed，登录 shell 重排 PATH 命中真实 brew，诊断为未信任 tap。隔离 HOME、ZDOTDIR、启动脚本和 Cellar 后 1/1，核对拒绝、非零退出、重验、PTY 刷新和旧请求。P2 [受控来源](mongodb-brew-controlled-narrow.png) 含引号目录、tap 取消与确认、两个来源安装卸载及命令。P3 系统只读，8 条 formula info 返回 1，[未信任 mongodb/brew](mongodb-brew-diagnostic.png)，[MacPorts mongodb 6.0.7](mongodb-port-catalog.png) 预览 sudo 后取消。未更改系统包或信任。

    python3 tests/ui/verify-mongodb-consumers.py "$OUT" --node /opt/local/bin/node
    python3 tests/ui/verify-mongodb-consumers.py "$OUT" --node /opt/local/bin/node --switch
    python3 tests/ui/verify-mongodb-tray.py

C1 隔离 PATH 与别名执行。C2 热重载中断后 --skip-commands 续验，7.0.34 PID 36188，mongosh 实连 52525，改存 52601 未重启，MCP 仍为 52525，配置 1、日志 4、PID 和 data-7.0 一致，停止回到 27017。C3 [启动组换版](mongodb-group-switch.png) 在日志修复后通过，8.2.9 PID 38838 的 52680 释放，7.0.34 PID 40013 使用 52678，选择持久化，[配置](mongodb-group-config.png)和[日志](mongodb-group-log.png)同步。C4 侧栏开关启动，隐藏前台窗口，通过托盘 AX 实际点击停止，PID 40333、PID 文件和 52761 监听回收。

    nsh test tests/ui/MongoDbGate.test.tsx --target macos
    python3 tests/ui/verify-mongodb-dbgate.py --mongod "$FLYENV_TEST_MONGODB_8" --node /opt/local/bin/node --screenshots-dir "$OUT"
    python3 tests/ui/verify-mongodb-dbgate.py --mongod "$FLYENV_TEST_MONGODB_8" --node /opt/local/bin/node --screenshots-dir "$OUT" --online

D1 沿用上述认证和插件实测。D2 首次夹具假设打开服务器日志会建立面板目录，FileNotFound。改为断言无该副作用并显式模拟已初始化目录。[Node 自动选择后可用](mongodb-dbgate.png)，[外部 PID 拒绝](dbgate-refusal.png)，提示可关闭、允许重试，停库不杀外部 PID。D3 NSH 控制器探针 1/1，离页、重复打开、手动关闭、PID 变化与销毁后迟到结果。D4 首次安装常驻通知覆盖配置标签，等编辑器超时，改为点击关闭提示后切页。

D4 复测真实私有 npm 安装与[提示](dbgate-installing.png)，手动关闭后跨页，仍禁用且不重显。数据库 52980，面板 PID 48034、回环 3000，浏览器交接未报错，匿名 HTTP 401。停库后面板 PID 文件消失、端口拒绝连接。未手工操作浏览器工作台，系统浏览器历史可能保留已失效的临时本地地址。首次服务和面板失败时临时目录删除与进程回收发生竞争，结束后确认无测试 mongod，再清除两处残留及诊断夹具。

## L1 和 L2

- 运行归属变动后 cargo test --locked -p flyenv-mongodb --lib 3/3。最终 ../FlyEnv/node_modules/.bin/tsc -p tsconfig.json --noEmit、nsh check App.tsx、python3 scripts/check-architecture.py 通过。python3 scripts/check-architecture.py --self-test 和 python3 scripts/check-wire.py --self-test 通过，82 个类型、600 个方法。无注册变化。公共 VersionDocuments 的 fileCard 可选，未传的页面不启用脏稿提示。启动组默认拒绝和 MCP 默认端点回归见上。
- cargo clippy --locked -p flyenv-mongodb -p flyenv-application -p flyenv-module-api --no-deps --lib --test mongodb --test installed --test mongodb_packages -- -D warnings 通过。含依赖检查退出 101，已有 Tools 的 json_converter.rs 第 105、680、1114、1362 行四项阻断，不修改该工作。
- ohmyrust doctor --json、ohmyrust deps --json 退出 0，32 组重复依赖。ohmyrust audit --json 退出 2，全仓 388 项。MongoDB 的 dbgate/mod.rs、dbgate/runtime.rs 和 document.rs 四处 unwrap，module-api/module.rs 和 MCP context/database.rs 两处布尔参数均可追溯至起点，未新增对应告警。未作全仓绿灯或发行验收声明。

## 首次进入与未信任来源复验

用户反馈的三张图暴露 572a2148 验收缺口。原 S4 主动点版本后才测配置，P3 只要求诊断可见。两项不能证明首次可用。以下记录替代上述首屏结论，旧版手动选择、备注和真实服务证据仍适用。生产修复 a105e4d9e163a909178d271c06e9a7d03851b037，macOS arm64 App.tsx 开发宿主 SHA256 f6f4a56e817f002ecc337739dd1fb82ec6b7405ec558f628d74fb400d060c96a，保留工作区升级显示改动。

- 独立增量前审 /root/pre 对照 c39c72d 的 Module.ts resetCurrentVersion、ServiceManager 和 Config.vue。空或失效选择回退首个可用版本，有效偏好继续使用。原版 util/Version.ts 批量失败后逐项读取，添加 tap 不代表授信。复用现有 selectFirst 和条件保存，跟随已验证的安装顺序。无可用版本仍保留来源入口。
- S4 按上文 verify-mongodb-installed.py 命令，修复前 20 秒未显示首行，修复后两次真实窗口通过。未点版本前验证[默认启动按钮及侧栏](first-open/zh-service.png)、[另一行悬停](first-open/second-hover.png)、[配置](first-open/zh-config.png)、[空日志](first-open/first-log.png)及磁盘偏好。再选 7.0.34 并写另一行备注，重开保留。调整旧探针，改为主动打开版本管理。
- P1–P3 按上文 mongodb_packages 与 verify-mongodb-sources.py 两种模式重测。系统返回 8 个[受限配方](first-open/zh-brew.png)，只显示可验证的名称。保留原始诊断悬停，提供单条 brew trust --formula 命令复制，未执行授信。隔离[混合状态](first-open/mixed-trust.png)验证已授权行可用、受限行无安装入口、刷新解除限制后恢复。PTY 测试额外验证伪造空版本请求安装和卸载均拒绝。未改系统包，未在真实系统执行授信后的安装。
- 独立后审 /root/post 指出截断使配方难以区分。通过 MongoDB 的 showFormulaNames 调整列宽，去掉重复前缀，完整来源保留在命令中。重新检查 1200 与 [800 窗口](first-open/brew-narrow.png)及中文调试窗口，增量终审 APPROVED。
- cargo test --locked -p flyenv-core --lib package_manager::catalog 首次两项失败，恢复其他来源原有的缺失行诊断后 42/42。cargo test --locked -p flyenv-application --test mongodb_packages 1/1。cargo clippy --locked -p flyenv-core --no-deps --lib -- -D warnings、tsc、nsh check App.tsx、架构和迁移检查通过。没有新桥接字段。

## 单配方信任修复

后续共用版本表新增黄色叹号及悬停说明，点击修复直接打开版本页内置终端。下文保留当时的实现和截图。现行行为见[共享单配方信任修复](../../../modules/homebrew-upgrade.md#单配方信任修复)。

ed04a9f1 按用户要求替代上节复制命令的交互。原版 c39c72d 仅有添加 tap。独立前审 /root/pre 核对原版内置终端路径和现有任务边界，后审 /root/post 已批准实际改动与截图。

P1–P3 在 macOS arm64 的 App.tsx 复验。[修复](repair/zh-repair.png)显示精确命令，确认后由 CatalogOperations 和 TerminalSessions 管理互斥、隐藏和退出回收。terminal.catalogOpen 新增 CatalogChange.trust，Rust 校验管理器路径、官方配方族及当前受限行，固定参数 trust --formula 和完整名称。命令结束后重新读取目录和该行版本。未修改本机信任设置。

- cargo test --locked -p flyenv-application --test mongodb_packages 通过。私有管理器与真实 PTY 验证拒绝未确认、整 tap、其他来源及过期目标，退出 19 后重试成功。原安装卸载及旧客户端仍通过。
- python3 tests/ui/verify-mongodb-sources.py --mode controlled --screenshots-dir "$OUT" 通过。取消无执行，确认只执行一次，带单引号的管理器路径与预览一致。[内置终端退出 0](repair/repair-terminal.png)，[列表自动恢复安装按钮](repair/repair-refreshed.png)。真实中文窗口仅只读展示。
- python3 scripts/check-wire.py --write --self-test 通过，82 个类型和 600 个方法。架构及负例自检、迁移检查、目标 Clippy --no-deps、tsc 和 nsh check App.tsx 均通过。

## Homebrew 版本页内置终端

8861ecd2 按用户要求替代 ed04a9f1 的全局终端显示。原版 c39c72d 的 brew/setup.ts 调用 UpgradeController.package。独立前审 /root/pre 对照 MySQL 与 PostgreSQL 的 inlineBrew 路径。MongoDB 的[安装](inline/install.png)、[卸载](inline/uninstall.png)与[修复](inline/repair-terminal.png)共用 ManagerTable 行按钮、CatalogOperations.run、BrewUpdates.change 和 PackageTerminal。安装直接执行，卸载及单配方信任先确认。MacPorts 与添加 tap 保持已有路径。无新桥接或 Rust 业务变更。

P2 在 macOS arm64 App.tsx 运行 python3 tests/ui/verify-mongodb-sources.py --mode controlled --screenshots-dir "$OUT"。私有管理器、真实 PTY。安装分支首次误计之前的 tap 对话框，改成比较增量。补齐夹具的 v2 信息、过期列表和安装收据后，安装和卸载均显示成功。取消修复没有执行，[失败 19](inline/repair-failed.png)保留日志，再试时离页并返回同一终端，命令没有重复。[完成](inline/repair-finished.png)后点确定[回表](inline/repair-refreshed.png)，对应行恢复安装。失败不再误判刷新失败，重试仅清除上一次任务自己的结果通知。未改系统信任或软件包。

修复通知后，Node 测试替身首次缺少 notice，补齐后 node --experimental-transform-types tests/architecture/homebrew-updates.mjs 在工作区和独立暂存版本均通过。cargo test --locked -p flyenv-application --test mongodb_packages 1/1、tsc、nsh check App.tsx、架构与自检、迁移检查通过。独立后审 /root/post 复核终端、失败恢复及通知归属，APPROVED。

## 来源按钮高度

P4 增量。原版 c39c72d 的 VersionManager/index.vue 使用 small 单选组。用户两张 2× 截图和原版 1200-port 取样一致，目标是内部 22 pt 加上下各 1 pt 边框。原生原先含边框 22 pt。仅 VersionManager 的独立及组合来源栏指定内高，其他 Segments 维持默认值。表格及按钮事件不变。

macOS arm64 执行 python3 tests/ui/verify-mongodb-goal.py "$OUT" 1200 --only port 和 800 --only port，均退出 0。两个 Tab 各 22 pt，组高 24 pt。[英文浅色](source-height/mongodb-1200-port.png)选中底色 44 物理像素，边框合计 4 像素，与原版等高。标题栏中心纵坐标相差 0.5 pt，保留原有居中布局。[中文深色](source-height/mongodb-800-port.png)及在用调试窗口也通过高度断言。tsc、nsh check App.tsx、架构和迁移检查通过。

### DbGate 启动增量复测

原版 c39c72d 的 store/brew.ts 与 Module.ts 在模块可见时加载版本并补选，3bcbd2c6 修改依赖提示。按 MongoDB 范围，首次挂载运行中服务的面板按钮时加载 Node，保留有效手选，仅在可见且缺失或失效时按扫描顺序补选。提交前复核目录和旧值，按钮卸载后已提交的偏好仍通知 Node 页面。Rust 继续复核 Node 身份和 MongoDB PID。

macOS arm64 沿用上方 D2–D4 命令。失效路径夹具首次遗漏 initialized，被目录保护拒绝，补齐后验证 Open DbGate 文案、实际可执行文件、Node 页选中、返回后保留手选和外来 PID 拒绝。另用临时隐藏 Node 的窗口用例确认无选择时禁止打开且未写选择。NSH 探针通过。全新目录未访问 Node 页面，自动选择 /opt/local/bin/node，首装通知、浏览器交接、匿名 401 和联停通过（数据库端口 55227，面板 3000）。调试窗口自动选择 v25.8.1，辅助功能显示“打开 DbGate”且可点击。未在用户实例启动面板。Windows 和 Linux 未验。
