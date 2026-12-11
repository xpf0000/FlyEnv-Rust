# Tomcat 已安装服务

服务表按真实 `catalina.sh`、版本脚本和核心 JAR 核对精确安装，版本由原版启动器对应的 Java 类给出。当前使用 `JAVA_HOME` 指定的 JDK，或者在可信系统目录、应用软件目录和 SDKMAN 中选择可运行的 JDK。正常应用对 macOS 和 Linux 提供 Unix 入口。Homebrew 版本页仅展示原版对应的软件源。

用户选择版本后可打开自己的 `CATALINA_BASE` 并编辑 `server.xml` 和 `web.xml`。初次从该发行的配置复制到私有主版本目录。运行时用不可变配置快照和相应实例的应用目录。现有文档和部署随停止、换版及回滚保留。当前支持私有 IPv4 高端口 HTTP，端口冲突在停旧服务前返回。启动后需要真实 JVM、监听与 HTTP 就绪，候选失败会尝试恢复上一份运行计划。

两套正式发行的 Rust 协议回归和四个普通窗口覆盖版本、配置、私有 JSP、实际 Catalina 及访问日志、失败恢复和回收。正式站点表中的 Tomcat 主机、Context、WAR、HTTPS 和 Rewrite、静态软件源、外部 `CATALINA_BASE` 授权、Homebrew 实际写入、独立视觉审核及其他平台仍待验。[原版调查](../reviews/tomcat-service-pre.md) · [实机证据](../evidence/macos/tomcat.md)
