# 站点主界面、配置和常驻帮助程序验收

[系统 hosts、分域 DNS 与同名 Helper 实测](network.md) · [原生面板与 Finder](panels.md) · [操作、异常和联动](workflows.md) · [验收检查](checks.md) · [双向实测](behaviors.md)

2026-12-27，macOS 15.0.1 arm64，2×。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。主列表修订起点 `815f8b58`。首批实现为 `f49eeb97`、`de65d2a3`、`e30b4e2f`。本页配合[工作包](../../../modules/module.hosts-main.md)、[独立前审](../../../reviews/module.hosts-main-pre.md)、[添加和编辑对照](../hosts-editor/README.md)及[较早的系统写入实测](../hosts-v51/README.md)阅读。

## 对照方法

原版运行固定提交的 Host/Index.vue 和 ListTable.vue。Electron 夹具以相同登记填充原版 store，隔离写操作、其他页面和外围侧栏。左侧留空，比较范围为站点内容区。新版使用正常 App.tsx、侧栏和独立临时根。两行均是 PHP 项目的静态站点，未开启 hosts，无已安装引擎状态，未指定 PHP 或备注。第一行 `second.test:64320`，第二行 `renamed.test:64321` 开启 HTTPS。两次临时路径不同。忽略临时根前缀后，两套窗口和原版夹具的登记逐项相等。

| 状态 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| 列表 | [原版](original-en-list.png) · [新版](native-en-list.png) | [原版](original-zh-list.png) · [新版](native-zh-list.png) |
| 行操作 | [原版](original-en-actions.png) · [新版](native-en-actions.png) | [原版](original-zh-actions.png) · [新版](native-zh-actions.png) |
| 更多 | [原版](original-en-more.png) · [新版](native-en-more.png) | [原版](original-zh-more.png) · [新版](native-zh-more.png) |
| 筛选 | [原版](original-en-filtered.png) · [新版](native-en-filtered.png) | [原版](original-zh-filtered.png) · [新版](native-zh-filtered.png) |
| 800 × 800 | [原版](original-en-narrow.png) · [新版](native-en-narrow.png) | [原版](original-zh-narrow.png) · [新版](native-zh-narrow.png) |

默认 1200 × 800，实际图像为 2400 × 1600。窄窗为 1600 × 1600。窗口在后台运行，窗口服务器不可见时由 AppKit 进程内绘制。主界面证据来自独立运行的 m28、m29，菜单更新使用 m138、m139。记录了真实滚动、焦点、悬停和点击。左侧栏、操作行局部悬停、字体栅格化、阴影和弹出层箭头有平台差异。原版的操作菜单截图没有物理鼠标留在按钮上，新版悬停后仍显示行底色、快改提示和橙色图标。新增 DNS 按钮依用户指示保留。已有刷新保留在右侧，按用户最终决定，[旧格式、混合及普通登记](workflows.md)的更多菜单均为原版六项，应用失败才显示重试。此组证据不涵盖系统授权弹窗、输入法或 Finder。

| ID | 前提、动作和可复核结果 |
| --- | --- |
| MAIN01 | 两个窗口中工具栏依次为项目、添加和更多、打开 hosts、启用、DNS、刷新。关闭写入时 IPv6 不显示。卡片表头内搜索，列宽 120、100，两个站点行起点相差 55 pt。未打开链接弹层时逐引擎端口按钮不存在。 |
| MAIN02 | 点击行菜单展开链接再关闭。筛选 renamed 只剩 ID 101，清空后恢复 102。800 pt 仍可操作。[悬停切换](native-project.png)进入 [Tomcat](native-tomcat.png)，退出后从原生入口重开仍为 Tomcat，再切回 PHP。登记字节保持不变。 |
| MAIN03 | [排序](native-sort.png)不改关闭、切换两次置顶再关闭均不写文件。置顶 101 在关闭前已[预览首行](native-sticky.png)，关闭后读回首行仅增加 isTop，保留同一身份。Tomcat 使用真实发行版做[多级表格](tomcat-site-tree.png)折叠、恢复及置顶。 |
| MAIN04 | [模板子菜单](native-templates.png)进入 [Nginx 普通模板](native-template.png)。Cmd+S 写入 welcome.html，再恢复默认并保存，文件字节恢复原值。模板快照只在新增时取得。 |
| MAIN05 | [旧服务状态](native-dns.png)显示需更新。手工 hosts 入口点击安装后在应用确认框取消，仍无写入按钮。此时没有修改系统服务。 |
| MAIN06 | 私有根两条同名站点分别以正整数、字符串为 ID。站点菜单进入定时任务，新增未启用任务默认使用各自根，过滤、全部、返回均保留身份，原站点文件不变。未向系统调度器发布。 |

复现时先停下对仓库的写入及其他构建。验证脚本拒绝窗口热重载。m22 和 m24 在操作通过后发现了后台重建，未作为通过证据。主窗口重新分离运行，加入了悬停项目及菜单最小宽度的回归。主界面截图取得后，另将编辑抽屉保存中的 14 pt 旋转图标改为站点共用实现，解除对工作区未提交 Glyph 属性的依赖。此改动不参与本组截图的可见状态。类型检查另在独立暂存快照执行，四个有重叠的用户改动仍在工作区。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
D=$(mktemp -d)
python3 tests/ui/verify-site-main.py --screenshots-dir "$D/en"
python3 tests/ui/verify-site-main.py --screenshots-dir "$D/zh" --zh-dark
python3 tests/parity/verify-original-renderer.py --views apache-hosts --apache-host-fixture "$D/en/rows.json" --screenshots-dir "$D/original"
python3 tests/ui/verify-site-cron.py
python3 tests/ui/verify-site-dns.py
python3 tests/ui/verify-system-hosts.py
python3 tests/ui/verify-legacy-site.py --fpm /opt/homebrew/opt/php/sbin/php-fpm
```

## 引擎、附件和数据

| ID | 实际验证 |
| --- | --- |
| WEB01 | AppKit 新增同一私有目录的两个站点，Nginx HTTP 50817、50818，验证证书的 HTTPS 50819，Apache HTTP 50820 和 HTTPS 50821。验证编辑、移除、退出回收。通过[行菜单](host-active-menu.png)分别修改 [Nginx](host-vhost-nginx.png) 与 [Apache](host-vhost-apache.png) 的索引，真实请求检查生效。定位 [Nginx 访问](host-nginx-logs.png) 和 [Apache 访问](host-apache-logs.png)日志，按站点 ID 读回。 |
| WEB02 | 真实站点入口 [Caddy](host-vhost-caddy.png) 及 [FrankenPHP](host-vhost-frankenphp.png) 在 53888、53889 返回 HTTP，在 51814、51815 通过 HTTPS。修改压缩配置后实测响应。制造端口冲突，刷新和重开后有冲突的链接禁用，另一引擎仍响应。首站另测 Caddy 2.8.4，首次保存启动并取得 HTTP 200。端口被占时保留登记，随后编辑不自动启动。 |
| WEB03 | 独立 `host_sites` 五项全部通过。两个 PHP-FPM 版本、同根多站、双引擎 FastCGI、反代、重写、手工和自动证书、冲突与回收均有真实 HTTP 断言。另以两套 Caddy 和 FrankenPHP 执行 `caddy_sites_tls`，验证私有证书与指定证书。 |
| WEB04 | 经应用接口查询新私有 CA，返回 untrusted。替换查询目标为指向无关文件的符号链接时拒绝且不修改目标。别名更新影响站点证书，私有 CA 和其他文件保持。未向系统钥匙串导入任何证书。 |
| DATA01 | 旧版 PHP 86 记录以 PHP 8.6.1 打开，未编辑及取消后登记字节不变。继承的 FrankenPHP 端口随 Caddy 从 53824 改到 53825，手调后独立。显式选择静态后仅清除 PHP 绑定，保留备注。 |
| DATA02 | 应用级备份测试五项通过，原版明文及加密副本另由固定原版工具生成并解码。只有原版无完整标记的备份按域名读取三类附件。原生导出对同名多端口、超限、旧同名旁件、软链接和预览后变更各有反例。带 flyenvBackupVersion 的行以 ID 快照为准。最终 UTF-8 JSON 超 5 MiB 时不会新建附件或替换已有备份。 |
| DATA03 | 真实系统 hosts 只读探针验证打开、历史登记、损坏后恢复、空清单、重开和 inode/mtime/字节不变。Rust `system_hosts_preview` 也通过固定应用路由。只读结论不折算成写入通过。 |

```sh
APPS="$HOME/Library/PhpWebStudy/app"
export FLYENV_TEST_HTTPD=/opt/homebrew/bin/httpd FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx
export FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl
export FLYENV_TEST_FPM="$APPS/static-php-8.4.23/sbin/php-fpm"
export FLYENV_TEST_FPM_2="$APPS/static-php-8.3.32/sbin/php-fpm"
export FLYENV_TEST_SITE_FPM_BINS="$FLYENV_TEST_FPM:$FLYENV_TEST_FPM_2"
export FLYENV_TEST_CADDY_BINS="$APPS/static-caddy-2.11.2/caddy:$APPS/static-caddy-2.9.1/caddy"
export FLYENV_TEST_FRANKENPHP_BINS="$APPS/frankenphp/1.12.2/frankenphp:$APPS/frankenphp/1.10.1/frankenphp"
cargo test --locked --offline -p flyenv-application --test host_sites --test caddy_sites_tls --test system_hosts_preview -- --include-ignored --test-threads=1 --nocapture
cargo test --locked --offline -p flyenv-application --lib legacy_site_backup -- --test-threads=1
python3 tests/parity/legacy-sites/run.py --original ../FlyEnv
python3 tests/ui/verify-host-sites.py --nginx "$FLYENV_TEST_NGINX" --httpd "$FLYENV_TEST_HTTPD" --openssl "$FLYENV_TEST_OPENSSL" --generate-certificate --screenshots-dir "$D/web"
python3 tests/ui/verify-caddy-sites.py --caddy /opt/homebrew/bin/caddy --frankenphp "$APPS/frankenphp/1.12.2/frankenphp" --screenshots-dir "$D/http"
python3 tests/ui/verify-caddy-sites.py --caddy /opt/homebrew/bin/caddy --frankenphp "$APPS/frankenphp/1.12.2/frankenphp" --screenshots-dir "$D/https" --https
python3 tests/ui/verify-caddy-first-site.py --caddy /opt/homebrew/bin/caddy
python3 tests/ui/verify-caddy-first-site.py --caddy /opt/homebrew/bin/caddy --conflict
```

WEB01、WEB02、DATA01 来自本轮实现中的独立开发窗口，后续样式和 Helper 修改不涉及对应的响应及文件断言。WEB03、WEB04 和 DATA03 的应用程序集成测试在 e30b4e2f 提交前后使用相同业务代码运行。没有将开发版结果当成公证发行版记录。

## 主入口的后续复测

| 状态 | 英文浅色 1440 × 800 | 中文深色 800 × 800 |
| --- | --- | --- |
| 添加 | [原版](original-en-add.png) · [新版](native-en-add.png) | [原版](original-zh-add.png) · [新版](native-zh-add.png) |
| 编辑 | [原版](original-en-edit.png) · [新版](native-en-edit.png) | [原版](original-zh-edit.png) · [新版](native-zh-edit.png) |
| 多端口与手工 SSL | [原版](original-en-ports.png) · [新版](native-en-ports.png) | [原版](original-zh-ports.png) · [新版](native-zh-ports.png) |
| 重写 | [原版](original-en-rewrite.png) · [新版](native-en-rewrite.png) | [原版](original-zh-rewrite.png) · [新版](native-zh-rewrite.png) |
| 反向代理 | [原版](original-en-proxy.png) · [新版](native-en-proxy.png) | [原版](original-zh-proxy.png) · [新版](native-zh-proxy.png) |
| 无效域名 | [新版](native-en-invalid.png) | [新版](native-zh-invalid.png) |

- MAIN07 原版选中 [en](original-en-aside.png)、[zh](original-zh-aside.png) 与新版 [en](native-en-aside.png)、[zh](native-zh-aside.png)。在相同 38 × 45 pt 图标框测量，两端主图形同为 16 × 15 pt，左上角位于框内 (7,15) pt。仅比较图形。列表组较早截图含修正前的侧栏，框内定位以本组为准。见[测量数据](icon-measurements.json)。
- MAIN08 两侧抽屉宽度 500 pt。以 Apache 的 HTTP 输入框顶边 y=55、添加代理按钮顶边 y=635 和新增路径顶边 y=696 分别对齐三处滚动位置。验证 64322、64323 和默认 /、http://127.0.0.1:3000 在各自输入区显示。修改两项代理字段再移除，关闭放弃。主域填写 http:// 后保存被阻止，第一次取消丢弃保留草稿，第二次确认关闭，登记字节保持一致。已修复滚动后端口文字与输入框错行。截图仍有 NSH 焦点描边、系统滚动条、原生字体与模态背景亮度差异。原版无新增 DNS 控件。原生使用独立 AppKit 窗口，测试未实际打开 Finder。
- MAIN09 [生成子站](native-park.png)、[折叠](native-folded.png)与 [访问](native-log.png)、[错误](native-error-log.png)日志定位。ops-logs40 在 101.log 追加 later request 后跟随，再改名 101.log.1 并重建，当前内容变为 rotated。取消清空文件保持，确认只清活动文件，旧轮转文件保持。切换错误日志核对另一文件内容及记忆值。此前冷启动访问站点页缺少已安装 Caddy 的配置入口。应用 load 查询后首次进站点即获得[入口](native-cold-ready.png)及对应[日志](native-cold-log.png)，未启动或选择服务版本。
- MAIN10 [语言选择](native-language-picker.png)覆盖 Node.js、Python 与 Go 跳转。PHP 8.4.23 与 Composer 2.8.7 使用私有目录和本机程序，创建及[交接](native-php-handoff.png)分段运行。交接核对 PHP 二进制和重写清空，再选择静态站点，先取消警告再确认。未访问外部项目服务。
- WEB05 在 bc076c88 验证 park 和导入保护。c3b78bff 复测只读发现和侧栏。03967ad8 补充删除证书和私钥后重签，原 CA 仍可验签。两套 Caddy 与 FrankenPHP 对同一端口启用多个名称后仅关闭其中一站 SSL，该站旧别名 HTTPS 失败，HTTP 与其他站 HTTPS 继续可用。
- WEB06 在 575c5cf5 补齐框架识别。三条库级反例先失败后通过，54 项库测试通过，单独的 Vision 测试复用先前实测。Nginx 与真实 PHP-FPM 验证 Laravel 自动重写、用户清空后不回填及三条同根登记。

```sh
python3 tests/ui/verify-site-main.py --drawer-width 1440 --screenshots-dir "$D/wide"
python3 tests/ui/verify-site-main.py --drawer-width 800 --zh-dark --screenshots-dir "$D/dark"
for size in wide dark; do
  python3 tests/parity/verify-original-renderer.py --views apache-hosts --apache-host-fixture "$D/$size/rows.json" --screenshots-dir "$D/original-$size"
done
```

## 首次启动、状态与错误

- WEB07 0dfe774d 的[正式证书查询](native-keychain.png)显示本次私有 CA 未受信，系统钥匙串已有其他同名证书。首次开发态用例在重载检测处失败，拆开较长步骤重跑通过。Nginx 59414 / 59415 / 59416、Apache 59417 / 59418 的 HTTP、HTTPS、编辑、日志、删除和退出均有系统断言。对查询状态分别测试缺失、同名异证、已找到和命令失败。未导入、信任或移除任何系统证书。
- NET01 03a60645 的 MCP 创建、修改和删除调用正式 HostModule。曾在未绑定且开关关闭时无条件多返回一条到站点确认的提示。修正后原有脱敏 Web 失败单独保留，网络已关闭或成功不追加提示。只读状态异常、路由冲突和待同步分别有脱敏断言。站点 7 项及 MCP 组合 26 项通过，未用 MCP 安装 Helper。
- WEB08 58ddecdb。最初 Nginx 仅能手动启动。新增首站后、访问服务页前实际请求，旧版 Rust 未监听的反例复现。修复后 Nginx 59844 / 59846 已经能响应，Apache 的站点端口仍未监听。随后单独验证手动停止、重启及 Apache 59847 / 59848，新站 59845、改别名、删除、日志和退出。Caddy 2.8.4 的首站在 60203 获得 HTTP 200。阻塞首选端口的情况下，保存不回滚，释放冲突后普通编辑未启动。
- WEB09 在登记入口用两个单引擎根。Apache 静态 60082（web-httpd71）和 PHP 60273，Nginx PHP 60105，响应均为 200，PHP 脚本输出实际版本 8.4.23，登记 bin 等于当前隔离副本。退出监听均关闭。两条 NSH 首站测试分别覆盖 Web 失败仍起 PHP、只启动匹配池，以及旧修订、隐藏、忙碌、不合规端口不降级。
- WEB10 后审增量用 Tomcat 10.1.63 和 JDK 21，从 Rust 应用路由启动，验证未访问服务页时已运行实例可见。另用正式窗口增删 Web 登记，Tomcat 进程 10698 → 10819 → 10894，三次都实测 JSP 为 Site 5。未将两段证据写为单次 MCP 到 UI 全链。重新验证 Nginx + PHP 60807 和 Apache 静态 60832（web-httpd75）、退出、未生成 tomcat/initialized、Caddy 冲突恢复。独立私有根运行，未接管外部进程。

```sh
nsh test tests/ui/FirstSite.test.tsx --target macos
python3 tests/ui/verify-first-web-site.py --httpd /opt/homebrew/bin/httpd
python3 tests/ui/verify-first-web-site.py --httpd /opt/homebrew/bin/httpd --fpm "$FLYENV_TEST_FPM"
python3 tests/ui/verify-first-web-site.py --nginx /opt/homebrew/bin/nginx --fpm "$FLYENV_TEST_FPM"
export JAVA_HOME="$(/usr/libexec/java_home)"
# FLYENV_TEST_TOMCAT 指向测试用的独立 Tomcat 发行目录。
cargo test --locked --offline -p flyenv-application --test tomcat_sites registered_hosts_share_http_and_sni -- --ignored --nocapture
python3 tests/ui/verify-tomcat-sites.py --distribution "$FLYENV_TEST_TOMCAT" --screenshots-dir "$D/tomcat" --web-change
cargo test --locked --offline -p flyenv-application --lib composition::mcp:: -- --test-threads=1
```

## 列表失败、消息与模板恢复

1e385a07。正式入口独立临时根。下表中的保存失败在输入新域名后，另一个写者先提交了备注。每一步核对磁盘字节和窗口元素。

| ID | 操作及结果 | 英文浅色 | 中文深色 |
| --- | --- | --- | --- |
| MAIN11 | host.json 只有左大括号。初读和重试各一条带原始原因的本地化错误，不把损坏文件重置或称为已备份 | [初读](native-en-read-error.png) / [重试](native-en-read-retry.png) | [初读](native-zh-read-error.png) / [重试](native-zh-read-retry.png) |
| MAIN12 | 恢复后加载两行。再次模拟外部损坏。刷新仍保留旧行。修复文件再刷新，旧错误消失 | [刷新失败](native-en-refresh-error.png) / [恢复](native-en-read-restored.png) | [刷新失败](native-zh-refresh-error.png) / [恢复](native-zh-read-restored.png) |
| MAIN13 | 旧修订保存被拒。顶部 y=16，英文 x=382.5 宽 435.5，中文 x=417.5 宽 365。一个未裁剪的错误，旧通知副本为零，点击关闭不穿透。第二次提示自动消失。再等 2350 ms 无重弹，草稿和磁盘新备注均在 | [保存失败](native-en-save-error.png) / [草稿保留](native-en-save-retained.png) | [保存失败](native-zh-save-error.png) / [草稿保留](native-zh-save-retained.png) |
| MAIN14 | 用指向旁文件的软链接替代 Nginx 模板，读取被拒，旁文件未改。换回普通文件在同一抽屉重试，显示自定义值，恢复默认使 index.php 再现。取消没有改写自定义值 | [读取失败](native-en-template-error.png) / [重试](native-en-template-retry.png) | [读取失败](native-zh-template-error.png) / [重试](native-zh-template-retry.png) |

```sh
for mode in recovery messages; do
  python3 tests/ui/verify-site-main.py --screenshots-dir "$D/en-$mode" "--$mode"
  python3 tests/ui/verify-site-main.py --screenshots-dir "$D/zh-$mode" "--$mode" --zh-dark
done
```

58ddecdb 上损坏文件初读重复两份、刷新再增加副本。首次修复后，模板的两个调用者仍各提示一次。最终修复改为由文档读取负责模板错误，成功读取后再提供默认文本。英文录图后，通知历史改为用已提交接口，中文在此后复测。共享刷新完成状态变化后两套主表重新走通，SiteEditor、SiteNetwork、SiteEngines、TomcatHosts 共 8 项通过。

## 旧备份和数据库入口

- DATA04 a0ae4b18。旧版导入预览后，用未登记的私有根设置分域开启。先复现 applyError 错报 Helper 版本，再验证导入仍有一条 example.test，applyError 为空，siteDnsStatus 报错。重放令牌被拒。Web 重启回调从未执行。执行 cargo test --locked --offline -p flyenv-hosts --lib store::legacy::tests，共 8 项。
- NET02 a0ae4b18。两库共用站点创建代码的隔离传输测试核对具体调用顺序。取消和重用已有站点均不触发登记、安装和网络同步。提交一次后只取一次网络状态。关闭或正常、冲突、同步失败、读取异常、Web 失败均有断言。模拟响应只用于验证分支和不泄露原始错误，不能代替数据库或 Helper。
- NET03 同一修订使用私有数据库、回环临时端口和已安装二进制。MySQL 9.6.0 [确认](mysql-site-confirm.png) / [完成](mysql-site-registration.png)，MariaDB 11.8.8 [确认](mariadb-site-confirm.png) / [完成](mariadb-site-registration.png)。首次取消不下载安装、不登记。再次确认，实际下载并校验 phpMyAdmin 5.2.3。未绑定目录中 DNS 已开启。100% 时提示已保存与待检查事项。由菜单绑定实际私有 socket 后用 PHP 8.4.23 的 mysqli 查询 @@port，匹配私有实例。创建页按发现顺序选用的 PHP 与执行外部 SQL 探针的 PHP 独立。改写临时配置再打开，应用报告保留自定义配置，配置和 host.json 都没有被重写。测试后两库退出。

```sh
nsh test tests/ui/SiteAdmin.test.tsx --target macos
python3 -B tests/ui/verify-mysql.py "$D/mysql-site" --scenario site --php "$FLYENV_TEST_FPM" --site-network-pending
python3 -B tests/ui/verify-mysql.py "$D/maria-site" --scenario site --php "$FLYENV_TEST_FPM" --site-network-pending --mariadb /opt/homebrew/opt/mariadb@11.8/bin/mariadbd
```

## 空表、开关和站点链接

实现及探针版本 5c6f89ed。固定原版 Host 主列表的空数据使用空 store。链接弹窗用同版 Host/Link.vue，登记从同一份 rows.json 取得。原生表格直接从磁盘的空列表和两条登记进入。测试已开启状态通过写入未绑定私有根的偏好文件准备，不能作为实际授权或写入成功的证据。

| 对照 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| 初始空表 | [原版](original-en-empty.png) · [新版](native-en-empty.png) | [原版](original-zh-empty.png) · [新版](native-zh-empty.png) |
| 筛选为空 | [原版](original-en-no-match.png) · [新版](native-en-no-match.png) | [原版](original-zh-no-match.png) · [新版](native-zh-no-match.png) |
| hosts 与 IPv6 | [原版](original-en-enabled.png) · [新版](native-en-enabled.png) | [原版](original-zh-enabled.png) · [新版](native-zh-enabled.png) |
| 两个开关开启，800 | [原版](original-en-enabled-narrow.png) · [新版](native-en-enabled-narrow.png) | [原版](original-zh-enabled-narrow.png) · [新版](native-zh-enabled-narrow.png) |
| 新版断点 | [960](native-en-enabled-960.png) · [961](native-en-enabled-961.png) | [960](native-zh-enabled-960.png) · [961](native-zh-enabled-961.png) |
| Tomcat 共享表格 | [800](native-en-tomcat-empty.png) | [800](native-zh-tomcat-empty.png) |
| 站点链接 | [原版](original-en-links.png) · [新版](native-en-links.png) | [原版](original-zh-links.png) · [新版](native-zh-links.png) |
| 末行复制，800 × 600 | [新版](native-en-link-copied.png) | [新版](native-zh-link-copied.png) |

- MAIN15 原版和新版在 1200 宽时均居中于 x=736，空行高度 60，顶边分别为 y=136.195 和 136。相同空行用于 No Data 和暂无数据。控件无数据时仍能清空筛选、重载或添加。
- MAIN16 原版两个开关中心距 98.65 pt。英文明亮模式同宽 AppKit 中心距 99 pt。实测 800 窗口首次因 DNS 和刷新而换行，调整后 1200、961、960、800 宽，两个开关、DNS 和刷新中心 y=46，四者无覆盖，均可见。800 宽的 DNS 热区 x=716.5 宽 32，刷新 x=750 宽 28。切到 Tomcat 后也在同一行。结束后登记和偏好字节未变。另用 SiteToolbar.test.tsx 延迟请求，同时验证禁用、失败后恢复和读回。
- MAIN17 首行复制按钮英文原版 (751.27,176.5,66.23,32)，AppKit (750,176,66,32)。中文分别为 (763.88,176.5,60.56,32) 与 (763,176,60,32)。每组 8 条按 HTTP、HTTPS，再按主名和别名、Nginx 与 Apache 排列。核对首尾带尾斜杠的精确地址和剪贴板。末行复制前缩窄并实际滚动。反馈位于 y=16，计数为 1，实际点击关闭后原弹窗仍在，登记文件不变。先前由表格滚动行持有时，NSH 将模态框标成被裁切，本轮在表格外渲染后状态正确。实测用临时进程将原剪贴板仅保存在内存中，确认最后一次仍是测试地址后还原。
- WEB11 空状态与链接弹窗迁移后，复测 verify-host-sites.py --generate-certificate，Nginx 62784、62785 和带校验的 62786，Apache 62787 和带校验的 62788，编辑、移除及退出均通过。verify-tomcat-sites.py --tree 复测子站折叠、重开和排序通过。verify-site-dns.py 验证保存、重命名、二维码以及三站限制，未修改系统。

```sh
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$D/states" --states
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$D/states-zh" --states --zh-dark
python3 -B tests/parity/verify-original-renderer.py --views apache-hosts --apache-host-fixture "$D/states/rows.json" --screenshots-dir "$D/original-states"
# 下两项会写系统剪贴板。使用测试账户或先备份当前剪贴板。
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$D/links" --copy-links
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$D/links-zh" --copy-links --zh-dark
nsh test tests/ui/SiteToolbar.test.tsx --target macos
```

### 访问权限与实际服务

链接和访问修订 a96d7404。

- MAIN18 复查 MAIN17 的两版整图，新版仍重复展示四个 Nginx 和 Apache 按钮。原版复制和打开均在每行。改为同行访问后，verify-site-main.py --copy-links 中英文均实测 8 条地址、无重复主域按钮、两次复制和消息关闭。英文第一次缩窗时脚本早于布局完成，改为等列表高度 300 且末行可见。最终 800 × 600 列表 y=146，高 300，末行复制 y=414，高 32，未被裁切。SiteRows.test.tsx 三项通过，含两引擎同为 80、443 时各保留 6 行的反例。两套复制都可用，Nginx 保持原操作，Apache 小于 1024 的打开受限。正式界面不再提供绕过低端口保护的重复操作。
- MAIN19 [Tomcat 行操作](tomcat-site-project-menu.png)和[项目链接](tomcat-site-project-links.png)。使用 JDK 21 和 Tomcat 10.1.63，子站 ID 2 的主链接带测试连接器端口 64030，链接菜单只显示 http://127.0.0.1:19002/，对应独立的 projectPort。最初触发菜单后选中 ID 从 2 变回空值。由列表持有 ID 后，菜单、项目 URL、弹窗命中、折叠、备注悬停、置顶和退出均通过。未登记 projectPort 时原版及起点显示 undefined 的问题仍存在，未把未知端口猜成 Tomcat 端口。
- WEB12 调整逐行访问后，Caddy 2.8.4 和 FrankenPHP 1.12.2 的 HTTP 分别是 63848 和 63849。[同时运行](caddy-frankenphp-site-running.png)时按各自实例绑定。两套服务真实响应并启用 gzip。人为占用新端口，[部分生效](caddy-frankenphp-site-partial.png)后 Caddy 的地址不可打开、FrankenPHP 仍可访问。刷新及同根重开没有接触旁进程，退出回收全部受管监听。
- WEB13 失败证据单独保留。复测先遇到同一步骤内启动等待超时、浮层尚未收起，以及探针拆步时漏传滚动片段。修正探针后 HTTPS 的一次配置应用捕获到 FrankenPHP 1.12.2 退出 139，UI 报错并恢复实例，PID 36605。macOS 诊断记录 05:12:03 标记故障进程 36554、EXC_BAD_ACCESS。与[既有记录](../../../modules/frankenphp-service.md)相符，根因未定。未调整该服务的线程或安全检查。另版同流程结果分列。
- WEB14 改用本机 FrankenPHP 1.10.1，保持入口、脚本、站点和校验方法。Caddy 64065 和 FrankenPHP 64066 [实际 HTTPS](caddy-frankenphp-site-running-tls.png)请求通过，TLS 验证使用各自私有 CA。Caddy [端口被占用](caddy-frankenphp-site-partial-tls.png)时，另一引擎仍可访问。刷新和重开不误连占用者，退出后两个站点端口和两个引擎端口均已释放。与 WEB13 的异常不互相抵消。

```sh
nsh test tests/ui/SiteRows.test.tsx --target macos
JAVA_HOME="$(/usr/libexec/java_home)" python3 -B tests/ui/verify-tomcat-sites.py --distribution "$FLYENV_TEST_TOMCAT" --tree --screenshots-dir "$D/tc-links"
python3 -B tests/ui/verify-caddy-sites.py --caddy /opt/homebrew/bin/caddy --frankenphp "$APPS/frankenphp/1.12.2/frankenphp" --screenshots-dir "$D/links-http"
python3 -B tests/ui/verify-caddy-sites.py --caddy /opt/homebrew/bin/caddy --frankenphp "$APPS/frankenphp/1.10.1/frankenphp" --screenshots-dir "$D/links-tls" --https
```

## 补充复测

[更多菜单、跨分组交接、重试和应用文件](workflows.md)涵盖 MAIN20 起的主界面、DATA05 及后续配置复测。
