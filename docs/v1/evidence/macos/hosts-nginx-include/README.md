# 站点自动载入旧版 Nginx 配置 · macOS

2026-12-27，站点增量。Rust 起点 `42860e25c7cde910e2bc54b6238a401fa6054d66`，旧配置接入冻结于 `5c33d71c4c8eb36da20b557627eb2fe533c399d9`，默认端口补充提交 `1f38d30538af926f26abbaa04ad7666ac68a5e2c`。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。沿用[完整 vhost 验收](../hosts-vhost/README.md)。范围和历史逐项见[前审](../../../reviews/module.hosts-nginx-include-pre.md)与[后审](../../../reviews/module.hosts-nginx-include-post.md)。

## 为何出现红色提示

原版初次安装写入 `nginx.conf` 和默认副本，之后启动保留原文件。旧版站点由 `vhost/nginx/*.conf` 引入。Native 的站点文件按 ID 存放，Nginx 通过同目录的 `flyenv-sites.conf` 加载受管运行配置。原版通配路径读不到这份内容。此前仅部分出厂配置能自动补齐引用，没认出使用 `keepalive_timeout 65` 的旧包，也漏掉了 Electron 启动修改过的配置。结果是登记成功，Nginx 应用失败，首站启动也被跳过。

用户现场的默认副本与早期原版模板展开两处路径后的字节相同。主文件与该副本的差异恰好是原版启动写入当前用户、删除注释行并补五个临时目录。所有运行验证使用隔离目录。本轮没有手工给主配置加引用，也没有覆盖用户的真实配置、证书或系统解析设置。

## A1、A3、A4、A5 · 原生窗口

在临时 HOME 使用桌面正式路径选择，原版 `ade8411f` 安装包展开默认配置及 MIME 类型，模拟其首次启动。在原版通配目录放一个可单独请求的服务。通过站点页添加静态 HTTPS 首站，使用自动证书。对照使用 1200 × 800 pt、英文、浅色，端口动态分配。两个版本都保留静态站点无 PHP 的一次确认。

| 入口 | 观察 |
| --- | --- |
| [起点保存](before.png) | NSH 54777，保存成功，页面显示 `Add include flyenv-sites.conf` 和 `Apply to Nginx`。`site-apply` 预期 0 实际 1，测试失败。截图可见 Nginx 关闭。 |
| [修复后保存](saved.png)与[首站可访问](ready.png) | NSH 56478。只出现一次正常确认。服务启动期间短暂显示已保存提示。无需切换到服务页，HTTP 56471 和经本地 CA 校验证书的 HTTPS 56473 都返回指定目录首页。启动完成后暂存提示消失，失败重试按钮始终未出现。 |
| [运行中新增](second.png) | 手动停止并再次启动后首站仍可用。第二站 56472 可访问。修改首站别名、保存专属首页和移除首站，第二站响应保持原样。原版监听 56477 在首站启动和移除后均返回 `existing`。 |
| 文件及退出 | 主文件仅在 `http` 内增加一条 `include flyenv-sites.conf`。反复应用不重复。旧通配文件、参数和默认副本保留，独立日志按 ID 更新，退出后新旧监听释放。 |
| 真正的加载失败 | NSH 56528，`verify-site-operations.py retry` 触发受管目录冲突。保留登记和单条失败信息。刷新和切换项目后重试仍可用，移走冲突后原登记成功写入，重试按钮消失。 |

## A6、A7 · 识别和恢复边界

- 直接读取原版 Git 对象中的 `static/zip/macOS/nginx-common.zip`。早期模板 `ade8411f` 为 1460 字节，SHA-256 `9184fbd202ba5038af337086e32de58dac232d8d7fe8d8fe35532c80a1101374`。当前原版模板 `c39c72df` 为 1493 字节，SHA-256 `c136a749edb71e018b8eb7629a81f7c508bbac5f8453228932335eea646b41c1`。两份都与 Rust 资源逐字节相同。升级只增加站点引用，不把旧参数换成新参数。
- 两代未启动、Electron 启动、Native 启动各测主文件和恢复预览。完整匹配当前根和账号，首次写入旁件和主文件。默认预览在主文件仍启用时带回一条引用。预览不写回，主动删除引用后仍遵从当前选择。反例覆盖单字符、另一路径、其他账号、临时目录手改、末尾注释、主文件和副本 BOM、同名软链接、过期修订、只读失败及重试、默认副本定制及缺失。只读失败回收本轮旁件，重试复用原登记。
- `check_or_start_picks_up_saved_sites_after_upgrade` 模拟应用失败后已保存的登记，重开 AppContext。直接启动（57392）或先检查再启动（57396），均能通过 HTTP 访问。检查本身没有启动监听。预览默认值、保存和重启后请求仍可达。移除末站清空旁件，保留单条主配置引用并释放站点监听。

## A8 · 默认 80、443 的真实访问

排除主配置问题后，使用与反馈相同的三个 PHP 站点继续测试。macOS 15.0.1 arm64 的普通账号在 `127.0.0.1` 上绑定 80、443 和 1023 均返回 EACCES，1024 可用。同一账号可以绑定 IPv4 通配 80、443。原版默认文件为 `listen 80;` 和 `listen 443 ssl;`。此前生成实际运行配置时把两行改为了回环地址，端口预检也固定使用回环。

按[本次授权](../../../approvals/module.hosts-nginx-ports.json)和[增量前审](../../../reviews/module.hosts-nginx-ports-pre.md)，macOS 站点默认 HTTP 80、启用 TLS 的 HTTPS 443 保持原版 IPv4 通配。**局域网设备可能访问，已有登记重新应用后也适用。** 保持其他默认端口的回环行为，无 TLS 时不增加 HTTPS。用户明写的地址、其他参数和非登记行不改内容。完全等同于生成行的指令沿用模板语义。预检对 80、443 区分裸端口、通配和显式 IP，运行时用受管 master PID、地址族和实际绑定核对占用。非默认端口及主机名形式沿用已有回环预检。最终语法和启动结果以引擎为准。

| 实测 | 结果 |
| --- | --- |
| 低端口修复前 | 一份临时 HOME 中只复制主配置和默认副本，替换服务器根。用全新网页和临时证书创建两个独立 PHP 站点，第三站在正式添加页选 PHP 8.7 和自动 SSL，端口保留默认。NSH 56651 [原生窗口](port-before.png)复现 `Site port 80: Permission denied`。登记在，主文件和默认副本字节未动，无半份旁件。测试 `default_ports_keep_original_ipv4_listeners_only_for_their_own_protocols` 在修复前也因未保留 `listen 80;` 失败。 |
| 同态三站对照 | NSH 56698 切换为 28080、28443 时六个请求可达。默认端口修复后 NSH 56955 [保存第三站](port-saved.png)无额外对话框和重试条。服务未启动时保留已保存提示。进入服务页启动 Nginx 和 PHP-FPM 之后[回到站点](port-running.png)。`lsof` 显示主进程 11742 在 IPv4 的 80 和 443 上监听所有接口。三站分别由 `one.test`、`two.test`、`third.test` 的 `index.php` 返回各自域名及 `8.7.0-dev`，HTTP 与已校验证书的 HTTPS 共六次。没有改动个人站点目录或使用个人证书。 |
| 端口冲突与重试 | NSH 57050，旧版通配文件中 `existing.test` 先占用 80。测试程序独占 443。首次提交只报告[真实的 443 冲突](conflict.png)，主进程仍为 12241，原站返回 `existing`。独立 PID 仍持有 443。主文件未动，没有半份旁件。释放 443 后在站点页点击一次重试，原登记完全相同，主进程 12375 同时持有 80、443。 |
| 运行中新增与退出 | 手动停启，再添加同 80 端口的第二站，主进程 12599 同时持有 80、443。HTTP、TLS、改名、别名、专属首页、取消和确认删除均按域名校验。TLS 站删除后 443 释放，普通站仍在 80。删除末条受管登记后，`flyenv-sites.conf` 清空。旧配置保留原字节，主进程 12875 仅持有 80 且原站仍返回 `existing`。两轮临时默认端口实例退出后都确认监听释放。 |

曾用 `SO_ACCEPTCONN` 核对占用者，本机测试工具返回协议选项不可用。驱动改用 `lsof` 明确核对两个不同 PID 的 IPv4 监听，才完成上述冲突实测。没有扩大系统权限、改防火墙或更新 Helper。通过本机回环客户端按域名和 TLS SNI 请求，没有从另一台局域网设备访问。

## A2 · Web 配置、证书及原有能力

- 原版保存后会重载已运行的引擎。四份站点文档仍由各引擎生成。Apache 在运行配置中纳入受管站点，Caddy 和 FrankenPHP 各自按启用的导入规则加载。保持首站选择顺序、运行实例选择和独立端口，不会为新增一个站点把四个引擎同时启动。普通编辑、删除和完整配置保存的权限保持不变。
- Nginx 1.27.5、Apache 2.4.72 共用站点目录时，HTTP、TLS 和两个不同 FastCGI 运行时在 57164–57169 验证。自动证书用例核对域名和别名、根证书不变、缺文件重签、默认恢复预览未落盘，以及保存并重启后按主机名验证。Caddy 和 FrankenPHP 的站点独立生效与原版双协议代理修复继续按[上一次实测](../hosts-vhost/README.md)的输入检查。
- 原版历史样本 `reference.json` 的 SHA-256 为 `0179ba58af931d763609d2bbd83d5cfa41a1367a90da237cf9e1478579182edc`。原版四引擎模板、生成及普通编辑对照和 Nginx 实际语法检查均通过。`hosts.automatic-site-certificate` 共享 Nginx 渲染文件，单独复核真实 TLS 消费，未改变签发策略、系统信任和私钥权限。

## 从仓库根复现

按[四引擎环境准备](../hosts-vhost/README.md)准备本机安装、临时测试根与两组 Web/PHP 版本。macOS 桌面普通用户，原版仓库需要保留 `ade8411f` 和 `c39c72df` 两个 Git 对象。历史模式使用临时 HOME，常规模式使用临时数据根。明确选择 `--default-ports` 才会占用 80、443 并临时监听所有 IPv4 接口，仅在获准的隔离测试环境运行。确保两个端口空闲，测试不会代为停止外部服务。正常请求只连接回环，使用对应临时证书核对主机名。

```sh
D="$(mktemp -d)"
NGINX=/opt/homebrew/bin/nginx
SSL=/opt/homebrew/bin/openssl
export FLYENV_TEST_NGINX="$NGINX"
python3 -B tests/ui/verify-host-sites.py --legacy-nginx ../FlyEnv --nginx "$NGINX" --openssl "$SSL" --generate-certificate --screenshots-dir "$D/upgrade"
python3 -B tests/ui/verify-host-sites.py --legacy-nginx ../FlyEnv --nginx "$NGINX" --openssl "$SSL" --generate-certificate --screenshots-dir "$D/ports" --default-ports
python3 -B tests/ui/verify-host-sites.py --nginx "$NGINX" --httpd /opt/homebrew/bin/httpd --openssl "$SSL" --generate-certificate --screenshots-dir "$D/new"
python3 -B tests/ui/verify-site-operations.py retry --screenshots-dir "$D/retry"
cargo test --locked --offline -p flyenv-nginx --lib --test factory -- --test-threads=1
cargo test --locked --offline -p flyenv-hosts --lib -- --test-threads=1
cargo test --locked --offline -p flyenv-hosts --lib -- --ignored --skip vision_reads_the_full_href --test-threads=1 --nocapture
export FLYENV_TEST_CADDY_BINS="$APPS/static-caddy-2.9.1/caddy:$APPS/static-caddy-2.11.2/caddy"
export FLYENV_TEST_FRANKENPHP_BINS="$APPS/frankenphp/1.10.1/frankenphp:$APPS/frankenphp/1.12.2/frankenphp"
cargo test --locked --offline -p flyenv-application --test host_sites -- --include-ignored --test-threads=1 --nocapture
```

同态 PHP 三站补测使用一次性原生窗口驱动。可在历史模式临时根中按上述旧模板准备主配置和默认副本，在空白目录为 `one.test`、`two.test` 各准备一个 PHP 页面，输出域名和 `PHP_VERSION`。登记同一 PHP-FPM 和仅测试用的两域名证书。打开站点页为 `third.test` 添加第三个独立目录，端口保持默认，勾选 SSL 和自动证书。校验无应用失败，启动 Nginx 和 PHP-FPM。分别指定 `--resolve` 映射到 127.0.0.1 访问三域名两协议，HTTPS 用 `--cacert` 传入测试证书或生成的本地 CA。退出并检查被测服务 PID 与监听。

## 验收和边界

- 最终代码 `1f38d305`。默认端口实测的 Rust 和窗口驱动与提交字节一致。正式 AppKit 运行时开启热更新拒绝检查。此前 `5c33d71c` 的窗口结果在上表按实际端口列出。未安装发行包。
- macOS 站点库普通测试 83 项通过，另跑原版配置与语法两项，未重跑不相关的 Vision 扫码测试。Nginx 库 16 项和工厂文件两项通过。`host_sites` 的 8 项全部通过，耗时 202.68 秒。包含直接启动与先检查再启动、主动删除保护、真实 PHP、双协议反代切换及四个引擎各自从无效指令恢复。Caddy 和 FrankenPHP 切换及清空代理后，旧上游计数分别保持 10 和 8。未据此声称修复了[此前记录的 FrankenPHP 1.12.2 间歇退出](../hosts-vhost/README.md)。
- 在 `1f38d305` 上重新验证两种安装路径。旧目录 NSH 57605，HTTP 57598、57599，TLS 57600，旧通配端口 57604。新安装 NSH 57677，Nginx HTTP 57670、57671 和 TLS 57672，Apache HTTP 57673 及命名 TLS 57674，两条路径均验证独立移除与停止。
- `cargo fmt` 及 `rustfmt` 检查、相关 crate 的 `cargo clippy -- -D warnings`、`nsh check`、`python3 -B scripts/check-architecture.py` 均通过。`python3 -B scripts/check-wire.py --self-test` 匹配 82 个 DTO 和枚举、634 个模块方法。传递的地址集合仅用于 Rust 模块间的 Nginx 预检，没有新的桥接类型。`ohmyrust audit` 无错误，231 条警告，两个既有布尔参数警告仅行号变化。`ohmyrust deps` 记录 32 组重复版本。未加依赖或改锁文件。
- `scripts/check-migration.py` 将两份 Nginx 模板的实际字节纳入签署。只有 `hosts.nginx-sites` 同时登记 `prepare.rs` 时才能列入这两个确切路径。站点重写目录仍须对应原有两个读取者。缺少任何读取者、同后缀替代和其他工作包混用的反例均被拒绝。运行 `python3 -B scripts/test-check-migration.py`，54 项通过。
- 开始前目标 `module.hosts` 检查通过。全仓迁移检查在 `module.apache/apache.foreground-service` 的既有复核摘要处停止。单独检查 `module.nginx` 的既有 `ConfigActionsReview` 探针也已过期。未改这两个范围外的签署。本轮仅关闭站点模块。Windows、Linux、发行签名和公证均未验。

## 本轮更新的站点断言

core.entry H04-first-site 1f38d30538af926f26abbaa04ad7666ac68a5e2c A1、A3–A5 从站点页向原版旧配置直接添加首站，无需手动添加引用或先打开服务页，HTTP 与已校验证书的 HTTPS 均可访问。A8 新增第三个 PHP 站点后，原有两站和新站在默认端口均可访问。

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.forward 1f38d30538af926f26abbaa04ad7666ac68a5e2c 两代已发布主配置及启动后的完整变体都能自动接入。原版旧站与新站同用 80，新增及编辑后按主机名返回各自内容，第三个 PHP 站点按默认 80、443 保存无额外对话框，六个请求均按域名响应。

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.reverse 1f38d30538af926f26abbaa04ad7666ac68a5e2c 关掉受管引用或改动一个字符时不自动改写。真实外部进程占用 443 时旧主进程与已有站点继续工作，释放端口后原登记可重试。删除末站只清空本应用生成的内容，旧通配的站点保持可达。

PARITY module.hosts hosts.automatic-site-certificate hosts.automatic-site-certificate.forward 1f38d30538af926f26abbaa04ad7666ac68a5e2c 别名改为 new.private.test 后网站证书更新、根证书字节不变。分别移走网站证书和私钥，两次均可重签，原 ID 保持不变，HTTPS 返回 certificate fixture。

PARITY module.hosts hosts.automatic-site-certificate hosts.automatic-site-certificate.reverse 1f38d30538af926f26abbaa04ad7666ac68a5e2c 恢复 Nginx 默认配置并重启后原证书仍可用于 HTTPS 请求。正式窗口在 443 使用自动证书，修改主名及添加别名后通过主机名和信任链验证，删除该站释放 443，未删除旧站或手工资料。
