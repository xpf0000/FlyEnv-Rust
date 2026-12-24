# Tomcat macOS 独立后审 · 部分复核

2026-12-24，tomcat-independent-post。对照[前审](tomcat-pre.md)、原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3 至 7cc514a34e2eeae84f9afb1a098852a528800730 加工作区（含 base.rs）。复核范围为运行目录清理、跨安装卸载和私有收据。模块仍为 IN_PROGRESS。

## 发现与复测

- **tomcat.installed-foreground-jvm**。旧实现持有 TempDir，运行中移走 temp/run-* 并在原路径放入另一目录，停止会递归删除替代目录。主审保留的 negative 记录停止后读哨兵报 NotFound。现 service.rs 的 Runtime 创建时解除自动清理，记录设备和 inode，启动、恢复、销毁前核对规范路径和身份。独立重跑 selected_external_base_defaults_https_and_replacement，停止后替代目录的 not-owned 仍为 keep。旧目录移走后保留。测试覆盖先替换再停止，verified 与 remove_dir_all 仍为分开的路径操作，未排除两者之间并发改名。
- **tomcat.static / tomcat.base**。原版 AppDir/static-tomcat-B 下可能放着安装 A 选定的 base，仅检查运行 bin 可能误删 A 的数据。现 packages.rs 的 uninstall_confirmed 在公共 remove 的操作锁内、停止之前调用 base.rs 的 protect_bases，双向比较安装目录与全部登记目录和活动计划路径。独立重跑 never_remove_an_installation_containing_another_versions_base，登记 9 的 base 在 10 的子目录，拒绝包含和相等，放行无关 11。该单测直接写映射并调用保护函数。活动计划独有路径、安装位于 base 内、真实旧 AppDir 从确认到停止与删除均待验。既有 static.log 只证明隔离私有安装 10.1.63 的取消、确认卸载和配置保留。
- **tomcat.base / tomcat.installed-foreground-jvm**。初版仅验目录身份，丢失私有 base-owner 复验。现 launch 对私有路径重新调用 documents.rs 的 private_base，比较主版本和 webapps 的设备、inode。恢复外部计划沿用原目录身份。同一 bin 切换到另一目录，写入不存在的 Server 类再重启，测试收到 Restored 且 HTTP 仍返回旧 JSP。切换前绝对路径证书通过 curl --cacert，恢复后未再次握手或核对日志归属。双版本私有启动和恢复通过。收据被改后拒绝恢复仅核过源码，缺专门反例。

## 可复跑证据与边界

macOS arm64，JAVA_HOME 指向 OpenJDK 25，FLYENV_TEST_TOMCAT 依次指定两个隔离解包目录 10.1.63、9.0.120，以冒号分隔。默认命令选到 rustc 1.86.0，依赖版本检查失败。显式指定后独立执行下列命令，单测 5/5，前台 2/2，原 JVM PID 11717、12094，HTTP 55470、55471。与主审临时目录 `/tmp/tomcat-goal.ArlO5c/` 的 guard、fg2 结果一致。临时日志未归档到仓库。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export RUSTC="$(rustup which --toolchain 1.100.1 rustc)"
cargo +1.100.1 test --locked -p flyenv-tomcat --lib
cargo +1.100.1 test --locked -p flyenv-tomcat --test foreground -- --ignored --nocapture
```

初审未决项仍包括固定下载域名和三段版本过滤、旧缓存兼容、无选择时编辑入口、目录变更与延迟重启、旧日志清空、相对证书、多域 SNI、站点同步及同状态整窗对照。上述复测不覆盖这些分支，未作完整签结。

## 增量后审 · 站点、Hosts 和 Homebrew

2026-12-24，0962e780b1e519e984be14c73f32d5c0c7c69018 加工作区。核对前审固定原版、实际 Rust 和 TSX 调用、测试源码及主审保留在 `/tmp/tomcat-goal.ArlO5c/` 的运行证据。本段只读核查，未重跑系统写入。仍为 IN_PROGRESS。

### tomcat.site 与 tomcat.consumers

macOS 组合根注入 Hosts 项目选择器和 Tomcat 注册表。Sites.tsx 经 tomcat.ext.sites 和 saveSite 调用站点存储。store/tomcat.rs 在共享编辑锁内按整表 revision 复核，仅返回 type=tomcat 且无待复核标记的行。保存前用临时目录生成配置，启动时再写到该次运行快照。原版 ServerXML.ts、Site.ts 的持久化结果和陈旧标记清理未在选定 base 重现。查看或复制 base 下的 server.xml 无法得到实际运行的完整站点配置。

siteTest 中 registered_hosts_share_http_and_sni_without_changing_manual_files 通过 1/1。核对 crates/application/tests/tomcat_sites.rs，第四站许可失败时原表字节不变，旧 revision 删除失败，新 revision 删除后重新加入。运行中编辑后能访问外部 WAR。alpha.test 和 beta.test 共用 HTTP、HTTPS 端口，以各自证书验证对应 JSP，外部 /mapped 和 /pretty 改写均返回 External。新增未标记 mapped.xml 后重启失败，旧站仍响应，手写文件和 host.json 保持不变。该测试使用 curl --resolve，未验证系统 hosts、默认无 SNI 证书、自动证书、保存时发生描述符冲突或真实站点抽屉操作。

**未决风险**

- site/xml.rs 的 host 和 secure 重建受管 Host、TLS Connector、SSLHostConfig，可能令原有额外属性及子节点在运行时失效。原版 Object.assign 会保留未涉及的项。应给已有受管节点加入 protocols、ciphers 和自定义 Host 属性，复核运行快照与实际协商结果。手写描述符冲突测试未覆盖这一分支。
- 原版 TomcatSiteSaveOperation 先应用列表，再调用 handleWriteHosts，写入失败保留站点、警告并跳过重启。site/controller.rs 提交后直接对原运行代次 RestartSaved，返回后 UI 才更新。缺少按偏好走已有授权写入流程的结果，不能推断系统解析已生效。
- store/tomcat.rs 每次自动签发传给 leaf 的 previous 均为 None，编辑不复用匹配证书。删除只移除行，未见原版按归属清理自动证书。需检查连续编辑、删除和提交失败后保留的证书及私钥，区分用户文件和应用生成文件。
- 新站点沿用原版 80/443，现有监听保护要求生效端口至少 1024。无偏移时默认值无法保存，保留保护并登记冲突。原版列表的链接、日志和快捷编辑等操作、同状态视觉与 PHP 切回仍未验收。

### tomcat.brew

核对 tests/ui/verify-tomcat-brew.py、brewtest 及 tomcat-brew-{before,install,cancel,remove,after}.png。英文浅色实窗列出 tomcat、tomcat@10、tomcat@9。安装期间切回服务再返回版本页，任务终端仍在。安装成功，执行 libexec/bin/catalina.sh version 得 10.1.63。取消卸载后可执行文件仍在，表格显示已安装。确认卸载后终端成功，文件消失，原行恢复 Install。

只比较 before、after 涉及的配方。tomcat@10 前后均未安装，harfbuzz 从 14.5.1 变为 14.5.1 和 15.2.0 并存。安装终端出现 openjdk 27.0.1.1，前后清单均无此行，已有 openjdk@25 25.0.4.1 不变。卸载终端警告保留配置，复核时 /opt/homebrew/etc/tomcat@10 与 harfbuzz/15.2.0 仍存在。未对这些文件进行清理，未断言全部系统状态复原。真实升级、授权失败、运行中卸载、服务行重扫和其他架构未由此测试证明。

## 证书、XML 和站点抽屉复核 · 2026-12-24

0962e780 加工作区，tomcat-independent-post。核对更新后的代码、测试源码和本机保留的 siteTest、unit4、uisite。本次只复核下列增量。

- siteTest 1/1。自动 SSL 编辑现在传入此前自动签发的站点，测试中签发后同名编辑返回相同记录。删除按旧 revision 读取原行，提交后无重启警告才尝试回收。release_tomcat_leaf 检查新 revision、其他行引用、站点 ID、目录、标记和 CA，逐个删除已核对文件。未运行时删除后证书与私钥消失，同目录 user.txt 仍为 user。未覆盖删除中途 I/O 错误、引用别名或重启失败后的保留。
- unit4 7/7。sync_preserves_host_connector_and_tls_options 对照 ServerXML.ts 的 Object.assign，保留 workDir 的转义、Alias、compression、protocols、ciphers 和 OpenSSLConf，替换旧 Certificate，二次生成相同。修正前述属性丢失反例。未测带局部命名空间的扩展属性和指定协议的实际协商。
- uisite 在端口 56927 的五段 App.tsx 操作均通过，末行 Tomcat add, edit, JSP, cancel and delete verified。核对 verify-tomcat-sites.py，从 Hosts 选 Tomcat Projects，保存 drawer.test，切回 PHP 后打开并取消新增，列表不显示该域名，站点表内容未变。返回 Tomcat 编辑备注，经服务行启动后用 Host 请求得到 Site 5。取消删除保留备注，确认后表为空。请求指定回环地址，系统 hosts 写入流程仍未验。未据此关闭其他开放项。

## 共享文件 L1 影响复核

本次独立复核人 /root/post（tomcat-independent-post）。对照 75bc79e8 至 0962e780 加工作区。仅检查 crates/application/src/composition.rs、src/app/Composition.ts、src/modules/Hosts/Module.tsx、crates/modules/hosts/src/store.rs 引发的摘要失效。两端组合根保留原实例注册与顺序。Rust 新增共享存储和许可引用，store.rs 引入独立子模块。TS 在 macOS 的 Hosts 中提供附加页面工厂，原 PHP 为初始项，切回刷新，草稿和忙碌状态参与切换保护。

逐项核对七个既有行为的原后审、正反向引用及实际调用。14 条摘录和提交均可定位，证据与起点逐字相同。用起点的四个文件内容代入计算，七个原摘要逐一复现，当前摘要按默认脚本提示核对。原 reviewer 字段标识历史审查来源，本次影响判断由本段复核人承担。逐项说明在 [Caddy、RustFS、pgAdmin 与图片压缩](ohmyrust-post.md)、[ClickHouse](clickhouse-post.md)、[MariaDB](frankenphp-composition-post.md)、[MySQL](mysql-post.md)。没有重新验收这些目标，也未据此签结 Tomcat。

## 12839597 后增量 · 站点发布和 Hosts 确认

2026-12-24，tomcat-independent-post。核对[用户决定](../approvals/module.tomcat-site.json)、工作区及主审提供的 unit6、site6、site7、wire7、uisite7。本轮未操作系统 hosts，未签结 tomcat.site。

- **站点文件**。site/files.rs 收集并检查手写冲突，按首行标记计划修改或清理描述符，最后发布 server.xml。保存时在站点修订检查后、host.json 落盘前执行。启动读取存在的站点表时也发布，检查入口跳过持久化。unit6 的 8 项通过，覆盖先创建 ROOT.xml 再遇到 server.xml 内容冲突，逆序移除新文件并保留手改文本。site6、site7 各 1/1，新增和删除 alpha.test 改变所选 base 的 server.xml、mapped.xml、rewrite.config，原生 ROOT 无额外描述符。
- **确认与重启**。site7 验证运行时保存返回对应 bin 和 generation，PID 未变，随后测试直接调用 restartSaved。uisite7 端口 57354 五段实窗通过，新增、编辑和确认删除都进入合并预览后关闭，切回 PHP 取消新增不改表，JSP 返回 Site 5。SystemHosts 只在 sync 提交无警告时回调，Sites.tsx 再查站点 revision 并传入保存时的运行代次。关闭、取消确认、写失败、手动替换和清空不触发此回调。wire7 匹配 82 个 DTO 或枚举、610 个方法。尚无真实受权写入、写失败或运行中关闭预览再验证旧 JVM 的实测。
- **Caddy 影响**。独立比对 caddy.consumers，仅 Hosts/Module.tsx 触及摘要。替回 12839597 的字节可复现原摘要。见[增量复核](ohmyrust-post.md)。更新原摘要后 python3 scripts/check-migration.py 通过。

### 本次代码审查发现，待复测

1. publication.rs 的 apply 到发布时才捕获 base 身份。rollback 仅核路径及文本，created 仅存路径。若已写入的目录移走，同路径新目录放置相同文本，回滚会删除替代文件和空目录。若旧项已删除，回滚可能把旧内容写进替代目录。需绑定准备阶段的目录身份及实际发布文件，逐项验证，保留异主数据并报告冲突。
2. save_private_config 按原文件换行格式重排，Publication 保存的是计划文本。旧 CRLF rewrite.config 更新为 LF 计划后，若 server.xml 再冲突，回滚读取 CRLF 将误判外部改动。还需验证生成的 rewrite.config 超过 documents::read_source 的 1 MiB 上限时，发布前能否避免生成不可再读和不可回滚的文件。
3. controller.rs 在返回重启计划前就释放被删站点的自动证书。若原 JVM 正在运行，关闭预览、写入失败或后续重启失败仍需原计划，证书已删可能使旧 HTTPS 无法恢复。前轮验证只覆盖停机时删除。需在原计划退役后再核验回收，并验证失败时保留。

### 上述三项修复复核 · 2026-12-24

tomcat-independent-post 复核 12839597 后工作区更新及主审 unit8、site8、lint8 日志。unit8 10/10，site8 1/1，lint8 中 flyenv-tomcat 检查完成。下述结论限已覆盖反例。

1. 保存与启动在准备前捕获 base 身份并在发布前验证。Publication 记录父目录和文件的设备、inode，更新实际创建目录及发布后文件的身份。回滚先核对身份，逐项拒绝替换。rollback_refuses_replaced_parent_or_same_content_file 覆盖移走父目录、单独移走文件后放入同文副本，两次回滚均报错并保留副本。原晚冲突回归也通过。检查与文件操作仍分开，未覆盖检查间隙的并发替换。
2. change 按原 CRLF 格式规范化预期文本，按规范化后字节数限制为 1 MiB。rollback_crlf_and_reject_oversized_output 实测 LF 更新后回滚得到原 CRLF 文本，超过上限一个字节的计划被拒绝。测试使用 server.xml 路径，没有覆盖混合换行或大 Rewrite 经过完整站点保存的情况。
3. controller.rs 把删除的自动证书登记到旧 Launch 的 retired 列表。service.rs 在切换和恢复期间持有旧计划引用，RetiredLeaf 在最后引用释放时重读站点表并调用归属检查。site8 运行中删除后私钥仍在，旧 alpha.test 的 HTTP 请求返回原站点，停止后私钥移除，用户哨兵保留。旧计划在重启失败后实际恢复 HTTPS 仍待验。Drop 忽略重读与清理错误，异常时可能留下文件。

未重复执行系统写入，未据此关闭完整站点验收。

## d349d48d..45e8aaa5 · 站点行、访问日志、组控与 MCP

2026-12-24，tomcat-independent-post。对照固定原版 c39c72df、两提交间的 diff、主审保留的运行日志和已提交截图。本轮未修改业务代码或重新运行窗口。结论仅涉及下列增量。

### tomcat.site

- 原版 Host/Tomcat/ListTable.vue 菜单顺序为打开、编辑、链接、日志、排序、删除。SiteRow.tsx 顺序一致。uisite10 端口 57658 六段通过，含置顶后检查 host.json、打开链接框、菜单编辑、停止后访问日志、取消和确认删除。site10 1/1，接口验证置顶结果、陈旧修订拒绝和 PHP 行保留。wire10 匹配 82 个 DTO 或枚举与 612 个方法。revealSite 用提交的 ID 和 revision 解析登记目录，wire 用例只验证缺失目标报错，未实测 Finder 成功、剪贴板或外部浏览器。
- [站点行](../evidence/macos/tomcat/tomcat-site-saved.png)只显示 drawer.test。原版链接文字包含协议和非默认端口，文本与图标都能打开。当前由图标携带实际 URL。未见原有二维码弹层、父子域分组、备注悬浮提示和排序即时滚动。快速编辑只检查 Tomcat 目录中的同名项，原版检查全部站点。双击、跨类型重名、变更失败、拖动排序及焦点尚待验证。[链接框](../evidence/macos/tomcat/tomcat-site-links.png)显示 http://127.0.0.1:undefined/，与 Host/Link.vue 对缺失 projectPort 的拼接一致，无法当作有效链接。
- [日志抽屉](../evidence/macos/tomcat/tomcat-site-access.png)可见 drawer.test 的 GET /index.jsp、状态 200。site10 验证 alpha.test 日志含 /war/index.jsp，删除后旧令牌拒绝。原版 Host/Tomcat/Logs.vue、Log/setup.ts 直接接收不含日期的路径。documents.rs 选择日期文件并回退到 .log，属于可观察差异。未覆盖定位、轮转后清空或取消。
- **日志文件归属仍待处理**。log_target 确认当前 ID 和域名后仅按域名选文件，AccessLogValve 也按域名命名。若 A 删除后 B 复用域名，B 的有效令牌可能读到并清除 A 的日志。游标验证只能证明打开后文件未换。日期过滤只验十位数字或短横线，9999999999 也可能被当成最新项。需用新 ID 复用同域名、旧 JVM 仍运行、同前缀非日期文件及手写 Valve 分别核对，保留原日志。这里是源码风险，未执行破坏性验证。

### tomcat.consumers

- groupFrozen 端口 58181，十段均通过，末行确认完成，日志未出现宿主重建。命名组冷启 9.0.120，Group 9、PID 55293、端口 58189，偏好仍为 10.1.63。停止后侧栏启动 10.1.63，Group 10、PID 55457、端口 58191。再以组切回 9.0.120，Group 9、PID 55634、端口 58189，偏好变为 9。驱动核对 lsof、进程命令、JSP、偏好及旧端口和最终端口连接失败。此前受宿主重建影响的运行不计入。
- 原版 StartupGroupRuntime.ts → ModuleInstalledItem.start → Module.onItemStart 在独占模块停止成功后、fork 启动前更新当前项。Rust 沿用冷启动 startVersion 保留首选，新增 switchVersion 允许切换，Installations.ts 等目标启动成功后才更新首选。冷启动偏好、切换失败时序和偏好保存失败仍有差异或缺少断言。未覆盖托盘。
- mcpcheck 的 tomcat_file_targets 1/1。通过本机 HTTP MCP 调用 get_service_exec_info、list_config_files、list_log_files，核对 bin、七项配置数量和首个 server.xml 路径、catalina.out 不存在且未初始化 base。configRead 后七项均存在，关闭后监听可重新绑定。仅验证单版本默认目录，未实测多安装消歧、选定外部目录和 MCP 控制服务。
- brewupgrade 为共享 PackageCatalogUpgrade 夹具 11/11。核看 unknown、received、known、complete 四帧，均为 Fixture 行，分别显示 0 B、1.0 KiB、25% 和校验 100%。不计为 Tomcat 真包升级、下载或取消实测。未签完整通过。

## 45e8aaa5 后增量 · 二维码、日志隔离与组控偏好

2026-12-24，tomcat-independent-post。核对原版、工作区与主审位于 /tmp/tomcat-goal.ArlO5c 的实测记录。本轮未另行编译或运行界面。以下先记第 11 轮实测的版本边界。

- site11 1/1，clippy11 与 nsh11 完成，wire11 匹配 82 个 DTO 或枚举和 613 个方法。siteQr 按注册 ID、revision 取域名，区分 HTTPS 与非默认端口。对照 Host/Qrcode/Index.vue，预览 240、导出 300，边距一个模块。站点测试覆盖两种 PNG 数据前缀和旧 revision 拒绝，未解码验证内容或实测另存。uisite11 的 58775 实窗七段通过。核看 tomcat-site-qr.png，站点行显示 http://drawer.test:58774，悬停可见二维码和下载按钮。名称、备注按原版区分大小写过滤，子域按最近父域缩进。单行图不覆盖多层站点、展开折叠或跨类型快速编辑。
- 日志按 site-logs/ID 隔离。site11 在另一站点目录放入相同域名的晚日期文件，并在本目录放入 9999999999.log。读取 ID 2 返回本目录实际 WAR 请求。日期检查覆盖分隔符、月份和日期范围，未校验具体月份可用天数。未验证真实复用域名后清空、旧目录历史日志或手写 Valve。第 11 轮生成器重建受管 AccessLogValve，会丢失用户添加的属性，已反馈。
- TomcatHosts 1/1。夹具模拟取消、拒绝、警告，回调次数均为零，成功后为一。SystemHosts 2/2 覆盖读取重试、关闭后晚回执及确认取消保留草稿。均未实际写系统文件，也未通过真实助手触发 JVM 重启。
- consumers11 端口 58823 十段通过。命名组冷启 9.0.120 时首选同步变为 9，Group 9、PID 63349、端口 58847。侧栏启 10.1.63 时首选为 10，Group 10、PID 63508、端口 58849。组切回 9，Group 9、PID 63669、端口 58847。旧端口和最终停机断言通过。冷启动偏好与原版 Module.onItemStart 对齐。已有实例切换仍在新启动成功后才保存，失败时序未对齐。
- 共享扩展 L1。原方案向 ext/flyenv-native/src/lib.rs 新增 Tomcat 保存方法。复核 JSON 转换原 7aff9358 的两条证据仍在，排除新增 14 行后扩展字节与 45e8aaa5 一致。试算更新唯一既有 JsonParse 摘要后，默认检查还要求 B64F4、B64F5、QR4、image-compress.preview、tool.SSLMake.SSL2 和 tool.SSLMake.SSL5 绑定独立计划。未据此补签其他工具。原 JsonParse 后审已恢复起点内容。

**第 11 轮之后的修订。** 复核 ext/flyenv-native/src/lib.rs 和 ohmyrust-post.md 均与 45e8aaa5 无差异，默认 python3 scripts/check-migration.py 退出 0。SiteRow 改在打开保存面板前取得 300 像素 PNG，去掉数据前缀交给已有 exportBase64File。该接口由原生面板选择路径，取消时返回 false，保存成功后定位。建议文件名为 base64.bin，与原版按网址建议 PNG 名称有差异，面板打开后未再次确认站点修订。xml.rs 改为在受管 AccessLogValve 原节点仅替换或补入 directory，保留其他属性和子节点。自定义 prefix 或 suffix 与固定读日志规则可能不匹配。上述最后两处变更仅作源码复核，不复用之前的运行证据判定已验。未签完整通过。

## 2026-12-24 增量复核 · 缓存、原生面板和文档

tomcat-independent-post（/root/post）核对 7d2e3507..c806f7bb、当前 Module.tsx、实窗驱动及原版 renderer 夹具。下列记录取自主执行者的 /tmp/tomcat-goal.ArlO5c，独立检查源码、回执及截图，未另行构建。uiResults 的早期非零轮次保留。configPanel3、quickRun3、documentsZh3、documentsEn4、panelRun3 均退出 0，所列开发宿主 SHA256 前缀 3aef5957cf70。托盘另取 cea01703d346，未把各次运行拼为同一进程。

### tomcat.catalina-log 单项意见

**认可 macOS 单页实现和下列已验路径。权限失败的展示差异仍单列，暂不签结。**

- 原版 c39c72df 的 Tomcat/Logs.vue 以当前 base 的 logs/catalina.out 绑定一个 LogVM。当前 Module.tsx 只挂 server.log，VersionDocuments 取 consoleLog，documents.rs 根据选中实例解析文件。后端 access 独立保留。核对 verify-tomcat.py 与[既有双向记录](../evidence/macos/tomcat.md)，两版 JSP 后有 Catalina 正文，无访问日志分段或编辑器，磁盘保留 GET。新实窗用隔离文件注入轮转，不冒充两版 JVM 复跑。
- documentsEn4 和 documentsZh3 显示缺失时禁用，创建后自动加载，改名并重建后只见 second Catalina record。英文轮手动刷新并定位，Swift AX 核对 Finder 选中路径，取消保留、确认清空。两轮旧文件与访问日志见证字节未变。目检 extended 下 en-missing、中英 rotated、zh-CN-denied 和 empty。左侧定位、清空，右侧搜索、刷新，与[文件工具旧后审](file-tools-post.md)所记用户对模块统一图标组的要求一致。未另点搜索，旧授权只涉及工具栏。
- logResume 1/1。超过 2 MiB 尾读、追加增量、轮转重置、旧 ID 清空拒绝、切换版本后错目标拒绝、切回正确 ID 清零、符号链接读写拒绝并保留目标。web.xml 外部修改拒绝覆盖，重读后提交，server.xml 修订不变。
- documentsZh3 的 000 权限出现顶部唯一通知和正文错误，禁用清空。关闭通知后无第二条任务消息，恢复 0400 后可读，确认清空报错且原文仍在。恢复 0600 后追加、截短均反映到界面。权限切换由测试执行。
- 核实原版 Log/setup.ts:65–81 读失败调用 Tool/index.ts 的 readFileByRoot。固定提交 src/fork/Fn.ts:310–319 对非 Windows 的普通日志仍用 @shared/fs-extra 转出的 node:fs/promises.readFile，仅系统 hosts 另走专用读取。清空写失败在 macOS 直接报错。**没有发现 macOS Catalina 自动提权依据。** 原版二次读取后取 res?.data ?? ''，Rust 保留起点共享错误提示、轮询恢复和身份保护。不能据函数名推导提权要求，也不能把用户未回复当作对差异的批准。

### 其他增量及限制

- cacheFinal 1/1。原版 Tomcat/index.ts 的 server/cache/static-tomcat-版本.tar.gz 按默认 profile 读取，受管 staging 写临时副本，源指纹及文件身份、缓存目录身份复核，发布不覆盖。有效旧包网络 0，破损包回退 14815539 字节，旧字节均保留。符号链接未用，网络收到 131072 字节后取消，再用私有缓存重试为 0。未测复制中取消。原先在 cache 内创建临时目录的方案已撤回，公用 staging 若被外部替换，按路径清理的风险未由此测试排除。scanT 1/1，冷暖均 3 个有效，损坏 jar 后 2 个有效和 1 个错误，修复后恢复 3 个。
- siteResume 1/1。按[用户决定](../approvals/module.tomcat-site-log.json)核实站点 ID 隔离及默认日期轮转，排除 9999-02-29 和其他目录同名文件，旧游标拒清，新游标只清最新文件。自定义 Valve 命名仍未覆盖。quickRun3 双击编辑后与 PHP 的 other.test 同名，恢复原行，未弹 Hosts 预览，登记字节与修改时间不变。与 ListTable.vue 的全类型快编比较对应，Edit.vue 只筛 Tomcat。
- panelRun3 实窗 61028 与 site-qr 图对应。两次取消后目标目录仅有见证文件，确认得到 drawer.test:61027.png，300×300，解码为 http://drawer.test:61027，Finder 选中且登记字节未改。单根原生注册增加独立 TomcatPanel，图像来自站点 ID 和 revision，网址只供建议名，覆盖前轮 base64.bin 差异。面板停留期间再修改站点、拒写和覆盖未测。trayRun 隐藏主窗仍取得 Group 10，托盘停止后端口 60625 释放。
- configPanel3 对 server.xml 分别两次取消打开及保存，导入后导出草稿、载入默认再导出，apache-custom.conf 逐字节匹配，源和两份配置未改。Module.tsx 给两个 XML 页共同传 apache.conf，export_config 拼接 -custom 并由系统追加扩展名，对应原版 Conf/setup.ts:206。未重复验证 web.xml 面板。
- 原版夹具改为按 Fn.ts:406 的 fetchPathByBin 展示安装根，PATH 仍匹配 bin。originalFixed 与 framesFinal（61093，两段通过）对照 1200、1440 展开和 800 折叠截图。两行版本、七列、主版本环境标记与右侧操作位置对应，1440 可见完整安装根，窄窗路径省略。keepColumns 保留窄窗列，实窗滚动断言 Alias 移动而 Service、Action 偏移不足 2 点。原版夹具侧栏仅一个模块，原生为完整侧栏，base 路径、编辑图标有差异，不作像素一致结论。

本轮仅认可上述观测，不替代权限差异决策、其他待验项及整目标验收。

### 2026-12-24 运行中保存与启动失败补验

/root/post 对照 verify-tomcat-consumers.py、[实测记录](../evidence/macos/tomcat.md)、两张失败截图和同一临时根的 uiResults。宿主摘要前缀 3aef5957cf70，未重跑。

- failedService 退出 0。61166 被占时仅一条顶部错误，关闭 1.5 秒后未见重弹。释放后 PID 11448 返回 Group 10。核对监听进程发行目录和临时 profile 后发送 TERM，页面底部显示退出 143，两类消息计数均为零。重试 PID 11601 返回同一 JSP，显式停止释放端口。退出提示语义仍待核。
- runningConfig 首轮等待 web.xml 5 秒超时，退出 1。runningConfig2 退出 0。未改保存后 1.6 秒检查 mtime 未变，12899/61264 仍服务。改连接器后通知范围覆盖 web.xml 标签，关闭后切页成功，未证明这是首次超时的唯一原因。server.xml 与草稿一致，web.xml 字节不变，旧端口关闭，13008/61272 返回 Group 10，停止后释放。未验证连续编辑或重启失败。
- 两段与原始观测相符。清单中 tomcat.catalina-log 记 IMPLEMENTED，权限错误展示差异为 OPEN，符合上次限定意见。上述补验不构成整目标签结。

### 2026-12-24 · tomcat.catalina-log 单项签结

tomcat-independent-post（/root/post）核实[用户决定](../approvals/module.tomcat-catalina-log.json)与前审目标、行为、范围及清单引文一致。原版 macOS 普通日志重读未提权。用户明确选择“保留 Rust 的错误提示、禁用清空和恢复后自动重读”，上文权限差异的待决项已解决。该决定仅覆盖本项。

复核单页版本绑定及共享日志组件。读取失败时记录错误并禁用清空，轮询恢复后重读，同一错误不重复通知。沿用[双版本实测和回归](../evidence/macos/tomcat.md)及上文 documentsZh3、documentsEn4、logResume 的逐项复核。两版 JSP 后直接显示 Catalina，访问日志仍独立记录，缺失、轮转、Finder 定位、清空取消、旧游标和跨版本保护、权限失败与恢复均有对应证据。本轮未重跑，macOS 本项 VERIFIED。其他平台及整目标未签结。

PARITY module.tomcat tomcat.catalina-log tomcat-independent-post APPROVED 326f58bdc6a9d161ec47ff39f3479746edcd60f933cffda5d06883abe98fcc4b

### 2026-12-24 · 服务监测接入的影响复核

tomcat-independent-post（/root/post）复核 cc14ae39 后的 Module.tsx。ownedServiceControls 接管侧栏、组控及状态监测，过渡中拒绝组控，停止超时后仍能从侧栏发起停止。服务监测与页面留存现包括 starting、stopping。VersionDocuments 的选中实例绑定、consoleLog 目标、工具组、错误恢复和确认清空均未改。按用户决定移除启动 HEAD 后，noheadT 中双版访问日志提前检查失败，nohead2 在停机后读到两版 GET 且无 HEAD。此处是访问日志补验，Catalina 单页仍沿用上文 documentsEn4、documentsZh3 和 logResume。本项 APPROVED，原摘要前缀 79b120255b86，已按门禁刷新唯一签名。未重跑业务，未签收服务过渡或静态安装。

2026-12-24，tomcat-independent-post 复核 documents.rs 的 access_log_date。仅 site: 分支调用，四位年份和两位日期解析失败时返回 false，月份与闰年规则未改。console 标识仍指向 catalina.out，沿用 documentsZh3、documentsEn4 和 logResume。本项续签，前次摘要前缀 d40585ce42d6，未重跑业务。

2026-12-24，tomcat-independent-post 复核 ddadf01a 后的 Module.tsx。仅服务表状态副本隐藏 Tomcat exited 诊断，未改后台状态。日志读写错误仍由 LogView 单独通知，文件身份、轮询及清空保护不变，原单页证据有效。本项续签，旧摘要前缀 742778b25d81。未重跑业务或签收退出交互。

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

messages.error TC10 中文拒读截图仅一处顶部错误，清空禁用，关闭后两轮未重弹。恢复读取后可再操作。

logs.rotate TC26 核对缺失、追加、截断和改名重建后的读取及 Finder 定位。logNew 的 100 MiB 和 UTF-8 边界属共享日志测试。
