# Tomcat 已安装服务

服务表按真实 `catalina.sh`、版本脚本和核心 JAR 核对精确安装，版本由原版启动器对应的 Java 类给出。当前使用 `JAVA_HOME` 指定的 JDK，或者在可信系统目录、应用软件目录和 SDKMAN 中选择可运行的 JDK。正常应用对 macOS 和 Linux 提供 Unix 入口。Homebrew 版本页仅展示原版对应的软件源。

用户选择版本后可打开自己的 `CATALINA_BASE` 并编辑 `server.xml` 和 `web.xml`。初次从该发行的配置复制到私有主版本目录。运行时用不可变配置快照和相应实例的应用目录。现有文档和部署随停止、换版及回滚保留。当前支持私有 IPv4 高端口 HTTP，端口冲突在停旧服务前返回。启动后需要真实 JVM、监听与 HTTP 就绪，候选失败会尝试恢复上一份运行计划。

两套正式发行的 Rust 协议回归和四个普通窗口覆盖版本、配置、私有 JSP、实际 Catalina 及访问日志、失败恢复和回收。正式站点表中的 Tomcat 主机、Context、WAR、HTTPS 和 Rewrite、静态软件源、外部 `CATALINA_BASE` 授权、Homebrew 实际写入、独立视觉审核及其他平台仍待验。[原版调查](../reviews/tomcat-service-pre.md) · [实机证据](../evidence/macos/tomcat.md)

## module.tomcat · macOS arm64 · IN_PROGRESS

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3，main 已有规则及任务书修改保留。原服务证据按断言复用。新 FULL 计划见 [前审](../reviews/tomcat-pre.md)。旧服务和页面为 DELTA，静态源、目录选择与站点接入为 NEW。

当前 tomcat.catalina-log。Logs.vue 虽接收 access_log，Unix 唯一目标为所选 base/logs/catalina.out。起点普通窗口 9.0.120 JSP 成功后直接进 Log，5 秒内无 tomcat-console-log，出现 Access Log 和 Catalina Output。改用公共 VersionDocuments 单日志页。挂载时按安装项绑定，卸载释放订阅，切换版本丢弃旧目标，Rust 按当前选择和 cursor 校验清空。保留后端访问日志，不新增请求、权限或文件操作。复测命令见[证据](../evidence/macos/tomcat.md)。

日志入口正反断言已在实窗通过。下一包 tomcat.static 与表格。原版 Base._fetchOnlineVersion 和 Tomcat/index.ts 指定 POST 和下载。实查 mac/arm 返回 dlcdn.apache.org 11.0.30、10.1.63、9.0.125。复用 catalog_for（按版本校验 URL，沿用一小时缓存，其他源形状待核），仅 macOS 启用。Packages 持有独立根、运行中传输、收据及目录快照，StaticController 跨页跟踪，卸载前按身份复核，同安装运行时先停，失败不删，其他安装与 profiles 独立。取消与退出由 Transfer 收尾，重扫从已发布目录读取；公共下载与原版取消入口差异待验。行与配置按前审复用公共选项。

tomcat.base / config / installed-foreground-jvm 增量。用户授权对明确选定目录建立归属，并支持回环 HTTPS。原生面板 → picked_service_data_directory，Rust operation 与 files 串行，取消不调用，按 bin 写私有映射，运行快照继续持有原身份，文档按目录身份失效。真实测试初次调用返回 unsupported_capability。原版保护冲突仍保留回环高端口与 HTTP 就绪检查。

tomcat.site 首段 · Sites.edit 提供只读 type=tomcat 且未经 legacyReview 隔离的站点，组合根注入，不放宽 PHP 过滤。Tomcat 操作锁及文件锁持有启动计划，写入前检查每个名称、Context、标记和重复端口。运行目录只消费该计划的 XML、Context、Rewrite 快照，生成失败不停止旧 JVM。原版 ServerXML.ts:226 / Site.ts:221。站点表单保存、证书和系统 hosts 的独立结果仍需验收。

站点写入前审交换。Host/Tomcat/TomcatSiteController.ts 优先运行行，原版 Host/index.ts 对全部行计数，第四站点起验证许可。Sites.edit 私有 revision 事务合并明确的 Tomcat 字段，保留其他类型和未知字段。先准备配置，冲突不提交。提交后仅原运行实例重启，失败保留记录并独立报告；系统 hosts 不绕过已有受控 writer，不直接改系统。原版默认 80/443 与本轮明确保留的高端口约束冲突。

12839597 后的 tomcat.site。按 Tomcat/index.ts:272 和 Site.ts:221 将运行计划中的变更发布到已归属 base，仅触及 server.xml 和带标记的 Context、Rewrite。持有操作、文件和站点修订锁，若站点文档提交失败逆序恢复，遇到并行手改保留手改并报告冲突。用户[确认](../approvals/module.tomcat-site.json)站点提交后进入现有系统 hosts 预览确认。预览由 Hosts 页持有，只在 sync 成功后用保存时的 bin、generation 请求 restartSaved，关闭、助手不可用或写失败时不重启。未授权实测写入系统文件。

站点菜单增量。原版 Host/Tomcat/ListTable.vue 及 Host/Sort/index.vue 管理打开目录、编辑、链接、日志、置顶和排序、删除，双击改名和备注。Host/Link.vue 对 Tomcat 使用 projectPort，而正常编辑表单未设置此字段，保留该原版差异，不替换为业务端口。按 site id 和修订约束 Finder 操作；日志按登记 ID 和域名选取最新轮转项，沿用通用 cursor；排序只改非隔离 Tomcat 行，修订冲突不写，不触发重启。
