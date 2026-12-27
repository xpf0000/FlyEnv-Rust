# 站点保存后的提示与 Web 服务重启

适用范围为 macOS arm64 的 `module.hosts`。本轮从 `ee88b36566c4aa1b03f7676a33cc184a7fa6ab1a` 继续，代码和测试冻结在 `322b634cd34c976ad3e17aaa7fd955c06232976c`。固定原版 `../FlyEnv` 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。首次任务起点沿用[站点原计划](../../../reviews/module.hosts-pre.md)。见[本轮前审](../../../reviews/module.hosts-restart-pre.md)和[独立后审](../../../reviews/module.hosts-restart-post.md)。

> 这个提示也去掉. 原版添加/编辑/删除站点后, 会自动重启已启动的web服务.

## R1 · 成功后直接显示列表

截图中的英文提示来自 Rust 的 `staged`。该字段只说明还有未运行的服务器需要在下次启动时载入配置。单服务与多服务提示都会在表头下方额外占一行。移除这一行和项目回填后的同义通知，手工保存完整 vhost 时沿用普通保存成功消息。传输字段、真实应用错误、失败重试、静态站确认及 DNS 和 hosts 状态均保留。

起点在独立数据根复现了 [Saved. Start Nginx…](before.png)，首行顶部为 172 pt，断言明确失败。用最终界面的两条实际登记回放原版 `Host` 列表，固定相同语言、主题、1200 × 800 窗口尺寸和端口。表头至首行衔接在原版为 136.195 CSS px，新版为 136 pt。保存前、仅有 Nginx 端口、再启用 Apache 端口及删除一条后均为 136 pt。测试核对表格位置、提示文字和重试按钮，确认服务未被启动。这里复现的是已有多行时的操作，静态站和回环高端口避免依赖用户的证书及 PHP 路径。原版截图来自固定组件夹具，侧栏周边和已批准的 DNS 按钮不参与本次几何判断。

| 主题与数据 | 原版组件 | 原生单引擎 | 原生多引擎 | 原生删除后 |
| --- | --- | --- | --- | --- |
| 英文浅色，59773 | [原版](original-en.png) | [单引擎](en.png) | [多引擎](en-multiple.png) | [剩一条](en-removed.png) |
| 中文深色，59793 | [原版](original-zh.png) | [单引擎](zh.png) | [多引擎](zh-multiple.png) | [剩一条](zh-removed.png) |

## R2 · 触发时机和进程归属

- 原版 `Host/Edit.vue`、`Host/ListTable.vue` 和 `src/render/util/Host.ts` 在提交后调用 `Service.ts::reloadWebServer`。原版按模块检查运行中且没有其他操作的版本，向 Apache、Nginx、Caddy、Tomcat 各发一次重启，不比较该站端口、配置摘要或备注。原版渲染层并发发起请求。Rust 保留当前按服务串行校验、收集独立结果及返回失败详情的流程。原版 `045c01f7` 可追溯首站选择安装和 PHP 匹配，`f84aed13` 要求停止失败不继续拉起进程。
- 站点登记先写入再应用。保存、快编、park 与确认删除共用 `hosts.ext.saveSite` 或 `removeSite`，每次成功登记只处理一次。Nginx 继续使用原有重启路径。Apache、Caddy 和 FrankenPHP 原来只在有效配置变化时重启，因此仅改备注或未给该站设置对应端口时会遗漏。起点反例中，新增后 Nginx 的 PID 从 26706 变为 26772，Apache 一直是 26740。
- 原版该函数没有列出 FrankenPHP。按本轮对已启动 Web 服务的要求，Rust 站点已有独立进程的 FrankenPHP 也参加运行中重启。没有新增冷启动候选，不常规重启 PHP-FPM，也不接管外部服务。Tomcat 沿用站点页对当前登记修订的检查和原有重启入口。退出页面后到达的检查结果不会发起新重启。已交给 Rust 的处理归受管进程所有者。
- `composition/site_restarts.rs` 在同一次登记中先让配置变化的各引擎独立应用。配置没有变化的服务待所有校验通过后各重启一次。再次核对二进制路径和运行代际。并发手动操作优先，旧代不会拉起已经停止的进程。单独的日志回收告警继续返回，不阻拦已验配置。排序、列表刷新、手工 vhost、应用重试及 MkCert 的内部保存不触发这次新增的同配置重启。
- 首站沿用原有条件。只有新增后总数为一、无正在服务或启停中的实例、无应用错误且满足原有发现条件时，才考虑首选的 Caddy、Nginx 或 Apache 和相应 PHP。MCP 与建站调用者复用登记入口，不复制页面的 Tomcat 和首站动作。

## R3 · 一次登记触发一次重启

下表出自 `registrations_restart_running_servers_even_without_a_vhost_change` 单独串行运行。站点只分配 Nginx 端口，四个受管进程各有独立高端口。断言检查状态、PID、二进制路径与运行代际。串行时还检查全局代际增量恰好等于本步预计的启动次数。新增、别名变更及 park 后还按域名请求实际内容，删除末站后该端口已回收。

| 操作 | Nginx PID | Apache PID | Caddy PID | FrankenPHP PID | 新代际 |
| --- | --- | --- | --- | --- | --- |
| 新增前 | 45522 | 45534 | 45546 | 45555 | 已启动 |
| 新增 | 45576 | 45589 | 45602 | 45612 | 12–15 |
| 编辑别名 | 45624 | 45646 | 45659 | 45670 | 16–19 |
| 仅改备注 | 45681 | 45923 | 45951 | 45974 | 20–23 |
| 同值保存 | 46055 | 46155 | 46169 | 46249 | 24–27 |
| 删除末站 | 46360 | 46439 | 46458 | 已手动停止 | 30–32 |
| park 一次生成三站 | 46500 | 46539 | 46567 | 仍停止 | 33–35 |

删除前用旧修订提交，整个状态未变。单独重试应用时，Nginx 走既有应用路径，其余进程不变。再显式停止 FrankenPHP，故中间记录了代际 28、29。park 检查两个子站的主域及别名。所有服务皆停的情况下，直接调用登记保存和删除均未产生新进程。这里直接调正式桥，不执行页面的首站策略。应用关闭后验证四个基础端口及一个站点端口可重新绑定。

## R4 · 应用窗口和非登记操作

- `verify-first-web-site.py` 从未打开服务页的空目录保存首站。Nginx 61890 和 PHP-FPM 8.4.23 返回 200，Apache 61850 静态站返回 200。Apache 首测在宿主刚退出时连接仍成功，实际监听随即消失。测试改为在 5 秒内反复检查直至端口释放，复测分别耗时 0.00、0.06 秒。没有改生产退出逻辑。
- `verify-caddy-first-site.py` 用 Caddy 2.9.1 验证首站 62344，PID 55010，HTTP 200。再以 `--conflict` 占用目标端口，保留登记，普通编辑未重启停服实例。`FirstSite.test.tsx` 检查忙态、过期修订、未显示的引擎及端口限制。
- `verify-site-operations.py quick` 走双击、输入焦点切换、重复域名退回和离开行保存。park 走取消、确认、手工证书、子站别名、折叠和重复提交。retry 从[真实失败](failed.png)经刷新、切换项目，再[重试成功](retried.png)。失败保持入口，成功后不显示启动建议。首次 park 的退出日志检测到开发宿主热更新，已按原门槛单独复测。
- `verify-tomcat-sites.py --web-change` 独立 Tomcat 10.1.63。原生页面首次实测 PID 32160，新增 Web 站点后为 32462，仅改备注后为 32601，取消删除仍为 32601，确认删除后为 32725。每次操作都检查 JSP。冻结版本复测的四个 PID 依次为 59363、59626、59744、59884。另测 Tomcat 自身的增删改和取消。没有将这个页面回调添加给读取、重试或排序。
- `tests/architecture/site-state.mjs` 导入正式模块模型，替换网络和原生控件。核对项目回填、迟到发现、静态站确认、错误重试后不发提示、快编忙时拒绝重复提交、park、取消删除、不运行的 Tomcat、排序、重试和页面释放后的异步结果。该脚本不证明系统服务已启动。初次运行发现旧模拟仍依赖不存在的 Toolbar.ts，已对齐正式入口的控件和请求。另从代码提交单独提取前端，确认不依赖工作区未提交的加载状态改动。
- 真实 Nginx 与 Apache 同开，分别使用 63071、63072、63073 和 63074、63075。[新增第二条](running-add.png)及[更名后](running-edit.png)均无启动指引，带证书校验请求、日志、手写配置、取消和确认删除、相邻站点、退出回收通过。首次实窗驱动在菜单打开前就按了删除，增加等待指定行的命令后重测。另一次因开发宿主热更新拒收，最终单独运行通过。
- 英文浅色 1200 和中文深色 800 下，四种完整 vhost 均实测保存、关闭、再打开及 Escape。保留普通成功反馈，八组均无多引擎启动指引。DNS 设置实窗检查未启用时的状态和私有映射文件随增改删及退出同步。系统 hosts 只读预览检查了无效登记重试和重开，原文件设备、inode、修改时间、SHA-256 均未改变。

## R5 · 失败与恢复

- 用被占用的 Caddy 高端口提交编辑，确认失败信息、旧网站的真实响应、保留的 FrankenPHP 绑定及不应可用的 Caddy 链接。连存两次错误登记再撤销，最初实现误将 Caddy 从 PID 41679 换成 41719。现保存一条仅在进程内生效的失败记录，在登记互斥锁内核对变更前后两份修订、引擎、二进制路径和运行代际。重复同一失败不丢失原记录。恢复原登记及已在服务的配置时保留原实例，紧接着普通保存相同内容又各重启一次。
- 在失败与撤销间显式停止并重开 FrankenPHP，替代实例正常重启，原 Caddy PID 保留。另测同次编辑中 Caddy 端口失败且 FrankenPHP 别名确有变化，后者独立应用、处理 PHP 请求并在撤销后恢复原域名。原有日志文件被替换为软链接时，继续保留外部目标并报告错误。
- 四个引擎分别保存完整 vhost，验证新的监听和自定义响应，提交错误指令后再修复，关闭重开后再次发请求。Caddy 与 FrankenPHP 的 HTTP 和 HTTPS 两段都验证了新增、原版丢段修复、切换上游、重复保存和清除反代。旧上游请求数停在 10，第二个停在 8。TLS 用例保持原有证书链、错误私钥、别名、链接替换和旧进程保护。

## R6 · 复现环境和检查结果

在仓库根执行。使用已有 Nginx、Apache、OpenSSL 和原版安装目录的两组二进制，各回归脚本自建临时数据根。窗口测试要逐个运行，避免开发宿主热更新。这里的系统 hosts 检查只做预览，DNS 检查不安装 Helper。未改防火墙、系统解析、用户站点或默认 80、443。原版出厂配置的默认端口另有[上轮实测](../hosts-nginx-include/README.md)。Windows、Linux 未运行。

```sh
D="$(mktemp -d)"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export FLYENV_POC_HOME="$D/home"
APPS="$HOME/Library/PhpWebStudy/app"
export FLYENV_TEST_HTTPD=/opt/homebrew/bin/httpd FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx
export FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl
export FLYENV_TEST_FPM="$APPS/static-php-8.4.23/sbin/php-fpm"
export FLYENV_TEST_FPM_2="$APPS/static-php-8.3.32/sbin/php-fpm"
export FLYENV_TEST_SITE_FPM_BINS="$FLYENV_TEST_FPM:$FLYENV_TEST_FPM_2"
export FLYENV_TEST_CADDY_BINS="$APPS/static-caddy-2.9.1/caddy:$APPS/static-caddy-2.11.2/caddy"
export FLYENV_TEST_FRANKENPHP_BINS="$APPS/frankenphp/1.10.1/frankenphp:$APPS/frankenphp/1.12.2/frankenphp"
export FLYENV_ORIGINAL_VHOSTS="$D/reference.json"
../FlyEnv/node_modules/.bin/tsx --tsconfig ../FlyEnv/tsconfig.json tests/parity/verify-original-site-vhosts.mjs ../FlyEnv "$FLYENV_ORIGINAL_VHOSTS"
cargo test --locked --offline -p flyenv-hosts --lib -- --include-ignored --test-threads=1 --nocapture
cargo test --locked --offline -p flyenv-apache -p flyenv-caddy --lib -- --test-threads=1
cargo test --locked --offline -p flyenv-nginx --lib --test factory -- --test-threads=1
cargo test --locked --offline -p flyenv-application --lib composition::mcp::sites
cargo test --locked --offline -p flyenv-application --lib composition::mkcert
cargo test --locked --offline -p flyenv-application --test host_sites -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline -p flyenv-application --test caddy_sites_tls -- --include-ignored --nocapture --test-threads=1
cargo clippy --locked --offline -p flyenv-hosts -p flyenv-apache -p flyenv-caddy --no-deps --lib --tests -- -D warnings
cargo clippy --locked --offline -p flyenv-application --no-deps --lib --test host_sites -- -D warnings
python3 -B scripts/check-architecture.py
python3 -B scripts/check-architecture.py --self-test
python3 -B scripts/check-architecture.py --runtime
python3 -B scripts/check-wire.py --self-test
ohmyrust doctor --json
ohmyrust audit --cwd "$PWD" --json
ohmyrust deps --cwd "$PWD" --json
nsh check
../FlyEnv/node_modules/.bin/tsc --noEmit -p tsconfig.json
node --experimental-transform-types tests/architecture/site-state.mjs
```

原版 8 份模板、12 份生成结果与 4 份增量结果通过。Hosts 86 项、Apache 6 项、Caddy 11 项、Nginx 与 factory 18 项、MCP 站点 7 项及 MkCert 1 项通过。未运行单独标记为在线发行包测试的下载。两组 Clippy、架构及其反例和运行时注册检查、TypeScript、NSH、状态脚本和协议检查通过。协议匹配 82 个 DTO 或枚举、634 个模块方法，没有新增桥接字段。ohmyrust doctor 无阻塞，audit 无错误、231 条警告，deps 记录 32 组重复版本。未加依赖。改动的 11 个 Rust 文件直接通过 `rustfmt --edition 2024 --config skip_children=true --check`，另一个 composition.rs 逐行对比起点，仅余相同的 6 处既有格式差异。

```sh
for suite in FirstSite SiteRows SiteToolbar SiteEngines SiteEditor SiteDns
do
  nsh test "tests/ui/$suite.test.tsx" --target macos
done
python3 -B tests/ui/verify-site-operations.py stopped --screenshots-dir "$D/light"
python3 -B tests/ui/verify-site-operations.py stopped --zh-dark --screenshots-dir "$D/dark"
for lang in light dark
do
  python3 -B tests/parity/verify-original-renderer.py --views apache-hosts --apache-host-fixture "$D/$lang/rows.json" --screenshots-dir "$D/original-$lang"
done
for op in retry quick park
do
  python3 -B tests/ui/verify-site-operations.py "$op" --screenshots-dir "$D/$op"
done
python3 -B tests/ui/verify-first-web-site.py --nginx "$FLYENV_TEST_NGINX" --fpm "$FLYENV_TEST_FPM"
python3 -B tests/ui/verify-first-web-site.py --httpd "$FLYENV_TEST_HTTPD"
C="$APPS/static-caddy-2.9.1/caddy"
F="$APPS/frankenphp/1.10.1/frankenphp"
python3 -B tests/ui/verify-caddy-first-site.py --caddy "$C"
python3 -B tests/ui/verify-caddy-first-site.py --caddy "$C" --conflict
python3 -B tests/ui/verify-host-sites.py --nginx "$FLYENV_TEST_NGINX" --httpd "$FLYENV_TEST_HTTPD" --openssl "$FLYENV_TEST_OPENSSL" --generate-certificate --screenshots-dir "$D/web"
python3 -B tests/ui/verify-host-sites.py --legacy-nginx ../FlyEnv --nginx "$FLYENV_TEST_NGINX" --openssl "$FLYENV_TEST_OPENSSL" --generate-certificate --screenshots-dir "$D/legacy"
python3 -B tests/ui/verify-caddy-sites.py --caddy "$C" --frankenphp "$F" --screenshots-dir "$D/caddy"
python3 -B tests/ui/verify-site-vhosts.py --installed "$FLYENV_TEST_NGINX" "$C" "$FLYENV_TEST_HTTPD" "$F" --screenshots-dir "$D/vhost"
JAVA_HOME="$(/usr/libexec/java_home)" python3 -B tests/ui/verify-tomcat-sites.py --distribution /path/to/apache-tomcat-10.1.63 --web-change --screenshots-dir "$D/tomcat"
python3 -B tests/ui/verify-site-dns.py --screenshot "$D/site-dns.png"
python3 -B tests/ui/verify-system-hosts.py
```

原生测试六个文件共 12 项通过。Nginx 旧主配置专测使用原有监听 63175，受管 include 仅一处，旧通配符和默认副本保留。HTTP 63169、63170 和证书校验的 HTTPS 63171 均有响应。Caddy 2.9.1 与 FrankenPHP 1.10.1 的站点窗口实测使用 60701、60702。Caddy 冲突后刷新并重开，其错误链接保持不可用，FrankenPHP 仍可访问。两边退出后回收。

### FrankenPHP 1.12.2 的间歇早退

该版本在本机有[既有早退记录](../../../modules/frankenphp-service.md)。本次保留两版 Caddy、两版 FrankenPHP 和两个 PHP-FPM 的原始测试组合，无自动重试、跳过失败或替换二进制。前期回归曾通过。冻结实现后，单跑冲突场景一次在换代后失败，接着两次 `host_sites` 均为 8 过、1 失败，失败项均为同一组 1.12.2。两次失败均在撤回后的下一次同值保存。另一次独立 TLS 用例在初始启动时失败。进程退出 139，macOS 的 `EXC_BAD_ACCESS / SIGSEGV` 报告和本地 Mach-O UUID 指向同一份 1.12.2。仅见重发信号的调用栈，未由此判定崩溃原因。

| 触发 | 退出 PID | 故障线程 | 返回结果 |
| --- | --- | --- | --- |
| 冲突后手动换代再撤回 | 45203 | php-9 | 报错并恢复进程 45207 |
| 完整回归第一次 | 47624 | php-6 | 报错并恢复进程 47627 |
| TLS 初始启动 | 53304 | php-f | 启动失败，无旧实例 |
| 完整回归第二次 | 55100 | php-c | 报错并恢复进程 55104 |

原样复跑 TLS 通过，耗时 14.02 秒。其他窗口结束后单独运行双版本冲突用例通过，耗时 37.68 秒。四引擎计数专项通过，耗时 38.05 秒。最后串行执行同一份 `host_sites` 的全部 9 项，9 项通过、无忽略，耗时 265.91 秒。双版本冲突、完整配置修复、删除及批量生成的进程计数均再次通过。下列过滤命令只缩小测试项，双版本用例仍遍历两套实际二进制。通过不表示已修复该版本的间歇退出。

```sh
cargo test --locked --offline -p flyenv-application --test host_sites caddy_and_frankenphp_serve_their_registered_sites -- --ignored --nocapture --test-threads=1
cargo test --locked --offline -p flyenv-application --test host_sites registrations_restart_running_servers -- --ignored --nocapture --test-threads=1
```

### 验收范围

本轮 DELTA 为 Nginx、Apache 和 Caddy 家族的 HTTP、HTTPS 共四项。自动签发、CA 查询、系统 hosts 预览、受控写入、分域 DNS 五项继续沿用原有双向证据。共享页面和模块的实装摘要重新核对。复验触及站点保存与错误交接，不改 CA 信任、系统文件写入或 Helper 的安装及授权。现有 21 条专项更新首站和服务联动两条，其他专项按对应前审、历史证据及实际差异复核。目标门禁命令为 `python3 -B scripts/check-migration.py --target module.hosts --self-test`。全仓检查在本轮改动前已因其他目标 `module.apache/apache.foreground-service` 的后审摘要过期停止。

开始时的 109 个已跟踪改动与 2 个未跟踪路径单独保留，包含站点页面的加载状态及其他工作包。交付前按起点差异逐文件复核。实窗和门禁针对当前工作区。既有改动涉及 `src/components/Conf/index.tsx`、`src/components/UI/Buttons.tsx`、`src/modules/Hosts/{Module,Page}.tsx` 和 `src/modules/Tomcat/Sites.tsx`。另用 `git archive` 提取该提交的前端源码和插件，使用本地 NSH 生成类型，TypeScript 检查与站点状态脚本通过。未代表其他模块或发行包验收。

## 验收标记

core.entry H04-first-site 322b634cd34c976ad3e17aaa7fd955c06232976c R1、R4 从站点页添加首站，Nginx 配合 PHP-FPM 8.4.23、Apache 静态站均返回 200。另验已有站点及全停的单引擎与多引擎列表，正文首行保持在 136 pt。

core.scope H04-web-consumers 322b634cd34c976ad3e17aaa7fd955c06232976c R2–R5 四个受管进程同开时，新增、改别名、只改备注和同值保存每个服务各启动一次。另用真实 Tomcat 验证 Web 新增、备注和删除后的 JSP，取消时 PID 不变。

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.forward 322b634cd34c976ad3e17aaa7fd955c06232976c R1、R3 仅登记 Nginx 端口，提交新增、别名、备注、同值保存后均产生一个新 Nginx 进程。静态主域、别名和子站响应可读，原成功提示条及其 36 pt 高度消失。

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.reverse 322b634cd34c976ad3e17aaa7fd955c06232976c R1、R3–R4 未启动时普通编辑和删除没有触发冷启动。旧修订删除没有改变任何服务。真实失败仍有可重试入口，重试成功后不转为启动指导。

PARITY module.hosts hosts.apache-sites hosts.apache-sites.forward 322b634cd34c976ad3e17aaa7fd955c06232976c R3 初次登记没有 Apache 端口的站点后，Apache 为 45589。只改备注后从 45646 变为 45923，删除末站后为 46439。首站单独启动的 Apache 实际响应 200。

PARITY module.hosts hosts.apache-sites hosts.apache-sites.reverse 322b634cd34c976ad3e17aaa7fd955c06232976c R3 四项服务全停时保存与删除均没有新进程。已运行时重复应用没有额外重启同配置 Apache。原有错证书、端口冲突及恢复断言保留。

PARITY module.hosts hosts.caddy-family-http hosts.caddy-family-http.forward 322b634cd34c976ad3e17aaa7fd955c06232976c R3 未给当前站点分配 Caddy 或 FrankenPHP 端口时，四次登记仍分别产生各一个新进程。手动停止 FrankenPHP 后，删除和一次创建三个站点都只重启其余三个服务。

PARITY module.hosts hosts.caddy-family-http hosts.caddy-family-http.reverse 322b634cd34c976ad3e17aaa7fd955c06232976c R5 Caddy 端口冲突时重复提交再撤回，原两个进程均留存。下一次正常同值保存两者均重启。中途重开 FrankenPHP 再撤回时只有替代进程重新加载。

PARITY module.hosts hosts.caddy-family-https hosts.caddy-family-https.forward 322b634cd34c976ad3e17aaa7fd955c06232976c R5–R6 两个引擎在完整配置修复与普通编辑后，HTTP 和 HTTPS 各自访问反代。切换上游后原计数停在 10，清空后新计数停在 8。

PARITY module.hosts hosts.caddy-family-https hosts.caddy-family-https.reverse 322b634cd34c976ad3e17aaa7fd955c06232976c R5–R6 私钥不符、别名覆盖不足与替换链接仍按真实错误返回。恢复后继续校验证书和请求，手工应用没有扩大同配置重启条件。
