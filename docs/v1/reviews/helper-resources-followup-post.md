# 帮助程序受保护资源定点复审

## 结论与取证边界

**OPEN。** 上轮的 Tomcat 新签发后未调用系统信任、Linux 普通站点复用的来宾断言过时、Linux 和 Windows 没有系统 hosts 定位按钮三项，当前分别已有正式接线、改后实测和三平台固定目标调用。仍发现 Tomcat 重建配置时遗漏其他自动站点缺失证书的恢复。Windows 原机授权、三平台定位效果及真实 Tomcat 系统信任尚未闭合。

- 2026-12-28。两仓复核 `git status --short --branch`、`git rev-parse HEAD`。原版干净 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加当前工作区。按[前审](helper-resources-pre.md)和[前次后审](helper-resources-post.md)追溯。原版路径省略 `src/`，下文后端 hosts 路径相对 `crates/modules/hosts/src`。`/tmp/flyhelper.start` 中已有的 Hosts、Tomcat、Wire 等改动无法只凭路径归入本轮。
- 在两仓分别查入口、消费者、失败结果和历史断言。从 Rust 起点查 `git diff a8715b64`、`git ls-files --others --exclude-standard`，另读未跟踪的 `reveal.rs`、Linux / Windows 证书与权限模块、平台脚本及测试。以当前工作区为准，不把相邻模块的成功当作本项实测。PHP 和其他受保护读写继承上轮 OPEN，由独立包另审。
- 本人只读源码、日志、合同与四张同状态截图，未启动构建、GUI、授权或系统操作。下文短名均为实现者提供的 `/tmp/flyhelper-短名.log`。区分正式接线、隔离断言、真实 OS 状态与尚未验证的组合。

## CA-02 / CA-03　Tomcat 新签发与未闭合路径

### 显式编辑的系统信任已接线

1. 原版 `fork/module/Host/index.ts:229–236` 对 Tomcat 添加或编辑先验证，再 `Host/Host.ts:95–117 updateAutoSSL`。SSL 和自动双开，原自动值、主名加别名、证书或密钥字段或文件满足重签条件时调用 `Host/SSL.ts`。缺任一路径不能继续。`render/components/Host/Tomcat/TomcatSiteSaveOperation.ts:25–74` 防重入，持久化后更新列表、等写 hosts，再按先前运行态重启。同步失败保留已保存结果并阻止重启。删除按拥有者清理受管证书，历史见原仓 `361e0a02`。
2. `src/app/Composition.ts:138–141` 目前仅在 macOS 注入站点页的 `createTomcatSites`。`src/modules/Tomcat/Sites.tsx:82–106` 先检查 busy 和删除确认，新增或编辑且双开才发 `trustCertificate:true`。`Wire.ts` 和 `contract.json` 各自声明可选布尔请求与可选 `certificateError` 返回。`crates/modules/tomcat/src/site/controller.rs:31–42,77–151` 再验动作和双开，旧请求缺字段默认 false，前端不给证书路径或指纹作为信任目标。
3. 控制器持有 operation 和 files 锁确定分发、运行代次、校验与配置快照。`crates/application/src/composition/tomcat.rs` 的 Registry 经 `store/tomcat.rs:73–166` 保存 XML 和注册，失败走发布回滚。`LeafProfile::Tomcat` 使用该行小写 SNI 名，保留旧别名数据但不把它们当成 Tomcat 的签发名。只有 staged 叶在提交后得到 `issued=true`，复用或删除不触发。Mac 新叶补 AKI，现有正常 Tomcat 叶无须为此强制换代。暂存失败不继续授权。
4. 登记成功后，Rust 已先尝试 DNS 刷新并另存 warning。释放两个 Tomcat 锁，只有 issued 与显式请求同在才调 `Registry.trust_issued` → `Sites.trust_tomcat` → `certificates/trust.rs` 或 `linux_trust.rs`。`store.rs:834–879 registered_for` 在登记锁下检查 revision、ID 唯一性、type=tomcat、数字 ID、无待复核旧记录，再按单一 SNI 名进入 `certificates/registered.rs`。受管代次、标记、密钥配对、实际链、127.0.0.1 和 DNS SAN 都要相符。Web ID、外部保留对、冲突 ID 或已变登记不能借此指定根。没有把任意路径或脚本作为 Helper 参数。
5. 信任错误走 `certificateError`。UI 收下新快照、关编辑器，独立通知已保存但系统信任未确认，继续走 sync。原运行中且同步无警告才带原 bin 和代次请求重启。单独的信任失败没有转成 hosts 失败，不回滚已保存站点，也不会重放保存。Rust 删除保留 `release_tomcat_leaf` 的旧代次与其他引用保护，运行中的站点保留到旧启动记录释放。没有随删站移除共享根的路径。
6. 与原 `Host/SSL.ts:90–100` 查库、缺失导入之后才签叶的时机不同。Rust 沿用先登记再按真实证书身份授权的存量保护。拒绝可留下已保存的叶和部署，原版类型化授权错误会阻止本次签发。这是可见差异。原版覆盖主名和别名，新版 Tomcat 限单一 SNI 名，旧别名仍在登记中。Mac 新签发使用 AKI，不能据此推断旧叶全部通过严格客户端验证。

**平台范围。** `crates/application/src/composition.rs` 的 Tomcat Registry 只在 Unix 注册。Linux 有后端扩展，正式站点页没有注入 Tomcat 选择器。Windows 没有该 Tomcat 注册。对此不作“三平台 Tomcat 已可操作”的结论。Tomcat 表单 `Sites.tsx:196` 仍采用窄窗 width−20、p-4 与通用关闭回调，未像普通表单明确过滤遮罩。原 `Host/Tomcat/Edit.vue:5–31` 为 500px、禁遮罩关闭、p-3 包 p-5，二者均没有普通 SSL 问号。普通页截图没有覆盖 Tomcat 关闭、忙态、错误通知或重启。

### 新定位的遗漏　其他站点私钥缺失时的 XML 重建

原版 `fork/module/Tomcat/index.ts:154,288` 在启动和保存后均调 `ServerXML.ts:272–288 reconcileTomcatBase`。它逐一检查所有双开的 Tomcat 行，`updateAutoSSL(host,host)` 在文件丢失时仍可进入签发和信任流程，最后再过滤 TLS。Rust `store/tomcat.rs` 仅处理本次编辑行。`crates/modules/tomcat/src/service.rs:99–108` 启动读取现有列表，保存时控制器同样走 `site/mod.rs:214–230 prepare` → `site/xml.rs:226`，只有两个文件都存在才纳入 TLS。没有找到全量补签。起点也有该条件，本轮修复单站信任尚未覆盖它。

**反例。** 在隔离实例创建双开的 A 和 B，移走 A 的受管密钥，保留根、B 的密钥及手工证书。只编辑 B，另用独立快照直接启动 Tomcat。逐个检查 A 的证书对、登记、XML 中 A 的 SSLHostConfig、A/B 各自 SNI 握手以及信任操作记录。当前 A 可能失去 HTTPS。`ca126` 测的是重新编辑 A 本身，不能捕获这条分支。不得由启动重建的事实推定可给未授权根或非交互调用新增系统写入。恢复受管文件与系统授权需要分别遵循现有归属保护。

**已复现。** `tomred132` 新增 `certificates/registered/tests.rs:361 tomcat_sibling_repairs_follow_the_deployment_transaction`，站 80 丢钥后新增手工站 81。回调要求新密钥路径区别于已移走路径，`:376 assert_ne!` 实际两者相同，测试失败。后续回收、重试成功和不为手工站取得授权的断言尚未走到。本次截止于该反例，修复和重新验证保留 OPEN。

### 实测边界

- `ca126` 的 14 项证书和 5 项 Tomcat 站点测试均过。`certificates/registered/tests.rs:295` 包括 XML 回调拒绝后保持旧 revision、新增产生 issued、Web 与 Tomcat 身份不能混用、错误版本、复用无 issued、丢钥后重新编辑才产生 issued。该测试调用保存和重验，未执行系统写入。
- `tomcat126` 正式应用桥两项通过，含导出保护和 `registered_hosts_share_http_and_sni_without_changing_manual_files`。`crates/application/tests/tomcat_sites.rs:52–62,152–189` 使用临时数据根和本地 Tomcat，拒绝对象、字符串、null 的信任参数，显式 true 后生成受管对，原样编辑不变，无效手工切换保留旧 XML 和文件。后续 HTTP/SNI 测试还使用 `curl --cacert` 与手工对。隔离根未登记对应守护进程时 `split_dns/certificate.rs` 选择 Isolated，返回 None，`trust.rs` 可正常结束。因此没有 `certificateError` 不能证明系统信任。停用 `trust_issued` 后若这些测试仍过，应再有受控调用计数和拒绝返回的控制器反例。

## CA-01 至 CA-04　普通站点复用和授权

**调用门槛。** `src/modules/Hosts/Page.tsx:561–575` 中三平台自动开关与 Caddy 平台条件分开，手工证书对仍由表单负责。`Module.tsx:186–223` 的显式保存把双开意图送入 `saveSite`，Windows 由 `Composition.ts` 提供 certificate 回调。开关值只表示允许，复用时 UI 仍可发送 true。`store.rs:1054–1079,1258–1288` 依据原登记的自动记录判断，只有 `leaf.staged.is_some()` 且新路径属于该站，才为整次保存指定至多一张受管叶。`module.rs` 的 Unix 路径同时要求意图和该 ID，Windows `prepare` 同样短路。由此可得普通复用不会发出系统查库或导入请求。可保留的外部父站不指定根，新建 park 子站可以。缺文件、换名或需升级的旧 Mac Web 叶可重新签发。仅把草稿证书字段清空未必触发，Rust 还看已保存的旧对。

原 `Host/Host.ts` 在无变更时不查库，故此次收窄有原版依据。但 [Mac 既往验收 S2](../evidence/macos/hosts-ssl-dns/README.md) 中旧 Rust 对已签却未信任的站点也可通过原样重存补信任。现在普通保存不会重试，失败提示 `lang.ts` 改为从问号定位或复制安装命令。拒绝后的处理与原版签发前失败仍有差异。MCP、phpMyAdmin 等未显式授权调用仍按前审边界，不据此判断其独立迁移已完成。

| 平台 | 正式路径、错误和限制 | 当前结果 |
| --- | --- | --- |
| macOS | `certificates/trust.rs` 先验真实 DER 信任，`split_dns/certificate.rs` 只用匹配登记的 Helper。固定 PID、固定公开根，检查原有策略。仅收到已认证的特定非交互错误且复验同一导入与绑定时才给出系统图形授权。不明结果独立复验，不重放。沿用 `docs/v1/migration/site-certificates.json` 的用户授权范围，不扩大到其他根或机器 | `ca126` 的 Mac 信任判定、精确查询、一次导入和授权条件通过。历史真实普通站点结果见 S2–S3。本轮普通页截图没有导入，Tomcat 独立目录运行也不构成真实钥匙串写入 |
| Linux | `split_dns/linux.rs` 与 `certificates/linux_trust.rs` 验受管根、策略、版本、UID 和 PID，`host.sslFindCertificate` 以固定目录、CN 和 DER 指纹查询。只对确认为缺失者重验登记后 `sslAddTrustedCert`，以固定文件和同一指纹导入，随后重读系统生成包。Helper 缺失时普通 save 返回已保存和维护提示，禁止重复提交。`helper-go/linux_site_ca.go` 检查目标锚，防止覆盖无关文件 | `suite129` 真实来宾已弥补上轮旧日志的断言缺口，见下文。未实测 RHEL 工具路径和 Tomcat 证书导入 |
| Windows | `certificates/windows_trust.rs` 限默认根，准备随机 ticket，绑定登记 revision、ID 和指纹。`SiteCertificates.ts` → `WindowsController.certificate` → `trustSiteCertificate`，只允许派发前 `windowsCertificateChoice` 继续一次。取消、离开、身份变化和未知结果不重放保存或导入。`crates/application/src/windows_privilege.rs:336–397` 首次普通查询不探测令牌，权限拒绝才分流。机器写使用当前提升令牌或经选择的 UAC / Helper。`windows_helper/{certificate,health}.ps1` 与 `helper-go/site_ca_windows.go` 对同一 DER 操作 LocalMachine/Root | `ca126` 覆盖签发、外部 PKCS#1、混用拒绝、查询错误、派发前选择及失联回读。`cross130` 记录 dev 检查完成并有警告，不能证明 UAC、Helper、系统证书库或文件管理器的真实结果。`wui113` 为 Mac 上 Windows 状态夹具，`ps115` 为内存库，仍按[Windows 待验](../evidence/windows/helper.md)标记 OPEN |

**来宾结果。** `suite129` 对应[离线 Linux 客户机](../evidence/linux/helper.md)，`crates/application/tests/helper.rs:318–399` 在原先无锚的临时系统中先省略信任参数保存，再显式原样保存，证书路径未变、锚仍不存在。增加 renewed.helper-ca.test 后得到新叶，公开锚字节与本地根相同且不含私钥。系统 `ca-certificates.crt` 加 `openssl verify -verify_hostname` 成功。再保存不换叶，删去新增别名后锚 inode 未变。日志 `linux_guest_site_automatic_certificate_trust ... ok` 且 `GUEST_DONE status=0`。此证据与 `ca126` 的 `automatic_leaf=None` 等断言互补。锚未变化本身不能证明零次只读查询。另有 Linux Tomcat 86 端口 HTTP 200，未触及此处的 TLS 认证。

**对外合同。** `wire127` 的 84 DTO/枚举和 646 模块方法匹配，拒绝多种漂移。Hosts、Tomcat 的新可选字段不能替代发布和回执。`helper-go/contract/helper-contract.json` 和 README 保留原签名，nativeVariants 明确 Linux 查询 execResult、Windows 查询 boolean，固定参数均为三项，导入均回 boolean。`host.trustSiteAuthority` 是起点已有的 Mac 扩展。未从新入口发现非固定特权目标、正文泄露给选择窗、无依据的安装探测导入或未知结果重放。

## IO-04　系统 hosts、应用映射和公开根定位

| 原版触发 | 当前触发和固定资源 |
| --- | --- |
| `render/components/Host/Hosts.vue:23–34,125–128` 里的文件夹按钮调用 `shell.showItemInFolder(configpath)` | `src/modules/Hosts/Module.tsx:470` 已取消仅 Mac 注入。`SystemHosts.tsx:144–155` 用 `hosts-reveal` 调 `revealSystemHosts({})`。与保存、预览、同步分别执行，busy 时禁用 |
| `Host/Index.vue:202–205` 的更多菜单打开 app.hosts.txt | `Module.tsx:385–391` 三平台 `site-show-mappings` 调 `revealSiteMappings({})`，`store/catalog.rs:113` 先验证当前应用根中的 app.hosts.txt。不会为定位额外生成文件 |
| `Host/SSLTips/index.vue` 显示文件和复制命令 | `SiteSslTips.tsx` 三平台呈现两按钮，`revealSiteAuthority({})` 和 `siteCertificateAuthority({})` 取受管公开证书。还未生成或文件不合要求时阻止无依据的定位和复制，保留起点保护。命令仅写剪贴板。Mac 使用绝对命令和引用，Windows 为 certutil，Linux 固定目标加 .crt，和旧版缺后缀文本有别 |

- `module.rs:110–112,521–529,585–602` 使用拒绝额外字段的 Empty。Mac `links.rs:131–142` 用 `/usr/bin/open -R` 并检查退出结果，系统目标 `/private/etc/hosts`。Linux `reveal.rs` 调 `/usr/bin/xdg-open` 打开 `/etc/hosts`、预览或公开根的父目录，不能保证选中文件。Windows 由 `GetSystemDirectoryW` 取系统目录，拼接 `drivers\etc\hosts`，使用其父目录下 Explorer 的 /select, 参数。Linux 和 Windows 返回的是子进程启动成功，之后等待回收，未把退出失败传回。三项定位没有触发读写授权。
- `crates/application/tests/wire/hosts.rs:174–180,219–220` 真实反例为强传 path 失败，正常 true 是合同样本，测试明确不打开 Finder。`suite129` 的 `linux_guest_hosts_startup_and_switches` 覆盖实际同步和开关。系统 hosts 的写入仍走各平台原有确认和身份校验，Windows 仅在普通打开被拒后进入专门授权，具体边界见前次后审。不能把自动同步、固定目标拒绝或合同样本当成定位实测。
- 入口已补齐。原系统编辑器底部按钮组与 600ms 提示，新版标题栏图标、预览分栏和独立确认仍有存量差异。三平台需从正式页面分别点击系统文件、映射和根证书定位，观察选中目标、缺失时提示、切换页面后迟到结果、未知回执以及是否零写入、零授权提示。

## CA-01　同状态截图复核

直接查看 [原英文](../evidence/macos/hosts-ssl-dns/original-ssl-en-help.png)、[原中文](../evidence/macos/hosts-ssl-dns/original-ssl-zh-help.png) 和 `/tmp/flyhelper-ssl130/native-help-{en,zh}.png`，结合 `ssl130` 真实 App.tsx 的控件框。四图均是普通站点 SSL 与自动开关打开、HTTPS 端口 18443、问号浮层展示两项操作。原英文/新版英文为 2400×1600，原中文/新版中文为 1600×1600。按二倍图换算逻辑点，下表原图和外框数值为近似读数。

| 对照 | 肉眼与记录 |
| --- | --- |
| 英文浅色 1200×800 | 浮层左约 660、宽 480、高约 363，两图相符。标题、四段正文和两按钮相同，正文换行基本一致。新版内容框 x=673，宽 454，两个按钮同在 y=334、高 24。箭头、阴影、字重和按钮宽度仍有细差 |
| 中文深色 800×800 | 浮层左约 199 → 196.5，宽 480，高约 229。新版内容框 x=209.5，宽 454。两按钮高 24、宽各 72。字重与 FlyEnv-Root-CA 断行、第二段换行不同。内部端口标签原图 Port、新图“端口”。不能称整窗像素相同 |
| 共通 | 由 `ssl130` 得新版两开关均为 40×20，顶部 y=335 和 379，相距 44。问号点击区 24×24，图标 12。浮层与两个按钮未隐藏或裁切。外围侧栏、搜索框、遮罩和部分非证书控件存在差异 |

新版图摘要 SHA-256 依次为 `02a4779ffba1d7a1c56dd5b7efe4d80d3fa8e908cfd0a1a96cdf3b5a555e7314` 和 `909db231596081ea8dca89ffe82e336abd78a448c5717118e5ee70ac66c08b4e`。`lang.ts` 与 `SiteSslTips.tsx` 目前恢复原版统一说明，Linux、Windows 也显示提及钥匙串的旧文本。命令按平台生成，不能把统一文案当成 Windows 钥匙串实现。悬停有原版两操作，按下固定后仍有 Rust 起点的额外路径复制和仅 Mac 诊断。新截图只证明 Mac 悬浮状态，未证明按钮副作用、键盘交互、Linux / Windows 实机视觉、Tomcat 与授权错误状态。

## 下次复验

1. 在独立数据目录运行 `cargo test --offline --locked -p flyenv-hosts --lib tomcat_sibling_repairs_follow_the_deployment_transaction`。先观察配置拒绝后临时新对被回收、站点登记与手工对不变，再成功提交后重新检查 A 的新路径、身份及 B 未获得系统授权。另验服务启动重建，避免只修保存。对授权中换证、控制器拒绝或丢回执、DNS 失败、运行代次变化逐一核调用次数和最终 UI。
2. 在已准备隔离分发、JAVA_HOME 和 FLYENV_TEST_TOMCAT 的 Mac 测试配置中使用 `cargo test --offline --locked -p flyenv-application --test tomcat_sites -- --include-ignored`，独立区分手工信任文件和系统默认信任。按 Linux 证据页重建当前工作区 guest，验证 SSL 和 hosts，不将 HTTP 端口探测复用作 TLS 证据。
3. 复核 `python3 scripts/check-wire.py --self-test` 和真实窗口。用受控 Windows 实机区分普通访问、已提升、UAC 和 Helper，覆盖拒绝、失联和切换用户。三平台均追踪系统文件管理器、公共证书与无关文件的前后结果。系统级信任实测需限于既有授权根或隔离可还原环境。
