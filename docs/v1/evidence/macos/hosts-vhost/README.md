# 四种站点配置的实测与复现

2026-12-27，macOS 15.0.1 arm64，Rust 1.100.1，NSH 0.8.1。本页只记录站点 vhost 增量。入口和约束见[实现记录](../../../modules/module.hosts-vhost.md)。其余 5 个行为和 16 条专项断言沿用[主界面工作包](../hosts-main/README.md)、[系统记录](../hosts-main/network.md)和[原生面板](../hosts-main/panels.md)。本次 4 个行为的 8 条正反向实测及 5 条专项断言在[核对表](checks.md)。

- 原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 增量起点 `98beb1cd7fd5fdffeb1e383da76070e2bd1dcbfb`。交付代码 `39f92ae6194d9e537a5e11662b99d88fcb1d6c61`，`d3f6bf4b` 加上游计数输出与按端口对测试，`9eee6cd816ded9fbf6f2a2483bb90d5676318672` 直接读取原版缺段样本并检查重启结果。后两次提交只改测试。审查依据为实际工作区，起点已有的公共加载状态等改动仍由用户保留。
- 使用隔离目录、临时回环端口和临时证书。所有请求由原测试客户端指定地址和信任根。此次无需安装 Helper，未改系统 hosts、分域规则或系统证书信任。未启动原版客户端的服务。下列命令从仓库根运行，原版依赖已安装于相邻仓库。先确保已有对应的受信本机可执行文件。

```sh
V="$(mktemp -d)"
export PATH="$HOME/.cargo/bin:$PATH"
APPS="$HOME/Library/PhpWebStudy/app"
export FLYENV_POC_HOME="$(mktemp -d)" FLYENV_ORIGINAL_VHOSTS="$V/reference.json"
export FLYENV_TEST_HTTPD=/opt/homebrew/bin/httpd FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx
export FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl
export FLYENV_TEST_FPM="$APPS/static-php-8.4.23/sbin/php-fpm"
export FLYENV_TEST_FPM_2="$APPS/static-php-8.3.32/sbin/php-fpm"
export FLYENV_TEST_SITE_FPM_BINS="$FLYENV_TEST_FPM:$FLYENV_TEST_FPM_2"
export FLYENV_TEST_CADDY_BINS="$APPS/static-caddy-2.11.2/caddy:$APPS/static-caddy-2.9.1/caddy"
export FLYENV_TEST_FRANKENPHP_BINS="$APPS/frankenphp/1.12.2/frankenphp:$APPS/frankenphp/1.10.1/frankenphp"
```

## V01 · 固定原版

```sh
../FlyEnv/node_modules/.bin/tsx --tsconfig ../FlyEnv/tsconfig.json tests/parity/verify-original-site-vhosts.mjs ../FlyEnv "$V/reference.json"
shasum -a 256 "$V/reference.json"
cargo test --locked --offline -p flyenv-hosts --lib -- --include-ignored --test-threads=1 --nocapture
```

脚本直接载入固定提交四个 `Host.ts`，依次执行各自的 make 和 update，在临时目录读取结果并仅将随机根替换为 `/ORIGINAL`。输出 SHA-256 为 `0179ba58af931d763609d2bbd83d5cfa41a1367a90da237cf9e1478579182edc`。独立比对 8 份模板和 12 份初始文档，全字节一致。覆盖 HTTP 静态、带 /api 的 PHP 8.4 双协议、旧行缺 FrankenPHP 端口时继承 Caddy。随后保留自定义注释并改域名、别名、目录、端口及 PHP 版本。Nginx 和 Apache 更新结果仍逐字节一致。

| 引擎 | 原版新建 /api 行 | 原版普通编辑后 | 新版普通编辑和旧文修复后 |
| --- | --- | --- | --- |
| Caddy | 24、59 | 24 | HTTP、HTTPS 各一次 |
| FrankenPHP | 27、65 | 27 | HTTP、HTTPS 各一次 |

两份原版更新样本的 HTTPS 主机仍然存在。对这两份文档仅在比较其余行时剥离受管代理和空行，其他内容相同。`compare_all_documents_with_the_pinned_generators` 还将原版缺块文档直接传入新版更新，验证每个协议头、每段唯一的代理内容及再次保存的字节稳定性。

## V02 · 真实 Web 服务与请求

```sh
cargo test --locked --offline -p flyenv-application --test host_sites complete_documents_drive -- --ignored --test-threads=1 --nocapture
(
  export FLYENV_TEST_CADDY_BINS="$APPS/static-caddy-2.9.1/caddy:$APPS/static-caddy-2.11.2/caddy"
  export FLYENV_TEST_FRANKENPHP_BINS="$APPS/frankenphp/1.10.1/frankenphp:$APPS/frankenphp/1.12.2/frankenphp"
  cargo test --locked --offline -p flyenv-application --test host_sites -- --include-ignored --test-threads=1 --nocapture
  cargo test --locked --offline -p flyenv-application --test caddy_sites_tls -- --include-ignored --test-threads=1 --nocapture
)
```

Nginx 1.27.5，Apache 2.4.72，Caddy 2.11.2 和 2.9.1，FrankenPHP 1.12.2 和 1.10.1，PHP-FPM 8.4.23 和 8.3.32，OpenSSL 4.1.1。`complete_documents_drive_four_owners_and_both_proxy_schemes` 从 `AppContext` 扫描、选择、保存和启动真实引擎。四台服务分别使用隔离端口。按 `alias.test` 的 Host 和 TLS SNI 实际请求两个上游。每步都查实际应用结果。

| 操作 | Caddy HTTP | Caddy HTTPS | FrankenPHP HTTP | FrankenPHP HTTPS |
| --- | --- | --- | --- | --- |
| 新建，/api | first | first | first | first |
| 依次手工删除各自 HTTPS 托管块并重新请求 | first | 404 | first | 404 |
| 普通编辑主域，/api 不变 | first | first | first | first |
| 换上游并再保存一次 | second | second | second | second |
| 移除全部规则 | 404 | 404 | 404 | 404 |
| 清空后访问 / | initial | initial | initial | initial |
| 改监听、关闭、重建 AppContext 及服务，再查 /api | 404 | 404 | 404 | 404 |

两次单独的上游计数都停在相同数值。换上游后第一个保持 10 次，清空后第二个保持 8 次，直到完成清空反例都没有再增长。使用 1.12.2 和 2.11.2 的补验 1/1 通过，用时 81.23 秒。改用 1.10.1 和 2.9.1 优先，完整站点套件 6/6 通过，用时 184.76 秒。独立双版本 TLS 用例 1/1 通过，用时 14.67 秒。

再将 Nginx 的根位置设为反代，两个协议均取到 first，恢复后取到 initial。用四个引擎各自的语法更改监听并增加 `/hand`，HTTP 和 HTTPS 分别返回 nginx、apache、caddy、frankenphp。逐一保存无效指令，文件已写入且重开内容一致，服务回报 `applyError`，修正后重新请求成功。关闭所有者，重新打开数据目录、扫描并启动，四份改动仍有效。

其余 5 个站点集成用例覆盖共享根和相邻站、监听冲突、证书别名轮换、两个 FPM 版本、真实日志及两个 Laravel 重写预设。独立 `caddy_sites_tls` 对两对版本验证私有 CA、用户证书、别名校验、链接目录拒绝、复原、共享端口中单站停用 TLS。失败记录见 V09。

## V03 · 文件和登记

V01 的库测试共 84 项通过，含固定原版及原先需单独启用的测试。核对同域不同端口、同 ID 改名、文件版本过期、外部替换、缺失及符号链接、SSL 开关重建、Caddy 单独缺失、兄弟文件写入失败回滚、未实体化登记与后改模板隔离。仅大小写不同的 ID 不共享配置。冲突仍可回到登记页编辑。短片段、单行模板、原始文档分别验证，无须手写授权的备份导入不能执行外来整份配置。旧登记缺失 Apache 文件时仍禁用 .htaccess 与链接跟随。

## V04 · 代理边界和反例

两种引擎逐一验证单 HTTP、先无代理再新增、同一协议有多条路径、修改路径及目标、从三条减到一条、显式空数组。表单删除最后一条规则和请求实测都发送 `reverseProxy: []`。旧客户端省略该字段时，登记合并保留原值。单元测试直接传入 `None` 只验证内部替换器的空规则分支。缺 HTTP 和缺 HTTPS 分开补回。两个标记块内容不同时分别更新。只剩单边标记时不跨段拼接或删除。普通保存保留手写代理、含旧域名的注释、嵌套 root、其他独立站点与片段。无明确托管依据的手写文档不因代理未变的普通编辑被插入规则。文件编辑器保存整份文档不自动修补代理，修补发生在站点表单更新时。

## V05 · 同数据窗口与文件定位

```sh
python3 -B tests/ui/verify-site-vhosts.py --screenshots-dir "$V/final" --installed "$FLYENV_TEST_NGINX" "$FLYENV_TEST_HTTPD" "${FLYENV_TEST_CADDY_BINS%%:*}" "${FLYENV_TEST_FRANKENPHP_BINS%%:*}" --finder
python3 -B tests/parity/verify-original-renderer.py --views apache-hosts --apache-host-fixture "$V/final/en-rows.json" --screenshots-dir "$V/oe-final"
python3 -B tests/parity/verify-original-renderer.py --views apache-hosts --apache-host-fixture "$V/final/zh-CN-rows.json" --screenshots-dir "$V/oz-final"
```

新版从真实 `App.tsx` 行菜单打开，两个会话端口 64772、64833。原版使用 `Host/Index.vue`、`Host/aside.vue`、`Host/Vhost.vue` 和真实 Monaco，将文件与宿主操作适配到同一次新窗口保存的[英文样本](en-rows.json)和[中文样本](zh-CN-rows.json)。登记 ID 101，demo.test 和 www.demo.test，端口依次 59101 至 59104。每一对均为相同文本、窗口、语言、主题、滚动起点及倍率。截图保留原始完整窗口。原版仅加载目标模块，遮罩后可见的其他侧栏项目由新宿主单独提供。

| 引擎 | 英文浅色 1200 × 800 | 中文深色 800 × 800 |
| --- | --- | --- |
| Nginx | [原版](original-vhost-en-nginx.png) · [新版](native-vhost-en-nginx.png) | [原版](original-vhost-zh-nginx.png) · [新版](native-vhost-zh-nginx.png) |
| Apache | [原版](original-vhost-en-apache.png) · [新版](native-vhost-en-apache.png) | [原版](original-vhost-zh-apache.png) · [新版](native-vhost-zh-apache.png) |
| Caddy | [原版](original-vhost-en-caddy.png) · [新版](native-vhost-en-caddy.png) | [原版](original-vhost-zh-caddy.png) · [新版](native-vhost-zh-caddy.png) |
| FrankenPHP | [原版](original-vhost-en-frankenphp.png) · [新版](native-vhost-en-frankenphp.png) | [原版](original-vhost-zh-frankenphp.png) · [新版](native-vhost-zh-frankenphp.png) |

2 倍图。两边抽屉分别从 x=300、200 开始，宽度 900、600 pt，顶栏 55，编辑区 y=55 高 685，底栏 y=740 高 60。定位按钮距左 20，尺寸 52 × 32，保存按钮与其压合 1 pt。标题为 Vhost Config File 或 Vhost配置文件。正文起点距抽屉左边约 75 pt。原生行号略偏左，折叠箭头常显，链接下划线、概览明暗、滚动条显示时机及字形与 Monaco 有差别。

两组各 4 项都对照磁盘全文、按按钮或 Cmd+S 保存、重开读回、Escape 关闭，关闭后快捷键不再写入。各语言另外查未改内容保存、长行、追加 320 行后的概览跳转和查找第 319 行。英文窗口实点遮罩不关闭，4 次 Finder 检查精确选中对应引擎的 101.conf。原登记文件保持原字节。未显示导入、导出、刷新或重置按钮。

## V06 · 正式页面应用与恢复

```sh
python3 -B tests/ui/verify-host-sites.py --nginx "$FLYENV_TEST_NGINX" --httpd "$FLYENV_TEST_HTTPD" --openssl "$FLYENV_TEST_OPENSSL" --generate-certificate --screenshots-dir "$V/web"
python3 -B tests/ui/verify-caddy-sites.py --caddy /opt/homebrew/bin/caddy --frankenphp "$APPS/frankenphp/1.12.2/frankenphp" --screenshots-dir "$V/http"
python3 -B tests/ui/verify-caddy-sites.py --caddy /opt/homebrew/bin/caddy --frankenphp "$APPS/frankenphp/1.12.2/frankenphp" --screenshots-dir "$V/https" --https
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$V/main"
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$V/menu" --menus --zh-dark
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$V/recover" --messages
```

- Nginx 和 Apache 分别保存完整文件中的 `index custom.html` 和 `DirectoryIndex custom.html`。TLS 站点先后返回 only this site，另一个同根站点仍返回原首页。先取消删除再确认，保留根目录和证书，删除对应 ID 的文档。正常退出后监听回收。
- 正式窗口另用 Homebrew Caddy 2.8.4 与 FrankenPHP 1.12.2，单独运行 HTTP 和 HTTPS。保存完整文件中的 `encode gzip`，按 chosen.test 请求并实际校验 gzip 响应、解压结果和 HTTPS 私有证书。再让 Caddy 与保留端口冲突，刷新及重开后该链接仍禁用，FrankenPHP 仍可访问。验证会话分别为 62934 和 63022，另两种引擎的会话为 64640。
- 真实列表、筛选、右键、工具栏、窄窗和 Tomcat 切换通过。中文深色菜单核对四种引擎、六种模板入口和四个语言标签。另测外改导致的过期保存、单一错误提示、手动及自动消失、模板打开失败重试。模板落盘、只影响新生成与回读另见 V03。

## V07 · 旧数据、导入及导出

```sh
cargo test --locked --offline -p flyenv-application --lib legacy_site_backup -- --test-threads=1
python3 -B tests/parity/legacy-sites/run.py --original ../FlyEnv
python3 -B tests/ui/verify-legacy-site-import.py --original ../FlyEnv --screenshots-dir "$V/legacy"
```

应用层 6 项通过，另 1 项需要原版备份样本，通过第二条单独执行并通过。固定原版读写与渲染器实际处理缺文件、空文件、明文、Base64 分片、损坏内容、大小边界、编号类型、Unicode 和同名附件。旧附件和当前完整文档分别保留，按 ID 读回，重导不覆盖现有附件。已有未登记的同 ID 文件在预览前及确认前都不被接管。AppKit 文件面板取消、确定并重开 800 × 640，ID 51 导出 hosts-custom.json 和 restore.test.nginx.conf，重启后核实导入登记。

## V08 · 公共契约与回归

```sh
cargo fmt -p flyenv-hosts -p flyenv-apache --check
cargo clippy --locked --offline -p flyenv-hosts -p flyenv-apache --all-targets -- -D warnings
cargo clippy --locked --offline -p flyenv-application --no-deps --lib --test host_sites -- -D warnings
python3 -B scripts/check-architecture.py
python3 -B scripts/check-architecture.py --self-test
python3 -B scripts/check-architecture.py --runtime
python3 -B scripts/check-wire.py --self-test
ohmyrust doctor --json
ohmyrust audit --cwd "$PWD" --json
ohmyrust deps --cwd "$PWD" --json
nsh check
python3 -B scripts/check-migration.py --probe module.hosts --output docs/v1/evidence/macos/module.hosts-probes.json --include config --include logs --include tasks --include messages --include batch --include dependency --only ConfigActionsReview --only ConfigScrollbar --only LogReader
nsh test tests/Gate0.test.tsx --target macos
for suite in EditorCommands ConfigurationOverview SiteEditor SiteRows SiteToolbar SiteEngines SiteAdmin SiteNetwork SiteDns FirstSite Appearance
do
  nsh test "tests/ui/$suite.test.tsx" --target macos
done
```

上列检查通过。未新增跨桥字段或方法，原样本从 `hosts.ext` 路由读写全文。匹配 82 个 DTO 或枚举与 634 个方法，异常夹具均按预期拒绝。ohmyrust 扫描 1003 个文件，0 错误，231 警告。deps 通过，现有锁文件含 32 个重复版本的依赖。三项[公共探针](../module.hosts-probes.json)单独复核普通配置、滚动条和逐行日志。`Gate0`、编辑命令、概览、站点、首站、网络、语言和外观共 12 个套件，覆盖未启用定制底栏时的共享控件。

## V09 · 失败、复测触发与边界

- 初版 Apache 启动后日志写出了字面量 combined，日志断言失败。补入原版命名格式及所需的已安装模块后，真实请求与日志都通过。PHP 扫描来自显式目录时，原缓存读取路径没有取得数字版本。改为在已有验证缓存按可执行文件精确匹配，重跑两个 FPM 版本和四份文档中的版本断言通过。未因导出或生成执行登记文件指定的程序。
- 初版冲突处理让仅大小写相异的旧登记无法编辑。恢复登记编辑，保留文件归属隔离后重跑旧重写冲突和新文档冲突测试。独立复核还促成旧档与新文分开保存、旧模板与未实体化登记隔离、手写代理与嵌套块保留等修正。最后一次补测直接用原版更新样本修复缺段并检查重启后已清空的代理。V01、V02 记录最新结果。
- 当验证器把开发宿主按打包应用处理、按不可点击的抽屉节点模拟遮罩时，检查没有成立。改为限定本次开发宿主身份，原生点击遮罩并核对 Finder 路径。主界面错误恢复及 Web 入口各有一次检测到 `rebuilt App.tsx`，作废后串行通过。Gate0 和 EditorCommands 首次使用被占用的默认目录，改用新 `FLYENV_POC_HOME` 后通过。未关闭用户正在运行的宿主。
- 1.12.2 存在间歇进程早退。四引擎用例出现 139，测试中的上一次配置恢复为 PID 48695。另一次 PID 73656 恢复。TLS 切换时一次退出 134，恢复时退出 139，另一次退出 139 后恢复为 PID 70516。macOS 报告 `frankenphp-2026-12-27-131243.ips`、`133640.ips`、`133829.ips`、`134101.ips` 可按本机时间定位，异常信号包括 SIGSEGV 和 SIGABRT。原有[无站点早退记录](../franken-native/no-sites.txt)与[服务记录](../../../modules/frankenphp-service.md)也记录了 139。这里只能确认退出现象，未确定根因。
- 为区分配置与进程退出，分别单跑 1.12.2 的四引擎用例，再把两对二进制的顺序反转检查 TLS 和站点套件。两种版本均取得真实响应和持久化证据。未增设生产自动重试、放宽进程检查或调整默认线程数。不能据此宣称 1.12.2 稳定性问题已解决。
- 站点与 Apache 格式及目标 Clippy 已通过。`cargo fmt --all --check` 在应用其他行及文件仍有差异。连依赖的 Clippy 在 `flyenv-tools`、`flyenv-llama-cpp` 等处停止，`--no-deps` 扩及全部 wire 用例时仍有 `wire/ai_cli.rs:255`。工作区默认迁移检查在 `module.apache/apache.foreground-service` 的摘要失效处停止。没有重签其他目标。此次未验 Windows、Linux、其他架构、发行签名或公证。

```sh
python3 -B scripts/check-migration.py --target module.hosts --self-test
```
