# 自动 SSL、系统信任与分域 DNS

2026-12-27 至 28 日，macOS 15.0.1 (24A348) arm64，原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `04ccca788108caaa42efe54207b26669638501bf`，代码 `c3ed971c7ea91da8bedd93cc37fc26e130153749`。仅 `module.hosts`。参见[前审 S1–S9](../../../reviews/module.hosts-ssl-dns-pre.md)、[设计约定](DESIGN.md)、[后审](../../../reviews/module.hosts-ssl-dns-post.md)和[当前总表](../../../modules/module.hosts.md)。本页 S1–S5 是验收场景编号。

**结果**　截图中的 `flyenv-test-snuvd3v4.test` 使用系统信任返回 200，Chrome 全新配置加载了实际页面。授权保留的当前根为 `2360C6988AFAC5A35D8A7DAA7485D16BC819C7F30F40D0C548FF0996E5AE7CCC`。系统按管理员域信任它签发的证书，信任范围不限于三个测试域名。沿用同名 Helper 与默认数据根，无新增 FlyEnv 确认框。

## S1　按同一状态对照界面

以原版 `Host/Edit.vue` 和 `Host/SSLTips/index.vue` 为基准。SSL 打开时，问号始终可见。悬停可移入说明，复制命令只写剪贴板，显示文件定位固定公开根。点击或键盘激活后才展开原 Rust 的路径和信任诊断，Escape 退出帮助，原抽屉与草稿仍在。手工选择证书的入口保持不变。

| 同一状态 | 原版 | Native Shell |
| --- | --- | --- |
| 英文浅色 1200 × 800 | [表单](original-ssl-en-editor.png) · [说明](original-ssl-en-help.png) | [表单](native-ssl-en.png) · [说明](native-help-en.png) · [诊断](native-diagnostic-en.png) |
| 中文深色 800 × 800 | [表单](original-ssl-zh-editor.png) · [说明](original-ssl-zh-help.png) | [表单](native-ssl-zh.png) · [说明](native-help-zh.png) · [诊断](native-diagnostic-zh.png) |
| DNS | [改前](before-dns.png) | [英文](native-dns-en.png) · [中文](native-dns-zh.png) · [冲突夹具](dns-conflict.png) · [真实运行](actual-trust-dns.png) |
| 自动 SSL | [改前](before-ssl.png) | [真实受信结果](actual-trust-diagnostic.png) |

按逻辑点比对，原生截图为 2 倍图。英文说明宽 480，左边界同为 660，高度约 363.6 和 363。中文高度约 229，左边界约 199 和 196.5。自动 SSL 行与 SSL 行相距 44，问号图标 12，点击区域 24。保留原版标题、分段和两个 24 高操作。字体度量、换行及手工补救文案有差异。DNS 属于用户授权的新增界面，480 宽抽屉内先看监听和 Helper，再操作开关，底部按实际状态列域名。已托管和冲突域不重复显示为缺失，已有冲突仍可同步重试。17 张 PNG 的[完整性清单](screenshots.sha256)与报告同目录。

原版渲染器使用固定的两站夹具，校验表单和浮层。新版分别在两个真实原生窗口展开帮助和诊断后退出，断言登记不变、未创建根证书。DNS 探针独立验证冲突和部分结果，正式隔离窗口验证关闭、刷新、增改删后私有映射及退出。未用夹具代替下述系统写入。

## S2　从症状到系统授权

- **定位。** 最初 443 上按 SNI 取到的叶指纹为 `BCD982E1…AE88C9C0`，与登记一致，SAN 正确。指定当前私有根可返回 200。系统 curl 退出 60，macOS 报 `CSSMERR_TP_NOT_TRUSTED`，Chrome 隔离复现 `ERR_CERT_AUTHORITY_INVALID`。系统已有两张同名根，均与当前 DER 不同。由此确定首要问题在信任链。
- **第二个缺口。** 严格 OpenSSL 客户端对既有叶另报 `Missing Authority Key Identifier`。按原版 `src/fork/module/Host/SSL.ts` 的扩展，为 macOS Web 叶补 `authorityKeyIdentifier=keyid,issuer`。原来缺此项的受管叶在正常保存时换发一次，根和站点 ID 不变。仅打开页面、手工证书、Tomcat、其他平台不因这条规则重签。
- **调用来源。** 正式站点新建、编辑、快编与 park 的自动 SSL 保存发送可选 `trustCertificate`。原版在签发中处理系统信任。新版先成功登记，再从受管站点或本次新增子站重取版本、证书目录、私钥配对、链和域名。这也覆盖升级前已签发但未受信的站点。已受信直接返回。查询、导入、旧客户端、MCP、MySQL 建站和普通启动不发起信任写入。信任错误通过 `certificateError` 独立返回，保留已完成的登记、Web 和解析结果。
- **权限与身份。** 本机同名 `com.flyenv.helper` v51 从 PID 2848 更新至 89274，沿用原 socket、hosts 标记、绑定根和网络 revision 2，增加 `siteCARevision=1`。安装时核对签名与 SHA-256 `f1fd9d23ec2bedfa1bddb3507ddd97a3e0f54707b570587217396879ed8e6522`。本机服务由开发构建使用 Go 1.24.5 生成，保留其已授权安装。后续离线 Go 1.26.11 用于测试。未以本地重构建的文件摘要代替运行服务身份。
- **固定输入。** 新操作 `host.trustSiteAuthority` 只接收 SHA-256。Helper 自行从绑定根的 `hosts/certificates/authority/FlyEnv-Root-CA.crt` 校验文件、所有者、单张自签 CA、约束、有效期及指纹。只把重编码的公开快照送入系统钥匙串。沿用旧 `server/CA` 协议。默认根以系统账户信息判定。已登记的同根旧能力可升级，默认根且确认完全未安装可安装。若绑定异常、版本未知则不自动改绑，未绑定临时根保持隔离。
- **真实失败与修复。** LaunchDaemon 将这张证书放进了 System.keychain，但系统因无交互会话拒绝完成信任。调试宿主直接申请时 authd 无法取得代码引用。图形会话再执行带钥匙串的导入报写权限错误。JXA 传空对象返回 -50。这些失败路径均已去掉。仅当经认证的固定 Helper 报告精确的无交互错误、同一 DER 确实在库且仍不受信、登记与 Helper PID 未变、用户域和管理员域均无已有策略时，才在图形会话用系统签名的 osascript 调用 [Security.framework](https://developer.apple.com/documentation/security/sectrustsettingssettrustsettings%28_%3A_%3A_%3A%29) 补完一次设置。通过受监管匿名文件传公开 DER，固定脚本复核数据，明确指定 `trustRoot`，无口令收集或动态命令。对取消、超时或结果不确定不重放。最终以系统离线验证为准。
- **实测授权。** 00:07:18 至 00:07:50 系统完成管理员授权。测试驱动等待 22 秒先超时，重新附着确认抽屉关闭，无需再次提交。Nginx 从 95687 切换至 95925。`security trust-settings-export -d` 匹配目标公开证书，`kSecTrustSettingsResult=1`。原有 `E641B75B…24F491F1`、`301A91D5…2E8D1538` 均保留。未回收本次获批的系统信任，未删除旧根或重复实装。只保留公开摘要及结果，不提交任何私钥、信任库导出或口令。

## S3　实际浏览器和服务

用 `nsh test App.tsx --attach=8790` 连接默认根的开发窗口。从站点行点编辑，确认域名和自动 SSL，保存后等待抽屉关闭，重新打开问号查看只读诊断，再返回站点打开 DNS。绑定根和站点分别从运行宿主的 `hosts/instance.lock`、登记和实际 SNI 复核。开发热更新一度停止 PHP-FPM 导致 502，已从原生入口恢复 Nginx 1.28.0、PHP-FPM 8.7.0 后重新取数。在最终代码提交后再次保存，Nginx 主进程从 8167 变为 11811。登记的 SHA-256 仍为 `7f38917e…f2be8858`，系统授权日志在此次保存窗口内未出现新的信任请求。

| 站点 | 443 叶 SHA-256 前缀 | 系统验证 | HTTP |
| --- | --- | --- | --- |
| `flyenv-test-snuvd3v4.test` | `6b0a17633d9af02f` | 通过 | 200，Chrome 加载正常 |
| `flyenv-test-n2bzj9rc.test` | `bd2c20d0d83c193f` | 通过 | 200 |
| `flyenv-test-trrll91a.test` | `b2f4502d7c48a23d` | 通过 | 无首页，目录返回 403。独占创建临时文件，返回 200 且正文完全一致，随即删除 |

逐站用 TLS 连接指定 SNI，比较真实 DER 与登记文件。同时跑私有根严格验证、`security verify-cert -L -p ssl -s "$HOST" -c "$LEAF"` 和 `/usr/bin/curl --noproxy '*' -sS -o /dev/null -w '%{http_code} %{ssl_verify_result}' "https://$HOST/"`，三站的系统校验码均为 0。第二、三站未再请求授权。登记与首次快照相比，三站都换了受管叶。第三站按既有保存规则补上 `phpVersionFull=8.7.0`，其余非 SSL 字段逐项相同。

Chrome 159.0.8154.113 使用临时空配置，读取 DOM 长度 106896，页面没有隐私错误，标准输出和错误流均无证书错误。禁用代理，未跳过证书检查。未操作用户现有 Chrome 配置。验证方式参见 [Chrome 对本机信任的说明](https://chromium.googlesource.com/chromium/src/+/main/net/data/ssl/chrome_root_store/faq.md)和 [Apple 的 TLS 证书要求](https://support.apple.com/en-us/103769)。

```sh
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  --headless --no-first-run --no-default-browser-check --disable-background-networking \
  --disable-extensions --disable-sync --no-proxy-server --user-data-dir="$D/chrome" \
  --dump-dom "https://$HOST/"
```

## S4　复现与回归

用隔离目录运行，真实系统变更另行授权。按[开发手册](../../../../DEVELOPMENT.md)为集成用例提供本机 Nginx、Apache、OpenSSL、两套 PHP-FPM 及 Caddy、FrankenPHP。此轮 FPM 为 8.4.23 和 8.3.32，Caddy 为 2.9.1 和 2.11.2，FrankenPHP 为 1.10.1 和 1.12.2。正式窗口驱动串行运行，期间不触发编译或重载。

```sh
D="$(mktemp -d)"
export FLYENV_POC_HOME="$D/home"
export FLYENV_ORIGINAL_VHOSTS="$D/reference.json"
../FlyEnv/node_modules/.bin/tsx --tsconfig ../FlyEnv/tsconfig.json \
  tests/parity/verify-original-site-vhosts.mjs ../FlyEnv "$FLYENV_ORIGINAL_VHOSTS"
python3 -B tests/parity/verify-original-renderer.py --views apache-hosts \
  --apache-host-fixture docs/v1/evidence/macos/hosts-ssl-dns/example.json --screenshots-dir "$D/orig"
python3 -B tests/ui/verify-site-ssl-help.py --screenshots-dir "$D/final-ui"
python3 -B tests/ui/verify-site-dns.py --screenshot "$D/dns-final-empty.png"
python3 -B tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --httpd /opt/homebrew/bin/httpd \
  --openssl /opt/homebrew/bin/openssl --generate-certificate --screenshots-dir "$D/hosts-ui2"
cargo test --locked --offline -p flyenv-hosts --lib -- --include-ignored --test-threads=1 --nocapture
cargo test --locked --offline -p flyenv-platform --lib -- --test-threads=1
cargo test --locked --offline -p flyenv-application --test host_sites -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline -p flyenv-application --test caddy_sites_tls -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline -p flyenv-application --lib composition::mcp::sites
cargo test --locked --offline -p flyenv-application --lib composition::mkcert
(cd helper-go && go test ./... && go vet ./... && go test -race ./...)
```

| 级别 | 实际验证及重跑原因 |
| --- | --- |
| L1 站点和 UI | Hosts 最终 95 项，编辑探针 1 项、DNS 探针 3 项通过。旧叶、自动子站、已有设置、证书替换、无交互错误、拒绝及不确定结果均有反例。首次原生建站驱动遇编译重载，按原约束作废。串行重跑同一目录的 Nginx 52937、52938、TLS 52939 与 Apache 52940、TLS 52941，创建、编辑、证书校验、删除、退出及监听释放通过。 |
| L2 受影响链路 | 平台 32 项，Go 三包普通和竞态测试及 vet 通过。原版 8 个模板、12 份生成配置、4 次增量修改。应用 host_sites 9 项、Caddy TLS 1 项、MCP 7 项、MkCert 1 项通过。覆盖原版接入、4 个运行引擎重启与双协议反代、两版本 FastCGI。缩小旧叶范围并修正升级恢复时序后再跑 Hosts 和真实签发换别名。 |
| 契约和静态检查 | `python3 -B scripts/check-wire.py --write --self-test` 及只验自测匹配 82 类型、635 方法。站点 `SaveSite.trustCertificate?`、`SiteList.certificateError?`、无参 `revealSiteAuthority`，既有客户端默认不请求信任。Go 契约含 42 种操作。架构默认、`--runtime`、`--self-test`，`nsh check`，`tsc --noEmit -p tsconfig.json`，`node --experimental-transform-types tests/architecture/site-state.mjs` 及受影响代码格式检查通过。 |
| 质量 | `ohmyrust doctor` 无阻断，deps 报告 32 组重复依赖。首次 audit 指出新测试的 7 处错误处理，改为传播错误后为 0 错误、231 警告。Hosts、平台 lib 和 tests 及 application lib、host_sites、caddy_sites_tls 的 `cargo clippy --locked --offline --no-deps` 均通过 `-D warnings`。附加全 wire 测试的严格 Clippy 在起点已有的 `crates/application/tests/wire/ai_cli.rs:255` 多余借用处失败。该文件不在本站范围。 |

## S5　网络与验收边界

升级前后比较 `/etc/hosts`、`/etc/resolver/test`、`site-network.json`、Helper 策略和 launchd plist 均逐字节一致。用 `dig +short +notcp @127.0.0.1 -p 1053 "$HOST" A`，再换 `+tcp` 和 AAAA，四次分别得到预期回环地址。仅在同根升级前已有启用偏好时，先恢复监听再等待系统授权。登记结束仍按 PID、域名和偏好合并刷新。实际升级发生在前移恢复步骤之前。升级前后和最终状态已实测，先后顺序由代码复核和条件测试覆盖，未重复替换系统服务。

历史证据继续覆盖[站点主界面与读写](../hosts-main/README.md)、[网络与退出](../hosts-main/network.md)、[四引擎 vhost](../hosts-vhost/README.md)、[旧主配置升级](../hosts-nginx-include/README.md)及[运行实例重启](../hosts-restart/README.md)。本轮 6 项沿用，3 项增量，1 项新增。保留 18 项既有专项，更新抽屉、独立结果和协议 3 项。真实拒绝或超时未通过破坏已授权设置来重演，非 macOS 与 L3 发行包不在本轮。默认全仓迁移检查在起点与收尾均发现 `module.apache/apache.foreground-service` 原有独立后审摘要失效，站点独立运行 `python3 -B scripts/check-migration.py --target module.hosts --self-test`。

## 验收标记

drawer.overlay H03-drawer-state c3ed971c7ea91da8bedd93cc37fc26e130153749 S1、S3 原生 500 pt 站点抽屉内用 12 pt 问号打开 480 pt 说明，英文与中文核对浮层和端口位置。点击查看诊断后 Escape 收起，保留站点草稿。480 pt DNS 抽屉验证了空态、运行与冲突。

tasks.partial H07-independent-results c3ed971c7ea91da8bedd93cc37fc26e130153749 S2、S5 系统已入库但未受信时站点仍登记，网络和 Web 独立返回结果。修复授权后复查，不再次导入同名旧根。模拟单侧失败保留另一侧结果，已启用解析在同根升级时恢复。

wire.contract H07-protocol c3ed971c7ea91da8bedd93cc37fc26e130153749 S4 协议自测匹配 82 个 DTO 或枚举和 635 个模块方法。保留旧版无 trustCertificate 请求，验证可选 certificateError 和无参 revealSiteAuthority，拒绝定位任意路径。MCP 和 MkCert 消费者回归通过。

PARITY module.hosts hosts.automatic-site-certificate hosts.automatic-site-certificate.forward c3ed971c7ea91da8bedd93cc37fc26e130153749 S2–S3 三个登记站点换发带 AKI 的受管叶，严格证书链与主机名均验证通过，443 返回的公钥证书逐字节匹配登记。英文和中文均从问号打开原版两项操作。

PARITY module.hosts hosts.automatic-site-certificate hosts.automatic-site-certificate.reverse c3ed971c7ea91da8bedd93cc37fc26e130153749 S2–S4 再保存后登记摘要与叶保持不变。缺钥、错误 SAN、替换证书和外部父站不能据此写入信任。隔离窗口真实签发并删除两站，默认根、手工文件和旧版根均保留。

PARITY module.hosts hosts.macos-ca-trust-query hosts.macos-ca-trust-query.forward c3ed971c7ea91da8bedd93cc37fc26e130153749 S2–S3 原生编辑器的只读检查同时返回 macOS 已信任和系统钥匙串含此证书，另用实际域名验证 SNI 叶，系统工具返回成功。

PARITY module.hosts hosts.macos-ca-trust-query hosts.macos-ca-trust-query.reverse c3ed971c7ea91da8bedd93cc37fc26e130153749 S1、S4 原先已有其他同名根仍按未受信处理。隔离窗口覆盖未生成与未受信，查询和打开说明不安装。带任意路径的定位请求被拒绝。

PARITY module.hosts hosts.split-dns hosts.split-dns.forward c3ed971c7ea91da8bedd93cc37fc26e130153749 S1、S3、S5 正式界面显示 Helper 可用和 127.0.0.1:1053 正在监听。三个 .test 站点共用一条规则，UDP、TCP 的 A 和 AAAA 分别返回 127.0.0.1 与 ::1。

PARITY module.hosts hosts.split-dns hosts.split-dns.reverse c3ed971c7ea91da8bedd93cc37fc26e130153749 S1、S5 已管理域不重复列为缺失，冲突保留自有状态和重试。关闭或非升级场景不强启监听。升级前后的 hosts、test 解析规则、策略及网络偏好逐字节相同。

PARITY module.hosts hosts.macos-ca-trust-install hosts.macos-ca-trust-install.forward c3ed971c7ea91da8bedd93cc37fc26e130153749 S2–S3 用户在正式窗口保存并完成系统授权，新增的根指纹为 2360C698…E5AE7CCC。Admin 的 trustRoot 结果为 1，系统验证和 Chrome 默认校验成功，截图中的域名返回 200。

PARITY module.hosts hosts.macos-ca-trust-install hosts.macos-ca-trust-install.reverse c3ed971c7ea91da8bedd93cc37fc26e130153749 S2–S5 另两张同名根保留，再保存未新增授权请求。非交互错误以外的失败、旧客户端、错误指纹、未绑定临时根和手工证书均不能触发这次图形授权。
