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
