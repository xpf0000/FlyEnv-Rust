# PHP macOS arm64 本轮实测

日期 2026-12-24。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，运行比较起点 e022165d4d9f7b7a7f7141b7c4220cb66206e7ff。项目实窗复跑覆盖本提交 TSX 和 PHP 变更，使用 NSH 开发宿主和 Rust 1.100.1。两套运行时为 8.3.32 与 8.4.23。命令中的 FPM_A、FPM_B 分别为两套真实 `sbin/php-fpm`。实测用独立应用目录。

| 范围 | 命令与结果 |
| --- | --- |
| PHT2–5 · FPM 实窗与配置 | `python3 -B tests/ui/verify-php-fpm.py --fpm FPM_A FPM_B --screenshots-dir docs/v1/evidence/macos/php-goal-final` 退出 0。两套池用私有套接字响应 FastCGI。保存 8.4 行 ini 后只重启该行。见 [运行窗](php-fpm-running.png) 和 [PHP 操作菜单](php-menu.png)。 |
| PHT4 · 显隐隔离 | `python3 -B tests/ui/verify-php-hide.py --fpm FPM_A FPM_B` 退出 0。隐藏 PHP 保留两个 FPM PID。隐藏 PHP-FPM 回收两池，PHP 表仍可访问原行。 |
| PHT7 · 项目实窗和 HTTP | `python3 -B tests/ui/verify-php-projects.py --fpm FPM_A FPM_B --screenshots-dir docs/v1/evidence/macos/php-goal-final/projects` 退出 0。行内路由改动后重测普通服务的启动、读取、重开、换版本与回收。8.4.23 重开后换 PID，切 8.3.32 后同端口响应并回读 CLI、cwd 与环境。见 [运行](projects/running.png)、[切换版本](projects/switched.png) 和 [日志](projects/logs.png)。 |
| PHT7 · 项目桥接与授权边界 | `FLYENV_TEST_FPMS=FPM_A:FPM_B cargo test --locked --offline -p flyenv-application --test php_projects -- --ignored --nocapture --test-threads=1` 退出 0，项目测试 1 项。改动后 `cargo test --locked --offline -p flyenv-php --lib` 退出 0，36 通过、4 跳过。仅捕获 Terminal 派发命令。后台拒绝后状态为 error 且无 PID。 |
| PHT7 · 交互路由 | `nsh test tests/ui/PhpProjects.test.tsx --target macos` 退出 0，中英 2 项。复跑以代理收到目标 ID 和修订为断言。首轮场景未挂载通知，随后调整代理观察位置与断言顺序。真实授权及调用结果仍待验。 |
| 公共组件和静态检查 | [10 项探针](../module.php-probes.json) 均退出 0。PHP 服务、常用配置、禁用函数、扩展、扩展表、端口终端和创建的 AppKit 测试均通过。架构运行及自检、wire 自检、迁移脚本自检、`nsh check App.tsx` 均通过。改动 Rust 文件 rustfmt 通过。工作区全量 fmt 有无关文件既有格式差异。 |

共享探针只证明实际执行的公共场景。其余验收缺项见 [PHP 目标记录](../../../modules/module.php.md)。Windows 和 Linux 待验。

## 2026-12-25 增量验收

macOS arm64 15.0.1，NSH 开发宿主，生产代码基于 `865a751a78a7f0beffdc3534acb0c1c498a50664`。使用临时应用目录与项目目录。

| 断言 | 命令与结果 |
| --- | --- |
| PHPJ.picker.directory | `python3 -B tests/ui/verify-php-project-picker.py` 退出 0。正式 PHP 项目编辑器打开原生目录面板。两次取消均保持项目存储字节。选中目录后第二次取消保留所选路径，保存并重开读回同一条记录。原目录内哨兵文件保持原字节。首次执行缺少默认服务必填命令，改用原版非服务项目表单完成持久化断言。 |
| PHPJ.tray.stop | `python3 -B tests/ui/verify-php-projects.py --tray --fpm FPM_A FPM_B --screenshots-dir OUTPUT` 退出 0。主窗隐藏后，PHP 8.3.32 仍由 PID 43758 在 49969 端口响应。点击同一宿主的现代托盘 PHP 项，进程退出、端口释放，原 AppKit 宿主仍在运行。初次执行在异步停机完成前查询端口，后补终态等待。复跑发现设置夹具缺 accent，补齐后通过。 |
| PHPJ.sudo.terminal | `python3 -B tests/ui/verify-php-terminal-sudo.py` 退出 0。经用户同意，从正式 PHP 项目行启用并启动 sudo，真实 Terminal 命令只在临时项目目录写入回执。内容为 `0`，文件属主 UID 为 0。后台拒绝由既有 Rust 回归覆盖。 |

本轮托盘证据覆盖现代托盘的一条普通 PHP 项目停服。目录面板证据覆盖 PHP 项目编辑器选目录与取消。经典托盘、多项目组合和 Finder 仍待核。创建向导的补验见下文。

## 2026-12-25 PHP 分组派发

增量起点 `c15a293f9f37b77100693e442d451616193db296`。环境为 macOS arm64、NSH 开发宿主和 Rust 1.100.1。生产代码使用 PHP 工作区保存的项目修订，命名组通过 `groupProjects` 取得同一修订。

| 命令 | 结果 |
| --- | --- |
| `nsh test tests/ui/PhpProjects.test.tsx --target macos` | 4 项通过。AppKit 夹具核对全局开关经 `Power.toggle` 进入 PHP，两种同端口排列只启动前项，独立普通项目继续启动并可定向停止。命名组得到 `failed,not-run` 或 `failed,started`，分别对应继续策略的两种设置。后台 sudo 返回失败，Terminal 拒绝只显示一次有原因的反馈。中英文项目行继续通过。首次接入全局模型的测试遗漏了夹具服务声明，补齐后通过。 |
| `cargo test --locked --offline -p flyenv-php --lib` | 36 项通过，4 项跳过。新断言验证 PHP 成员明确请求后才收到修订，派发一次，后台拒绝且无 PID。 |
| `python3 -B scripts/check-wire.py --write --self-test` | 通过。保持现有 `groupProjects {}` 兼容，生成 PHP 新消费者的可选请求及回执字段。 |
| `python3 -B tests/ui/verify-php-terminal-sudo.py --sidebar` | 首次实窗点击后等待 UID 超时。第二次加观测，正式窗口显示“已从终端执行，无法获取执行结果”，UID 文件仍未出现。两次退出 1。该证据确认侧栏派发回执，实际提权留待有交互时复测。 |

两种托盘 PHP 项共用模块开关，实机补验见下文。[PHP 目标记录](../../../modules/module.php.md)

## PHP-FPM 通用 Nginx include 实测

`python3 -B tests/ui/verify-php-fpm.py --legacy-nginx /opt/homebrew/bin/nginx --fpm FPM_A FPM_B` 退出 0。正式 PHP-FPM 窗口启动 PHP 8.3.32 和 8.4.23，两套池均通过 FastCGI，应用数据根下的 `nginx/common/conf/enable-php.conf` 缺失。单独的手写回环站点引用通用文件，缺文件时 `nginx -t` 报错。夹具从固定原版提交读取 macOS 模板，分别填入两套真实池的私有 socket。两次配置检查通过，HTTP 回读对应版本、`fpm-fcgi`、私有 ini 路径和查询参数。两套 PHP-FPM 从正式窗口停止，socket 均已释放。

上述首次复现使用临时模板。自动发布增量起点为 `642c69919ef5e3b4036f4aef0141deb8dc8ed653`。以下复测使用 macOS 15.0.1 arm64、Rust 1.100.1、NSH 开发宿主、两条实际 PHP-FPM 8.3.32/8.4.23 和 Homebrew Nginx/OpenSSL。各次运行使用隔离目录与回环地址。

| 命令 | 结果 |
| --- | --- |
| `python3 -B tests/ui/verify-php-fpm.py --legacy-nginx /opt/homebrew/bin/nginx --fpm FPM_A FPM_B` | 退出 0。正式窗依次启动两版，Nginx 对应用生成的通用 include 分别通过 `-t` 和实际 HTTP，回读对应版本、私有 ini 和查询参数。停止后文件字节保留，两条 FastCGI 套接字释放。 |
| `cargo test --locked --offline -p flyenv-application --test php_fpm -- --include-ignored` | 6 项通过。通过 `FLYENV_TEST_FPMS`、`FLYENV_TEST_NGINX`、`FLYENV_TEST_OPENSSL` 传入实际可执行文件。冷 PHP 启动仅准备通用配置及依赖。验证已加载 Nginx 恢复缺失依赖、旧模板只更新端点、版本专用及自定义文件保留、外链拒绝及失败时 PHP 可继续处理 HTTP/TLS。 |
| `cargo test --locked --offline -p flyenv-nginx -p flyenv-core --lib` | Nginx 15 项及 core 102 项通过。 |
| `python3 -B scripts/check-architecture.py --runtime --self-test` | 通过。 |

该增量覆盖开发宿主和 AppContext，签名产物需要最终目标验收时重建。[独立后审](../../../reviews/php-fpm-post.md#通用-nginx-include-增量后审)

## PHP 新建项目原生目录面板

以 `ca75624b` 为代码起点，macOS 15.0.1 arm64 的正式 App.tsx 窗口运行 `python3 -B tests/ui/verify-php-project-picker.py --creation`，最终退出 0。PHP 标签内打开 Laravel 向导，第一次取消保持空目录和禁用确认，原生面板选择包含空格的临时目录，第二次取消保留已选值。关闭后从站点更多菜单重新打开 Laravel，读回同一草稿路径。取消向导后没有新增项目或站点记录，目标目录仅含原有见证文件。首次运行遇到实时重建中断，第二次运行未滚动侧栏找到站点入口，补滚动后通过。默认参数的项目编辑器选目录、保存和重开也重新通过。独立复核覆盖正式控件和文件见证。

## PHP 失效安装行

以 `00a1dbe7` 为代码起点，`python3 -B tests/ui/verify-php-invalid-installation.py` 在 macOS 15.0.1 arm64 正式开发宿主退出 0。隔离的 `php-fpm` 测试程序实际执行版本探测并以 9 退出。失败行保留目录按钮，无启动及详情入口。点击后受限的 Finder 观察器确认打开目标目录并关闭新窗口。临时程序从原路径移除后，再次点击得到要求刷新列表的错误。此项使用真实 AppKit、Finder 和探测失败夹具。签名产物及其他 Finder 文件入口未在该项覆盖。

独立复核指出 PHP 服务页对所有安装都隐藏启动控件。补测切换到 PHP-FPM 页，确认同一失效行的 Unrecognized 控件可见且禁用，重跑退出 0。

## PHP 经典托盘与 Terminal sudo

增量起点 `1027a48e`，macOS 15.0.1 arm64，NSH 开发宿主。使用隔离 PHP 项目和应用数据，每种入口新建一份项目夹具。

| 命令 | 结果 |
| --- | --- |
| `python3 -B tests/ui/verify-php-classic-tray.py --php PHP_CLI` | 退出 0。主窗隐藏时两次从经典菜单点 PHP，真实 CLI 8.3.32 在临时目录监听回环 HTTP。响应回读程序、工作目录和 PID，并与监听者匹配。第二次点击释放同一 PID 与端口，宿主保持运行。 |
| `python3 -B tests/ui/verify-php-terminal-sudo.py --sidebar` | 退出 0。正式侧栏显示派发回执，Terminal 写出 `0`，文件属主 UID 为 0。前两次仅有派发回执，本次补齐系统效果。 |
| `python3 -B tests/ui/verify-php-terminal-sudo.py --tray classic` | 退出 0。主窗隐藏后点真实经典托盘 PHP 项，Terminal 写出 `0`，文件属主 UID 为 0。 |
| `python3 -B tests/ui/verify-php-terminal-sudo.py --tray modern` | 退出 0。主窗隐藏后点真实现代托盘 PHP 项，Terminal 写出 `0`，文件属主 UID 为 0。 |

sudo 用于一次性命令回执。外部 PID 文件、宿主登录启动和系统包写入保留为独立断言。

## PHPJ4 普通服务 PID 文件

2026-12-25，macOS arm64，增量起点 c622ed52。两个静态 PHP 安装只读克隆至临时目录，应用数据、HOME、项目、日志及回环端口均隔离。原版映射和实际差异见[独立审查](../../../reviews/module.php-delta-review.md#phpj4-普通服务后审)。

- `FLYENV_TEST_FPMS=FPM_A:FPM_B cargo test --locked --offline -p flyenv-application --test php_projects -- --ignored --nocapture --test-threads=1` 退出 0，41.01 秒。起点拒绝 pidPath。修正前启动脚本退出即丢失子服务，第一次保活实现停止时报 EPERM。修正后后台脚本退出、9.8 秒才发布的 PHP PID 可与 HTTP 回读匹配，显式停止、外部终止后轮询清理均通过。另一项目仍能响应。空文件再填入、旧 PID 清理、换成另一服务 PID 再停机、外组启动失败、符号链接编辑保留原服务、环境文件别名、旧内容恢复及并发写入保留和备份路径均有断言。冲突夹具初次执行遗漏旧文件，补建后验证备份字节。
- `cargo test --locked --offline -p flyenv-platform -p flyenv-core -p flyenv-php -p flyenv-nginx --lib --quiet` 合计 179 通过，4 跳过。项目 Terminal 和 Node 项目集成共 10 通过。四包 Clippy --lib --no-deps、修改文件 rustfmt、架构 runtime/self-test、wire 自检均通过。默认 rustc 1.86 低于依赖要求，wire 切换至 本轮 Rust 工具链后匹配 82 个类型与 613 个模块方法。ohmyrust audit 首次指出 PID 文件 expect 与上轮 Nginx PHP 模板 unwrap，改用显式分支后 0 错误，219 警告。
- 目标计划列出 20 类和 10 项探针。目标自检仍缺 `docs/v1/acceptance/module.php.json`，默认检查首项为既有 Caddy 消费者后审过期。
- `python3 -B tests/ui/verify-php-projects.py --pid-file --fpm FPM_A FPM_B --screenshots-dir /tmp/flyenv-php-pid-appkit` 退出 0。正式项目编辑器保存绝对路径，侧栏启动后文件、HTTP、lsof 同为 28699。进入 PHP-FPM 再返回仍为同一 PID。停服重开后 8.4.23 为 28917，快编到 8.3.32 后同端口 51684 对应 28999。中途一次重编遇到监督器闭包签名错误，修正后从新目录完整重测。首次窗口验证发生于后台子进程修正前。

## PHP 新建项目在线运行时矩阵

2026-12-25，macOS arm64，增量起点 7cefcaa7。正式 App.tsx 的 PHP → New Project → Laravel 12。运行 `python3 -B tests/ui/verify-php-create.py --online --fpm FPM_A --path-php CLI_B --phar COMPOSER --screenshots-dir OUTPUT`，依次用默认参数、`--system-php`、`--system-composer`、两开关同时开启。每次独立目录，PATH 只前置隔离副本。自更新前的 Composer 2.9.5 官方 PHAR SHA-256 为 `c86ce603fe836bf0861a38c93ac566c8f1e69ac44b2445d9b7a6a17ea2e9972a`。HOME、Composer 缓存、SQLite 数据库、原生面板选择的含空格目录均在临时根。保留网络代理环境，本项未操作应用代理设置。

| PHP | Composer | 实测结果 |
| --- | --- | --- |
| 指定 8.4.23 | 指定副本 | 退出 0，Laravel Framework 12.78.0，站点草稿通过。 |
| PATH 8.3.32 | 指定副本 | 退出 0，Laravel Framework 12.78.0，站点草稿通过。 |
| 指定 8.4.23 | PATH 副本 | 退出 0，Laravel Framework 12.78.0，站点草稿通过。 |
| PATH 8.3.32 | PATH 副本 | 旧受管 PTY 路径曾在摘要矩阵自更新时对 root-owned Composer 子进程身份查询返回 EPERM。改用交互式 PTY 后，四组合均成功，Laravel Framework 12.78.0，站点草稿通过。 |

用临时 PHP ini 记录实际 PHP_BINARY、命令、PHAR 路径和摘要。每组依次为 self-update、create-project，两个阶段使用同一解释器与文件，第二阶段摘要为 `564e8ef1c09f08d3e3244b652e61379ee5153a8ea014debce0490ac9f81ec8de`。指定安装的原件摘要保持。发布后检查 public/index.php、vendor/autoload.php、composer.lock、laravel/laravel、暂存目录移除和 artisan 版本。Create Host 进入 public 根及 Laravel rewrite，项目和站点登记无新增。见[选择](online-form.png)、[真实终端](online-result.png)、[站点草稿](online-site.png)。

此前另一组四组合均通过，带摘要矩阵中的间歇 EPERM 经隔离探针定位到 root-owned Composer 子进程身份查询。PHP Composer 创建现使用普通交互式 PTY，不依赖进程身份扫描。修正后以当前 Rust 代码和官方 Composer 2.9.5 PHAR（SHA-256 `c86ce603fe836bf0861a38c93ac566c8f1e69ac44b2445d9b7a6a17ea2e9972a`）重跑 `python3 -B tests/ui/verify-php-create.py --online --fpm "$HOME/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm" --path-php "$HOME/Library/PhpWebStudy/app/static-php-8.3.32/bin/php" --phar /tmp/flyenv-php-interactive/composer-2.9.5.phar --screenshots-dir /tmp/flyenv-php-interactive/final-current-source`，四个参数组合均退出 0，AppKit 原生面板选择真实目录，Laravel Framework 12.78.0 和站点草稿发布通过。离线 Composer 2.8.7 回归先遇站点行在滚动区外，随后遇宿主已安装的较高 PHP 抢占站点默认值。补齐回滚侧栏和手动选定临时 PHP 后完整退出 0，覆盖两个入口、取消、重开、站点保存及静态确认。本次手选仅证明选定运行时的保存，宿主多版本下的默认值另验。

## PHP Composer 交互式 PTY 修正

2026-12-25，PHP 创建路径从 `reserve_managed` 改为 `reserve_interactive`。前者会调用 macOS 进程信息 API 读取子进程身份并据此监管进程树。这是 Rust 迁移实现新增的终端监管逻辑，不是 Terminal.app 或 PTY 默认带来的行为。Composer 创建只保留前台 PTY 的输出与交互、Ctrl-C 取消和成功后的项目发布，不再扫描子进程身份或按 PID 信号控制。普通服务的其他受管终端调用未改。

`cargo test --offline --locked -p flyenv-terminal --lib -q` 12 项通过。`cargo test --offline --locked -p flyenv-application --test php_create -q` 1 项通过。PHP 创建测试覆盖成功发布、取消抑制发布和关闭期间的发布竞态。Clippy 使用 Rust 1.100.1 对 `flyenv-terminal` 和 `flyenv-php` 检查通过。当前系统的仓库 stable 工具链报告 Rust 1.86.0，无法读取锁定依赖要求的最低 Rust 版本，因此测试和 Clippy 显式指向已安装的 1.100.1。

## Rust 工具链选择

仓库此前的 `rust-toolchain.toml` 选择 rustup 的 `stable`，本机 stable 为 Rust 1.86.0。系统 PATH 中的 `/opt/local/bin/rustc` 排在 rustup shim 之前，因此只调用 rustup 管理的 Cargo 仍会启动 1.86.0，并因锁定依赖最低版本而失败。现已把仓库工具链固定为 1.100.1，并在 README 的本地环境准备命令中把 `RUSTC` 指向 `$HOME/.cargo/bin/rustc`。CI Linux arm64 与 macOS job 同样安装固定版本及 clippy、rustfmt。

在 macOS arm64 本机以 `PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc"` 执行，`rustc --version` 返回 1.100.1。以下锁文件命令通过。

| 命令 | 结果 |
|---|---|
| `cargo test --offline --locked -p flyenv-terminal --lib -q` | 12 项通过。 |
| `cargo test --offline --locked -p flyenv-application --test php_create -q` | 1 项通过。 |
| `cargo test --offline --locked -p flyenv-application --test php_packages -q` | 1 项通过，包含 PHP 来源切换、Homebrew 冲突阻断和真实受控 PTY 的 fixtures。 |
| `cargo clippy --offline --locked -p flyenv-terminal -p flyenv-php --lib --tests --no-deps -- -D warnings` | 通过。 |

## PHP 与 PHP-FPM 侧栏图标

macOS arm64，2×，代码起点 69710320。原版 `python3 -B tests/parity/original-renderer/php-service-probe.py --sidebar --screenshots-dir REF` 在隔离 Electron 的真实滚动容器挂载原版两个 aside.vue，使用停止夹具。原版展开槽 38pt，图框 30pt，四周内边距 4pt，折叠槽 45pt。迁移前 [AppKit 服务窗](php-service.png) 的展开图标在 2× 下只有 36×36，椭圆被裁切。

`python3 -B tests/ui/verify-php-sidebar.py --screenshots-dir OUTPUT` 通过正式 App.tsx 点击 PHP-FPM 再回 PHP，英文、停止、PHP 选中。浅色原版和 AppKit 均为 1200×800 展开、900×800 折叠。深色只取 AppKit。原版仅挂两行，AppKit 读宿主发现的安装，核对范围为两个标志的大小和位置。按通道差大于 55 度量。距每行顶部 15px 截取高 60px，展开 x=54 宽 76，折叠 x=15 宽 56 避开滚动条。各图两行局部结果均为 (8,16,44,28)。固定纵坐标初版因滚动位置变化失败，改用实时行坐标后四态通过。

| 整窗 | 两行顶部 px | SHA-256 |
| --- | --- | --- |
| [original-php-sidebar-folded](original-php-sidebar-folded.png) | 0, 90 | `91fdad454a50fe0a576e63487da02bb90a181fa6ae8c5078950fd1b358a26995` |
| [original-php-sidebar](original-php-sidebar.png) | 0, 90 | `cf17a2cded85cd5ae5c3daa6f59e605f93a3e2d537b67400932c74dadfb7c0bf` |
| [php-sidebar-dark](php-sidebar-dark.png) | 964, 1054 | `ff3838fc0b814953debb21757aab75f4b9f5d93996b1cc06cda93ec67bd16817` |
| [php-sidebar-folded-dark](php-sidebar-folded-dark.png) | 842, 932 | `e808f0440890a2755428a5d8635060f551154ab1cb1289219d14df66b17794ca` |
| [php-sidebar-folded-light](php-sidebar-folded-light.png) | 752, 842 | `2ed60fb413f8435ef18ddf956b885a87a89ad2dad99bc4f5f42d0de77375bcef` |
| [php-sidebar-light](php-sidebar-light.png) | 874, 964 | `df5a05148d561975e89303bf3e19b885c4b40cba721072a9564a94e476135b5d` |

`nsh check App.tsx` 改用 ~/.cargo/bin 工具链通过，默认工具链版本偏低。Registry macOS 测试、架构 runtime/self-test 通过。共享栏 L1 回归 `python3 -B tests/ui/verify-minio-wordmark.py` 通过，原有五段字标 60×8 px。

## PHPJ4 Terminal PID

2026-12-25 macOS arm64，开发宿主 App.tsx，起点 e0151be094acdfd0e712b276d4658671cafeb9be，代码与测试 Git tree c07e3654ccab6949bea631d5ade129fe10bf3a99。隔离 HOME 和项目目录，PHP 8.4.23。以下退出码均为 0。

- PHPJ4.terminal.register / replace / exit · `python3 -B tests/ui/verify-php-projects.py --terminal --fpm "$HOME"/Library/PhpWebStudy/app/static-php-8.[34].*/sbin/php-fpm --screenshots-dir /tmp/flyenv-php-terminal-shutdown`。正式项目菜单经 Terminal.app 启动。行 PID 67774、项目文件、HTTP 返回和监听端口 56964 一致。将文件替换为独立 sleep 的 PID，项目行停止释放 PHP，sleep 存活且文件保留。清理测试文件后再次派发，PID 68083，侧栏退出释放监听。
- PHPJ4.terminal.identity / poll · `cargo test --locked --offline -p flyenv-core --lib language_projects::run::terminal` 两项。模拟 osascript 派发，真实 zsh、私有套接字、旧 PID、外部 PID 拒绝、子进程自退。后审后在已退出与停止确认之间模拟状态轮询，确认登记保留，解除标记后才清除。新增断言后两项及 core Clippy -D warnings 通过。
- 共享回归 · core、terminal、php 的库测试 103、9、36 通过，另有 4 忽略。application 的 php_projects 双版本真实测试 43.37 s，project_terminal 和 node_projects 共 10 项通过。三包 Clippy 修正测试子进程早退回收后通过。NSH check、PhpProjects 4 项和 Registry 1 项、architecture runtime/self-test、wire --write --self-test 通过。ohmyrust doctor、deps、audit 退出 0，审计 0 errors、219 warnings。
- 范围为普通权限及项目内本人所属文件。sudo 一次性派发沿用上文 UID 证据，新增刷新分支另验。root 文件、真实拒绝信号及重试、失去父链的服务、签名应用仍开放。

[terminal-running](terminal-running.png) SHA-256 `e8e9ed2f6f16a98a3e5de4f55e8e9121f5d29b22afb8b86691dcf38ec85392b3`

[terminal-stopped](terminal-stopped.png) SHA-256 `ac35f000d594e5898f8754fc4e7b12f19f60907248d02abe338f69602826ac8a`

## Homebrew PHP 公式真实安装与清理

2026-12-25 macOS arm64，用户批准信任单个配方后运行 `/opt/homebrew/bin/brew trust --formula shivammathur/php/php-zts`，Homebrew 返回 `Trusted formula: shivammathur/php/php-zts`。随后通过正式 PHP → 版本 → Homebrew 行执行 `/opt/homebrew/bin/brew install --formula --verbose homebrew/core/php@8.4`。Homebrew 在内嵌终端列出当前依赖计划，用户确认后完成 PHP 8.4.29 bottle 安装，正式 PHP CLI `-n -v` 返回 PHP 8.4.29，应用终端显示 `Exited (0)`。本次授权包含 libnghttp3、libngtcp2、curl、jpeg-turbo、libpq、net-snmp、openldap、pcre2 八项升级计划。

安装后的版本行刷新没有在 NSH 的单步超时内出现，测试仍通过 Homebrew CLI 清理器执行 `brew uninstall --formula --verbose homebrew/core/php@8.4`，清理日志为 `php-homebrew-cleanup.log`。最终 `/opt/homebrew/bin/brew list --formula` 不含 `php@8.4`，`/opt/homebrew/opt/php@8.4` 不存在。测试备份并恢复 `/opt/homebrew/etc/php/8.4` 和 `/opt/homebrew/share/pear@8.4`。`/opt/homebrew/lib/php/pecl` 的文件内容、权限和所有权保持，`/opt/homebrew/var/log/php-fpm.log` 仍为空。完整回执保存在 `php-homebrew-write-result.json`。

这证明了正式 PHP Homebrew 安装命令的系统包写入、PHP 8.4.29 版本回读和清理路径。版本行自动刷新与 UI 内确认卸载仍需单独补验，当前不把它们记为通过。
