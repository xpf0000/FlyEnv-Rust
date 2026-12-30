# Java 工具链与项目

- 已安装表发现 JDK bundle、SDKMAN、系统 JVM、自定义路径以及包管理器和 PATH。JVM 由绝对路径识别。同版本的两份发行保留为独立选择。
- 运行项目时固定 JDK 的 `JAVA_HOME`，PATH 优先选择同一安装，每个项目拥有独立命令、环境、端口、日志和进程组。运行前重新核对该安装的版本。
- 编辑器入口沿用 IntelliJ 注册。旧版安装由版本迁移按已有 Java 路径和旧式版号核对。未在日用 IntelliJ 打开真实项目，也未用个人历史数据做覆盖性迁移。
- Tomcat 和 Java 项目共享真实 JVM 的版本解析与探测环境。Tomcat 原有 JDK 选择顺序和服务监管继续由其 provider 管理。
- SDKMAN 操作、静态发行、Homebrew、MacPorts 和 [Maven](maven.md) 同属 Java 的版本与工具入口。实际探测覆盖 Microsoft JDK 21.0.13.1 和同版本的 Temurin、Zulu 21.0.8，另核对失联目录、安装来源和删除确认。真实 SDKMAN 在私有副本操作。未对日用系统包进行安装或删除，非 macOS 实机待验。

[原版前审](../reviews/java-pre.md) · [真实 Java 项目](../evidence/macos/java-projects.md) · [本轮逐项验收](../evidence/macos/language-runtime/java/checks.md)
