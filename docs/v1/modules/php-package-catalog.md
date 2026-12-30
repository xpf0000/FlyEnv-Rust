# PHP 系统包目录与变更

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先对照 [14 张实拍](../evidence/macos/original/php-catalog/measurements.md)、[PHT6](php-entry.md) 和 [BU1–8](homebrew-upgrade.md)。主审读取 fork/module/Php/index.ts:718–747、fork/util/Version.ts、BrewFormula.ts、VersionManager/{setup,brew/setup,brew/FormulaConflict,port/setup}.ts、macOS port-cmd 两脚本，对比 MongoDB 的必选 tap 和 Python 的伴随包。历史 d3728173、b25a5312 和 043533fa 的 brew-formula-conflict、brew-formula-tap-installed、brew-info-json-fallback 测试（885e2c2b 删除）。仅 macOS，按下表适配。

| ID | 行为与回归 |
|---|---|
| PHB1 | PHP 与 PHP-FPM 的 Version 共用本次会话 LibUse.php 和目录。默认 Static，按原版顺序展示 Homebrew、MacPorts、官网。顶栏选择独立。首次加载合并，显式刷新重查，退出后同时重新发现本模块安装及来源，跨页任务保留，全局 PTY 恢复、未知与取消见 BU7–8。 |
| PHB2 | 初次空目录未设置 phpBrewInitiated 时请求 shivammathur/php，同时立即读取基本列表。回调含错误均记录尝试，新增返回 2 才重读，原版并发读取中 fetchData 会跳过，适配为等旧查询结束再查。保留明确确认和持久化边界，不自动修改本机 tap。缺 tap 仍能读 Core，拒绝与失败可手动重试。 |
| PHB3 | 固定 php 和 shivammathur/php/php，另查两族 @数字点 变体。仅允许 Core 与声明的 tap。查 info 前把裸名补成 homebrew/core/，按 tap 与 full_name 去重，输出保留 full_name，稳定版本数值降序。按选中绝对 brew 的参数数组执行，搜索失败仍查固定项，批量失败逐个回退，部分失败保留好行，升级只读已安装。 |
| PHB4 | 仅已装时单次解析活动 brew Cellar。按 linked_keg、同 rack 的 opt 真实目标、所有已装版本优先级读取 INSTALL_RECEIPT.json 来源。可识别且均不符才排除，缺失或损坏无可用来源时保留原始安装状态。禁止越界读取。相同末段不同全名，仅未装行显示黄色来源提示与禁用安装，库名保留命令复制。提交在后端复验冲突，升级沿用较严身份检查和跨系列警告。 |
| PHB5 | MacPorts 限 php 加可选数字、lang www 和 PHP: Hypertext Preprocessor。安装标记看 /opt/local/bin/包名 是否存在，不比较版本。数字降序，四列，绿勾，不显示 active 说明。命令依次含主包、-fpm、-mysql、-apache2handler、-iconv。clean 后 install 或 uninstall --follow-dependents。仅 php52–56 安装按包传原版 configure.compiler=macports-clang-10。 |
| PHB6 | 区分复制命令和实际执行。复制用 brew 或 sudo port 的原版文本。执行使用已确认的绝对管理器与受管 PTY，自定义测试前缀无提权，沿用既有代理与最小权限边界。原版 sudo 脚本还会按架构先强制停用无关 libuuid，复制文本不含此步骤。保留已有不额外改动其他系统包、失败即停的实现，不创建 0777 脚本，不自行构建。复测升降序、同名来源变化、失效旧行、失败退出、跨入口刷新与命令参数。 |
| PHB3、PHB6 增量 | PHP 与 PHP-FPM 共用版本表和 [Homebrew 单配方修复](homebrew-upgrade.md#单配方信任修复)。目录保留 Core 和可读 tap 行。同名已安装来源的冲突在恢复元数据后继续限制安装。 |

原版 `VersionManager/port/setup.ts` 与 `static/sh/macOS/port-cmd.sh` 逐条回显包命令。Homebrew 通过 shell 回显提交的命令。Rust 版本页沿用共享包终端，由 PTY 会话先写入 Homebrew 命令，再读取子进程输出。MacPorts 脚本在每次调用前显示命令，系统前缀的首行显示 `/usr/bin/sudo /opt/local/bin/port clean …`，随后才可能出现密码提示。命令回显属于会话日志，切回版本页可随输出一并恢复。

macOS arm64 使用 `cargo test -p flyenv-terminal --test pty` 验证回显早于真实 PTY 子进程输出并保持参数原值。使用 `cargo test -p flyenv-core --lib port_echoes_each_command_before_its_output` 验证含空格的自定义前缀和 PHP 5.6 逐包命令的输出顺序。该用例用隔离的 MacPorts 替身。

## 版本页包任务状态

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `VersionManager/brew/UpgradeController.ts` 和 `VersionManager/port/setup.ts` 分别持有 Homebrew 和 MacPorts 任务。来源标签可在任务运行时切换。页面重挂同一终端，实际任务结束后刷新发起模块的对应目录和已装版本。原版组合页的 Homebrew 刷新仅检查查询及 Homebrew 本体安装，普通版本页另检查 Homebrew 包任务状态。

Rust 起点 `793c0b0c920765683e463c1531a9408cc0525482` 的工作区使用单个控制器和非响应式来源字段。MacPorts 启动时视图可能未订阅该任务的可见性，Homebrew 跟随同一忙碌状态，MacPorts 完成时还会重读 Homebrew 目录。现按来源持有任务、日志和 PTY，各来源页面重新绑定自己的显示。Rust 保留同来源互斥、已有卸载确认和受管进程回收。Windows/Linux 的包管理入口及原版 MacPorts 扩展终端的独立策略未纳入此次实窗对照。

macOS arm64 使用 `python3 tests/ui/verify-php-versions.py --package-state-fixture --screenshots-dir "$(mktemp -d)"` 验证 PHP-FPM 点击直接出现内嵌终端、MacPorts 等待输入时 Homebrew 修复仍能启动、各自返回原终端、取消仅刷新对应来源，以及完成后确认回表。私有包管理器只写临时测试目录。实机系统 MacPorts 的 sudo 写入未在此次复测执行。Homebrew 安装、卸载和修复的既有私有用例分别使用 `--brew-write-fixture` 与 `--brew-repair-fixture`。

### PHB6 系统 MacPorts 密码提示和退出

2026-12-26 macOS arm64，基线同上。起点工作区已将两个 MacPorts 入口改用受管进程树。系统 php55 的 shell 仍存活，读取其 sudo 子进程的 PROC_PIDTBSDINFO 返回 EPERM。轮询和 close_all 复用该读取，因此安装页和退出同时失败。前审 portquit 对照原版 port/setup.ts、XTerm.stop 和 NodePTY.exitAllPty，a9c8714d 的 waitForExit 属于 Homebrew。采用 ADAPT，版本页与关联安装使用 reserve_interactive，按前台 PTY 发送 Ctrl+C、退出时关闭前台组。保留来源互斥、启动时的关闭检查、退出码和成功回调。未增加权限，未放宽 Homebrew 的进程树验证。交互 PTY 不追踪脱离前台组的特权后代。

使用 `cargo test --locked -p flyenv-core --lib port_password_prompt -- --ignored`，由 shell 运行 sudo -k -p PORT_PASSWORD /usr/bin/true，修复前 running 返回 os error 1，修复后取消与 close_all 均通过。该探针要求本机策略会提示密码。另用临时 AppKit 探针将隔离 PHP 目录的 port clean 替换为同类 sudo true 提示，点击安装后显示命令和 Password，取消后行可重试，再次安装时点侧栏退出，宿主和两次 sudo 均已退出。未输入密码，未执行系统包写入。上节 --package-state-fixture 双来源实窗回归通过。包管理单测 56 项通过，架构检查通过，ohmyrust audit --cwd crates/core 无错误。全局迁移检查仍提示 ConfigActionsReview 探针过期。

### 2026-12-26 Homebrew 目录格式提示

Rust 793c0b0c 含在途修改。对照 c39c72df VersionManager/brew/index.vue，按用户要求在共享版本表隐藏 Homebrew 非致命 catalogFormat 明细，保留底层 warnings、整页错误、升级失败、行级不可用与 MacPorts 原逻辑。macOS arm64 实窗 PHP 版本页与 nsh test tests/ui/PackageCatalog.test.tsx --target macos 五项通过。

### 2026-12-26 Homebrew 来源冲突图标

Rust 793c0b0c 含在途修改。前审核对原版 c39c72df 的 VersionManager/brew/index.vue 及 d3728173。用户明确要求将来源冲突的 Unavailable 和问号替换为与待修复行相同的黄色感叹号。共享版本表统一使用 18px Warning.svg 和 Tip，来源与切换说明保留在悬停及无障碍标签中。未改来源判定、禁用条件、修复动作或任务生命周期。

macOS arm64 执行 python3 -B tests/ui/verify-php-versions.py --brew-repair-fixture --screenshots-dir /tmp/brew-warn-final，验证修复后冲突行的图标宽度、无障碍标签、悬停文案、安装禁用及旧文案消失。nsh check、nsh test tests/ui/PackageCatalog.test.tsx --target macos（5 项）、check-architecture 和 git diff --check 通过。
