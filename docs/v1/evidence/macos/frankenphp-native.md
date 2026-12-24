# FrankenPHP 单目标验证 · macOS arm64

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。起点 7315700bef3dc359b74c63fcaa6499346855b4d7，第一批 cf8d25d4399b5a12f29aca62c140a1b9cf310780，生产修订 cccd8ee6fdd3e2cf4f100303cc3d9dc18681541e。Rust 1.100.1，隔离临时根。用户要求移除原有目标门禁，旧服务、旧实窗、旧原版脚本及其专属断言均不再作为本次验收条件。保留历史材料供追溯。下列成功命令退出 0。未声明覆盖其他平台、发行包或系统级安装。

## 发现、版本管理与文件

- frankenphp.discovery · scan.cache。运行 `cargo test --locked -p flyenv-application --test franken_catalog` 中 discovery 用例。隔离脚本使用带空格目录、重复输入、Homebrew 格式 stderr 和真实退出码。首次非零不入可选行，原文件恢复后得到一行 1.12.2 / 8.5.5，重开沿用，替换后识别 1.12.3。探测调用计数 1 → 2 → 2 → 3。
- frankenphp.catalog、frankenphp.static · feed.asset、static.cancel、static.remove。第一批运行 `cargo test --locked -p flyenv-caddy franken_release` 两个通过。错平台、错 tag 和错仓库被拒绝。临时缓存文件无后缀，复制到新文件后权限 0755，旧身份和外加 custom.ini 分别阻止移除。运行同一测试二进制 `live_cancel_retry_and_remove --ignored --nocapture`，真实 one-env mac/arm 返回 15 行，GitHub php/frankenphp 1.10.1，下载 2742 / 165189032 字节时取消，缓存和安装均未发布。重试后字节 165189032，安装 0755，重扫得到 PHP 8.4.16 / Caddy 2.10.2，按确认身份卸载，缓存保留。[实测输出](franken-native/static-live.txt)。第二批仅调整目录网络异常为空列表，成功分支不变。错误来源仍拒绝。原版 src/render/util/Brew.ts 的 fetchVerion 同样缓存一小时。
- frankenphp.brew · brew.pty。franken_catalog 的 frankenphp_package_rows 使用独立可执行文件和真实 PTY。Port 路由被拒，缺少 tap 和错误 tap 可区分，只添加一次 dunglas/frankenphp，拒绝信任未触发 trust。安装中回连接续相同会话，Ctrl+C 取消未安装，重试得到 1.12.2，过时安装请求失败，卸载后行回空。无 brew search。真实 `HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1 brew info --json=v2 --formula frankenphp` 退出 1，提示 Refusing to load formula dunglas/frankenphp/frankenphp from untrusted tap dunglas/frankenphp。未执行 trust 或系统包变更。正式入口仍经公共确认添加 tap，原版缺失时自动添加且成功后重复一次 info，差异开放。
- frankenphp.config · config.locale、config.revision。franken_catalog 中 localized_defaults 首次用仅 locale 的请求，因缺 theme 被拒。改用完整外观对象后仅复测该项并加入 scan.cache，2 项通过。中文模板含线程注释和独立导入，无 8181。未选择二进制可保存，旧修订被拒，已有手改主文件不补写副本，软链副本不改外部字节。原版中英文模板与源码逐字一致。

## 服务和消费者

- frankenphp.foreground-service、frankenphp.sites · mcp.site、config.invalid、sites.noImport。使用 `FLYENV_CADDY_BIN=$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp cargo test --locked -p flyenv-application --test caddy_mcp frankenphp_site -- --ignored --nocapture`。独立 HOME，正式 MCP HTTP 授权流程。先读配置清单未创建文件，非法配置与过期修订均未改内容。首次测试自己占用 Nginx 预留端口 60591，释放后重测，PID 89299、89329 在 60707 返回 frankenphp/8.5.5。后审发现删除 import 时错误追加站点，修正后加入无监听反例。首次反例引擎 PID 92559 以 139 退出。隔离两版原模板关闭管理端口，分别以 Caddyfile 与 adapt JSON 运行 2.3 秒均存活且有 PID。补入旧日志保护后复测，启动、重启 PID 93390、93419 均在 61166 返回 frankenphp/8.5.5，停止后移除导入，再启动端口拒绝连接，默认副本未改。该次通过不解释先前 SIGSEGV。
- frankenphp.sites · sites.tls。第一批 `cargo test --locked -p flyenv-application --test caddy_sites_tls -- --ignored --nocapture` 通过。FLYENV_TEST_CADDY_BINS 依次为 /opt/homebrew/bin/caddy 和 ~/Library/PhpWebStudy/env/caddy/caddy，FLYENV_TEST_FRANKENPHP_BINS 为 1.10.1 和 1.12.2 的绝对路径，均用冒号分隔。FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl。两对引擎共存，别名证书、内部 CA、错误证书保留运行代次和停止回收。第二批对无导入分支的修改不影响此含导入场景。仅在临时根生成站点和证书。
- 监管仍由 OwnedService 持有，运行身份、双 PID、回环和候选校验保留。监听存在时继续检查 PHP；无监听不强加站点。既有 worker、低端口、非回环限制及失败时保留旧进程与原版不完全一致。原生 Host 通过受管配置生成路由，与原版自定义模板、补文件及历史路径的差异见[后审](../../reviews/frankenphp-service-post.md)。

## 窗口、构建和探针

- frankenphp.entry · ui.reference。运行 `python3 tests/parity/verify-original-renderer.py --views frankenphp --frankenphp-fixtures DIR --screenshots-dir OUTPUT`，DIR/profiles.json 提供 module、rows 和 path，按 1.12.2、1.10.1 降序，含可执行文件绝对路径及两组件版本。固定原版 Vue 组件、真实 aside 和 ElConfigProvider，隔离 store 的停止态。三宽均见四页、28×28 图标、PHP 与 Caddy 各 90，表头 66.2。见[量测](franken-native/original/frankenphp-renderer.log)。该适配器不证明版本页交互。
- `python3 scripts/check-architecture.py`、`--self-test`、`--runtime`、`nsh check` 通过。仅启用已有 packageCatalog、versions 标准契约。初次 NSH 选中 MacPorts Rust 1.86，按 README 前置 ~/.cargo/bin。ConfigScrollbar 第一次被并行构建锁拖至超时。改用预构建宿主后通过。ConfigActionsReview 首次接入发生宿主 SIGSEGV。[逐套回执](module.frankenphp-probes.json)。
- `cargo test -p flyenv-core --locked --lib invalid_cache_is_replaced_after_install_check_fails` 验证公共缓存失败替换。ohmyrust doctor 退出 0，audit --cwd crates/modules/caddy 0 错误，布尔入参和 clone 密度两条提示。按单目标规则不运行全工作区 gate。

### 实窗与复测范围

Rust f808b42f3c21cb5502e0f6e5a0301d365494d589 修复窄窗组件列，5f5a4b7f44ffc447895936422fa77e5e71a98817 仅对固定列含组件版本的表格复用触发器裁剪。两次改动均未改变服务和文件业务。开发宿主 SHA256 为 0ce8a06fd78ca45e312b441f594f7b57d785d9134ed72b6738fd1de806cdcd28。JS 另由各次 App.tsx 编译，拒绝热更新。不是签名发行包。所有命令在仓库根使用独立数据目录，前置 ~/.cargo/bin 和 ~/.local/bin。启用真实插件工作进程时 FLYENV_PLUGIN_WORKER_BIN 指向 target/debug/flyenv-plugin-worker。

- 运行 `python3 -B tests/ui/verify-franken-native.py --frankenphp "$HOME"/Library/PhpWebStudy/app/frankenphp/*/frankenphp --mode service --screenshots-dir docs/v1/evidence/macos/franken-native`。与探针并行时宿主崩溃，串行后将空站点单独测。cccd8ee6 实窗 1.12.2 PID 95398，1.10.1 PID 95520，重开 PID 96019，61421。启动实际 PHP、工作目录、两路输出、轮转、清空取消与确认、占用端口通知和退出释放见[截图目录](franken-native/)。1.12.2 默认空站点曾 [139](franken-native/empty-exit139.png)，[独立命令行对照](franken-native/no-sites.txt)未改原模板的进程同样收到 SIGSEGV。不能据此认定所有崩溃同因，不能把一次重试通过算作稳定。
- `--mode narrow`。第一轮 800 隐藏组件版本，第二轮出现 Env 对号穿过固定列，最终[窄窗](franken-native/service-800.png)显示 PHP 和部分 Caddy，横滚可见余列。测试预留的冲突 socket 原先未释放即检查空闲，修正后通过。三宽英文亮色对比，原版和原生 2× 侧栏图标蓝色区域分别约 34×30 和 36×34 像素（r<115、b>200、g<180）。原生单色及表头、选中色差仍见后审。`--mode group` 与折叠窄窗分开后通过，1.10.1 PID 97461，61567，页面仍选 1.12.2，侧栏停止。
- `--mode static`。第一次按路径等待，但表格已出现同版第二行，受管 ID 为 poc-1.12.2。改用受管标识并校验真实路径。离线发布、0755、独立 inode、SHA256 9ab2eec356b8b5c64efef6c365cc2d7b6edc3eb2695fdcdbcd639b7915a15f3c、取消保留回执及确认删除通过。外部安装及缓存保留。`FLYENV_TEST_FRANKENPHP_1101="$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp" cargo test --locked -p flyenv-caddy --test franken_cache -- --nocapture` 通过。临时副本带 quarantine 及第二硬链接时未发布，无暂存残留，代次不变，解除链接后零下载安装，属性只在缓存。与普通损坏缓存重下载分开。
- `python3 -B tests/ui/verify-caddy-actions.py commands docs/v1/evidence/macos/franken-native --frankenphp "$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp"`。失效偏好、备注、菜单、私有 HOME 和 ZDOTDIR 的登录 zsh 解析真实路径与别名，执行得到 1.10.1、8.4.16、2.10.2。相同参数用 dark 取得中文暗色服务、配置和日志。brew 模式仅用隔离 brew 夹具，先确认合成 1.991.27 及正确命令，再验证无 Port、安装、切页回连、终态确认刷新、取消卸载零执行、限定完整命令确认卸载。
- L2 交叉检查。`cargo test --locked -p flyenv-application --test host_sites caddy_and_frankenphp -- --ignored --nocapture` 通过。沿用 TLS 两组引擎，FLYENV_TEST_SITE_FPM_BINS 为 ~/Library/PhpWebStudy/app/static-php-{8.4.23,8.5.8}/sbin/php-fpm 两条展开路径以冒号相连。按引擎独立绑定，PHP-FPM、内嵌解释器、反代查询串、失败后保留另一所有者均符合断言。franken_catalog 中普通用户不可写站点日志 0400 在创建配置前失败，恢复 0600 重试通过，.previous- 和 Caddy 内容不动。未制造 root 文件。
- `cargo clippy --locked -p flyenv-caddy --all-targets --no-deps -- -D warnings` 在 cccd8ee6 阶段通过。`nsh test tests/architecture/Registry.test.tsx --target macos` 首次因旧模拟表缺 Http Serve 排序失败，改为真实 FrankenPHP 注册并显式补齐三个已迁出占位表的模拟项，未更改期望顺序，复测通过。最后一次生产变更后 nsh check 通过。计划补入 panels、files、terminal、cache 共 33 项。探针命令 `python3 scripts/check-migration.py --probe module.frankenphp --include panels --include files --include terminal --include cache --output docs/v1/evidence/macos/module.frankenphp-probes.json` 分批执行。ConfigActionsReview 单独复测通过，TerminalProviders 补测通过，共 10 套 30 例。公共探针仅证明共用控件或状态，不替代目标验收。
- a826c4f088fae00b55623ef2935ae1f993636a95 补齐原版 macOS 行扩展。第一次悬停仅见 PATH 和别名，改用现有 Open 插槽后 commands 与 narrow 均复测通过。顺序为 Open、Add To PATH、Set Alias，点击菜单后 Esc 可返回。旧 detail.png 对应修复前。nsh check 和架构静态检查通过。
- download 模式实窗 one-env → GitHub 1.14.2。跨页取消没有缓存或发布，重试从 0 B 到 1%，2× 图 y=470 进度区 412 像素，蓝色填充从 0 到 5 像素。安装和缓存摘要相同，SHA256 7fb434c098b8133d77e1c65835d21467a2e01e06a4d1c9fe4c04d973aee89bea，PHP 8.6.1、Caddy 2.11.9，取消移除后重新确认，最终卸载。
- tray 模式首轮 PID 1494 在进入托盘步骤前 139。MCP、实窗及命令行相应 macOS 诊断 PID 92559、94772、94944、1494 均为 EXC_BAD_ACCESS，错误线程仅见 raise 与运行时帧。未改生产默认设置。仅测试配置指定 num_threads 2 后，侧栏启动 1.12.2 PID 2424，HTTP 61998，关闭主窗后真实托盘停止。restart 同样用两个线程，恢复默认草稿前后服务器和磁盘未变，保存新根使 62026 的 PID 2954 换为 3161，返回 restarted-frankenphp:8.5.5，默认副本保持。default --alternate 直接点 1.10.1，2.99 秒 PID 3546，双 PID、工作目录、无 TCP 监听、忙态互斥通过。只终止该进程，单条通知关闭后 3.3 秒不重弹，补配置后 62059 PID 3680。
- 共享面板脚本 files 模式 AX 限定子进程和私有根，打开、另存各取消两次，导入 Input.conf，异目录导出 Caddyfile-custom.conf，重新打开定位到各自目录。重复导出分别取消和接受覆盖，主文件直到主动保存才改变。reveal 前两次 Finder 都选中私有文件，但宿主发生热更新，未采信。停止同时写入项目文件并与构建隔离后复测退出 0，确认私有目录标记和 Caddyfile 选中，关闭新建的 Finder 窗口。
- 真实 Homebrew 7.0.17。用户授权仅安装并卸载本轮新装的 FrankenPHP，保留新增依赖。现有 Cellar/frankenphp 空，bin 与 opt 均无 FrankenPHP。仅在独立临时 XDG_CONFIG_HOME 指定 dunglas/frankenphp/frankenphp 和 shivammathur/php/php-zts 两个配方，不写用户 trust.json。禁用自动更新、分析、安装清理、自动移除及反向依赖检查。`brew info --json --formula frankenphp` 和 `python3 -B tests/ui/franken-brew-window.py docs/v1/evidence/macos/franken-native` 读到 1.13.6，installed 为空。实窗无安装首次自动进 Static，空日志不读文件，未创建主配置，切 Homebrew 无 Port。`brew install --dry-run --formula dunglas/frankenphp/frankenphp` 提示新增 9 项并升级 11 项既有依赖，含 libpq 18.6 至 19.0，超出前述授权。未实际变更包。
- L2 追加 `cargo test --locked -p flyenv-caddy --lib feed_is_architecture_bound` 与 `cargo test --locked -p flyenv-application --test caddy_service corrupt_static_cache_and_running_removal -- --ignored --nocapture` 均通过。Caddy 2.11.9 的 tar.gz 缓存修复，过期身份未停 PID 5009，确认后端口 62209 释放。默认迁移检查首次报告 caddy.consumers 文件摘要过期，独立后审核对 10 项受影响的原引用共 20 条和新增回归后同意更新摘要。未改其他目标源码业务、验收条件或状态。

### 33 项适用性与缺口

以下分组来自 `python3 scripts/check-migration.py --plan module.frankenphp --include panels --include files --include terminal --include cache`。只记录现有覆盖，不能替代 VERIFIED 的逐场景索引。

- core.entry、core.failure、core.scope、ui.frame、ui.controls、ui.extras、installations.first、installations.coexist、installations.path、installations.rows。对照上述原版、空态、多版本、真实菜单及独立登录。尚缺完整键盘焦点和失败行、真实宿主 PATH 及非服务页同状态对比。
- files.write、files.collision、panels.native、config.persist、config.effective、logs.rotate。实际面板、草稿与生效代次已测，仍缺同目录另存与失败清理、长行和 root 权限分支。
- service.direct、service.transition、service.consumers、messages.error、messages.lifetime。实测行、启动组、托盘、侧栏、MCP、占用与意外退出。1.12.2 失败开放，重复点击、通知点穿等未完全覆盖。
- versions.catalog、versions.change、static.initial、static.partial、static.cancel、cache.restart。实测缓存、真实传输、跨页取消、重试和卸载。全链请求次数、普通损坏缓存和精确跨进程计数尚未覆盖。
- packages.partial、packages.trust、upgrade.preview、tasks.owner、tasks.partial、terminal.session。真实查包与隔离任务分开。真实变更、混合失败、升级预览及刷新失败独立传播未闭合。

## 方向断言

以下逐条限于观察到的场景。未关闭的等价性、保护冲突及补测见行为记录和后审。

PARITY module.frankenphp frankenphp.entry frankenphp.entry.forward a826c4f088fae00b55623ef2935ae1f993636a95 无安装时自动显示 Static，日志无选择不创建编辑器，未写 Caddyfile

PARITY module.frankenphp frankenphp.entry frankenphp.entry.reverse a826c4f088fae00b55623ef2935ae1f993636a95 800 宽横滚保持操作列，菜单顺序为打开、PATH、别名，Esc 后回到原行

PARITY module.frankenphp frankenphp.discovery frankenphp.discovery.forward cccd8ee6fdd3e2cf4f100303cc3d9dc18681541e 首次非零后恢复可识别 1.12.2，重开命中，文件替换后得到 1.12.3

PARITY module.frankenphp frankenphp.discovery frankenphp.discovery.reverse a826c4f088fae00b55623ef2935ae1f993636a95 重复目录与 stderr 样本调用计数依次 1、2、2、3，实窗外部及同版受管行并存

PARITY module.frankenphp frankenphp.catalog frankenphp.catalog.forward a826c4f088fae00b55623ef2935ae1f993636a95 实窗真实目录首项 1.14.2，Homebrew 返回 1.13.6，无 Port 入口

PARITY module.frankenphp frankenphp.static frankenphp.static.forward 5f5a4b7f44ffc447895936422fa77e5e71a98817 实窗跨页取消未发布，重试下载 1.14.2，0755，确认卸载保留缓存

PARITY module.frankenphp frankenphp.static frankenphp.static.reverse 5f5a4b7f44ffc447895936422fa77e5e71a98817 带硬链接缓存报错未增加代次，解除后离线安装，不继承 quarantine，外部同版保留

PARITY module.frankenphp frankenphp.config frankenphp.config.forward a826c4f088fae00b55623ef2935ae1f993636a95 还原默认草稿不动现有响应，保存新根后 62026 从 PID 2954 换至 3161

PARITY module.frankenphp frankenphp.logs frankenphp.logs.forward cccd8ee6fdd3e2cf4f100303cc3d9dc18681541e 实窗分别读取 8.5.5 和 8.4.16 的输出与错误，轮转后取消保持新文件，确认清空当前通道并保留轮转旧档

## 补充诊断与共享影响

- 四份系统诊断的故障线程依次为 php-9、php-0、php-0、php-6，均有 php-main 加 16 条 PHP 工作线程，KERN_INVALID_ADDRESS at 0xffffffffffffffff。用系统 sample 对独立测试子进程启动期采样 1 秒，关闭管理口、GOTRACEBACK=system。PID 7695、7730 分别记录 PHP 8.5.5 的 num_threads 16 和 2，都产生 PID 文件，默认组出现 session.sid_length、session.sid_bits_per_character 已弃用提示。未记录可定位崩溃源的原始调用栈。
- `python3 -B tests/parity/franken-ini.py "$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp"` 退出 0。首次直接用 php-cli --ini 会被当成脚本文件，因此改用临时脚本读取 php_ini_loaded_file 和 session.sid_length。PHPRC 与 PHP_INI_SCAN_DIR 都指向空目录时 CLI 仍回落到 /usr/local/etc/php/php.ini，值 26。临时空 php.ini 为 32，仅含两条旧设置为 26。三组对应的无站点服务在 2.5 秒均存活，运行时采集输出未见 session 警告。CLI 结果不能证明服务读取了相同文件或 139 由此触发。未更改机器配置，不以此次对照冲销旧失败。
- ServiceManager 的两套额外引用采用 `python3 scripts/check-migration.py --probe module.neo4j --only Neo4jControls --output OUTPUT` 与 module.rustfs 的 RustFSControls。以上次回执副本为输入，仅在通过后更新相应控件摘要。两次退出 0，重核旧引用见独立后审。共享 Composition 引发的历史注册计划缺项见[隔离实窗](frankenphp-composition.md)。所有 L2 观察仅用于本次变更影响复核。
- `python3 scripts/check-migration.py --target module.frankenphp --self-test` 退出 1，提示 missing or empty reference docs/v1/acceptance/module.frankenphp.json。存在开放断言，没有将通过索引写入严格验收目录。该命令在自测前停止。
- 自测单独运行 `python3 -B scripts/test-check-migration.py`，41 项通过。进一步以 LLDB 16.0.0 批处理启动独立 1.12.2 子进程，保留 ASLR，9 秒内未取得 PID 文件和故障栈，超时结束了本次专用调试组。未更改调试权限。此步骤无结论。
- Homebrew 预演的新增依赖为 argon2、capstone、gd、gmp、oniguruma、libpsl、tidy-html5、php-zts、watcher。将升级的已装依赖为 freetds、jpeg-turbo、icu4c@78、krb5、libpq、pcre2、libnghttp3、libngtcp2、curl、net-snmp、openldap。已清理临时 XDG 配方信任文件，未执行真实安装、升级或卸载。
- 共享文件与控件影响复核完成后，`python3 scripts/check-migration.py` 退出 0。22 项既有行为仅更新后审摘要，另补一条既有注册的双向验证，不改变其他目标状态。默认检查通过不代表单目标严格验收通过。

## 12 月 24 日续验

以下结果更新上文对应缺项。续验起点 969b7f0c，产品修订 5bb47c5a，测试补充 86f8fe7d。AppKit 开发宿主 SHA256 为 6f7998bb12025b4d79cb5816372367b0469e8a891e5d0f9c733cdf257b9cfb33，每次在隔离数据根启动 App.tsx，拒绝运行中重载。OUTPUT 为本页相邻 franken-native 目录。旧记录仅在路径未受变更影响时沿用。

### 分流探测、目录和文件

- 固定原版 FrankenPHP/index.ts 的 binVersionRaw 直接连接 stdout 与 stderr。原 Rust 加空格使 Caddy v2.10 和 .2 h1:fixture 被截为 2.10。执行 `cargo test --locked -p flyenv-caddy --test franken_cache -- --skip linked_cache` 初次复现。只改 FrankenPHP 拼接和探测键 components/2。按相同测试目标分别过滤 split_output、process_cache、log_cursor 通过。预置旧缓存后两扫只探一次得到 2.10.2。三个独立进程 21621、21646、21662 的两个文件累计探测次数 [1,1] → [1,1] → [1,2]，仅替换的 1.10.2 重探为 1.10.3。坏缓存可复制时零下载发布，缺少版本不可选，卸载保留缓存。此项仍未模拟普通复制失败后的重下。
- `python3 -Bu tests/ui/franken-finder.py OUTPUT` 通过。[分流和退出 9 两行](franken-native/split-and-invalid.png)中仅完整版本可启动。Open 对应隔离安装目录，核验后只关新 Finder 窗口。
- `python3 -Bu tests/ui/franken-offline.py OUTPUT` 通过。最初两次发现导航前已有请求，改为从启动前计数且仅展示目标，去掉多余点击。代理只返回 503。[冷启动](franken-native/catalog-offline.png)一次 CONNECT 到 api.one-env.com:443，空态无额外通知。[有效缓存](franken-native/catalog-offline-warm.png)含 1.10.1 与 1.9.1，刷新、离开重进无新增请求。过期 3601 秒后增加一次同主机连接，仍未写主配置。未测成功传输全程次数。
- `cargo test --locked -p flyenv-application --test franken_catalog` 分别过滤 discovery_retries 与 export_frankenphp_drafts 通过。探测变更后复核重试。另存覆盖导入源同目录及异目录，重复写内容一致。软链和过长名称失败无新增条目，导入源和受管两份配置不变。日志测试覆盖长中文行、跨块 UTF-8、截断重置和轮转。不含 root 所属旧文件。
- 运行 `cargo clippy --locked -p flyenv-caddy --all-targets --no-deps -- -D warnings`，补进程测试后单独检查 --test franken_cache，均通过。架构检查通过。

### Homebrew 真实副作用与失败边界

用户许可仅安装和卸载本轮新增 FrankenPHP，保留新增依赖，允许预演列出的 11 项升级。Homebrew 7.0.17。临时 XDG_CONFIG_HOME 只信任 dunglas/frankenphp/frankenphp 和 shivammathur/php/php-zts 两个配方，关闭自动更新、分析、清理、自动卸依赖及依赖反查，结束后清除临时信任。沿用原有 tap。真实操作通过一次性 /tmp/fp-brew-authorized.py 驱动正式窗口，不作为可自动重跑的脚本。先核对空 Cellar、无入口及两次 `brew install --dry-run --formula --verbose dunglas/frankenphp/frankenphp` 的目标和依赖清单一致。

1. 从[未安装行](franken-native/real-brew-before.png)打开[终端](franken-native/real-install.png)，实际执行 `brew install --formula --verbose dunglas/frankenphp/frankenphp`。核实[提示](franken-native/real-brew-prompt.png)后通过原终端输入 y。[安装完成](franken-native/real-install-done.png)后确认[刷新](franken-native/real-install-refresh.png)，核验收据与 --version，得到 1.13.6、PHP 8.6.0、Caddy 2.11.9，[服务表](franken-native/real-installed-service.png)识别同一版本。
2. 取消卸载时程序仍在。仅确认 `brew uninstall --formula --verbose dunglas/frankenphp/frankenphp`。检查 Cellar/frankenphp、opt 和 bin 入口均已移除。[卸载终态](franken-native/real-uninstall-done.png)报告后续刷新失败，临时信任失效，[旧行](franken-native/real-uninstall-refresh.png)保留。没有重复卸载。另一隔离实例先[拒绝不受信任的配方](franken-native/real-untrusted.png)，测试侧临时单独信任该配方后[刷新回 Install](franken-native/real-recovered.png)，info 的 installed 为空。原会话未证明自动恢复。
3. 比较安装前后 brew list --versions --formula。保留新增 argon2 20190702_1、capstone 5.0.9、gd 2.3.3_6、gmp 6.3.0、oniguruma 6.9.10、libpsl 0.23.3、php-zts 8.6.0、tidy-html5 5.8.0、watcher 0.14.5。实际升级 curl 8.21.0 → 8.24.0、icu4c@78 78.3 → 78.3_1、libpq 18.6 → 19.0、net-snmp 5.9.5.2 → 5.9.5.2_2、openldap 2.7.0 → 2.7.2，旧版本仍在，opt 已指向新版本。预演其余六项未变化。
4. `python3 -Bu tests/ui/verify-caddy-actions.py upgrade OUTPUT/upgrade --frankenphp "$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp"` 通过。隔离管理器的[两版收据](franken-native/upgrade/brew.png)来自目标 tap，[升级预览](franken-native/upgrade/preview.png)与清理均取消，变更命令为零。未实际升级 FrankenPHP。
5. 独立前审补核原版 Version.ts 的 brewInfoJson。单次 info 失败被捕获并返回空数组，所以 tap 查询或添加失败时调用 info 零次，tap 成功后即使首次 info 失败仍调用第二次。以此更正早期描述。Rust 保留缺 tap 确认、信任错误提示和单次查询，差异未签结。

### 调试器对照

此前 LLDB 清空自身环境时启动超时。先验证保留环境能启动调试子进程，再仅对被调试的 1.12.2 设置 target.inherit-env false 和临时 HOME、XDG、PHPRC、PHP_INI_SCAN_DIR、TMPDIR，保留 ASLR。无站点，admin off。首例 PID 14586 存活 25 秒。adapt JSON、旧 session 两项、空 php.ini、两线程四组 PID 14893、14911、14948、14975 各存活 7 秒，确认命令和隔离配置后定向结束，调试器仅停在 SIGTERM。未捕获既有四次 SIGSEGV 的故障栈。没有更改默认线程、系统 INI 或启动条件。

PARITY module.frankenphp frankenphp.catalog frankenphp.catalog.reverse 5bb47c5a3abdbc7522ed2ea2d8b4bc14e78c7fe9 隔离实窗冷启和过期各一次 CONNECT，有效缓存刷新与重进零新增请求，503 后旧缓存字节保留

PARITY module.frankenphp frankenphp.brew frankenphp.brew.forward 5bb47c5a3abdbc7522ed2ea2d8b4bc14e78c7fe9 实窗安装 1.13.6，核对收据及服务行，取消卸载后程序仍在，确认后 Cellar 与入口移除

PARITY module.frankenphp frankenphp.brew frankenphp.brew.reverse 5bb47c5a3abdbc7522ed2ea2d8b4bc14e78c7fe9 卸载成功后刷新因信任失败而保留旧行，独立实例拒绝未信任配方，临时信任单配方再刷新显示 Install

PARITY module.frankenphp frankenphp.logs frankenphp.logs.reverse 5bb47c5a3abdbc7522ed2ea2d8b4bc14e78c7fe9 无选择和错误版本拒绝，轮转后旧游标不能清空，新游标仅清空当前 out，历史和其他通道与版本保留

### 续验检查

补充导出测试后 `cargo clippy --locked -p flyenv-application --test franken_catalog --no-deps -- -D warnings` 通过。默认检查首次只提示 caddy.static 的 discovery.rs 摘要过期，独立后审确认 Caddy 路径不变，更新该项摘要后 `python3 scripts/check-migration.py --self-test` 退出 0，41 例通过。单独执行 `python3 scripts/check-migration.py --target module.frankenphp --self-test` 仍退出 1，缺少 docs/v1/acceptance/module.frankenphp.json，五条方向断言仍阻塞，未生成通过索引。

### 日志页截图对齐 · e8b51260

以用户两张截图和固定版 FrankenPHP/Logs.vue、Log/setup.ts 为依据。独立前审 /root/pre 核实标题栏连体单选、正文只读和底栏三段。仅当选中版本存在时读该版本 start-out 或 start-error。原有 entry.forward 关于无选择不建编辑器的记录只对应旧修订。现在无选择保留编辑器并禁止读写。未更改文件来源、清空保护和桥接契约。

- `python3 -Bu tests/ui/verify-franken-native.py --mode logs --screenshots-dir OUTPUT --frankenphp "$HOME"/Library/PhpWebStudy/app/frankenphp/{1.10.1,1.12.2}/frankenphp`。首次断言左缩进差 11，接入 joined onCard 与 monacoLayout 后英文通过。补中文浅色 1440×948，首次对话框使用英文 Cancel 失败，按实际语言修复驱动后通过。标题栏 61，组高 32，距卡左约 12、上约 16，缩略栏宽 120。依次核验[缺文件](franken-native/log-card/missing.png)、[零字节](franken-native/log-card/initial.png)、[持续写入后的正文](franken-native/log-card/out.png)、[错误](franken-native/log-card/error.png)和[清空](franken-native/log-card/cleared.png)。使用隔离样本，不改本机原文件。
- `python3 -Bu tests/ui/franken-offline.py OUTPUT` 通过。[未选普通](franken-native/log-card/unselected-out.png)和[未选错误](franken-native/log-card/unselected-error.png)均无可用操作。同步实包驱动中的过期预期，未重复实包操作。nsh check、架构和默认迁移检查通过。
- 用户现场只读核对，原版和 Native 的 1.12.2 两份启动日志均为 0 字节，原版 1.10.1 的 out 有 session.sid_length，Native 的 frankenphp.log 是单独运行日志。未自动混用不同来源。

PARITY module.frankenphp frankenphp.entry frankenphp.entry.forward e8b51260d64b915b9d24e6eae3a38e231195e2b7 无安装时自动显示 Static，日志两通道均显示 No Logs，三项工具禁用，不创建启动日志和 Caddyfile

PARITY module.frankenphp frankenphp.logs frankenphp.logs.forward e8b51260d64b915b9d24e6eae3a38e231195e2b7 中文实窗普通日志从零字节追加后自动显示，切换只见对应通道，轮转后取消保留、确认仅清空当前 out

### 1.12.2 真实输出对照

更正上次截图来源推断。09:41 再次只读核实时，运行中的原版进程 36903 的 fd 1 指向 1.12.2-start-out 日志，已有 4096 字节，fd 2 为对应 error，0 字节。此前文件大小只代表当时状态。原版 ServiceStart.ts 以追加方式接两路文件，Rust service.rs 同样分开追加。未使用 frankenphp.log、其他版本或伪造输出填空。

- 固定原版模板仅另设 admin off 和隔离路径，以相同二进制及追加文件描述符测试。Caddyfile 直接启动和 adapt JSON 加私有 INI 搜索目录启动两组，分别只变更线程指令。两线程均为 0 字节，默认均为 4096 字节，含 32 处 session.sid_，stderr 均为空。此前 PIPE 采集不代替文件实测。不推断 PHP 内部缓冲机制或线程与崩溃的因果。
- `python3 -Bu tests/ui/verify-franken-native.py --mode startup-logs --screenshots-dir OUTPUT --frankenphp "$HOME"/Library/PhpWebStudy/app/frankenphp/{1.10.1,1.12.2}/frankenphp` 通过。前提为该机 PHP 会产生可见的启动提示。AppKit 临时根重建 7315700b 旧 Native 模板，使用回环临时端口，不预填日志。[两线程](franken-native/startup-logs/two.png)是 0 字节，[仅注释该行](franken-native/startup-logs/default.png)是 4096 字节并呈现两条弃用提示。补入默认组必须新增输出及逐条核对提示的断言后重测一致。两组停止均释放端口，文件内容保持各自设定。新装中英文模板均已沿用原版注释，不替用户重写存量模板。

[默认配置与只读恢复增量验收](frankenphp-defaults.md)更新 frankenphp.config.forward 的运行证据。
