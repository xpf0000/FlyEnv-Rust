# Java 工具链与项目

- 已安装表发现 JDK bundle、SDKMAN、系统 JVM、自定义路径以及包管理器和 PATH。JVM 由绝对路径识别。同版本的两份发行保留为独立选择。
- 运行项目时固定 JDK 的 `JAVA_HOME`，PATH 优先选择同一安装，每个项目拥有独立命令、环境、端口、日志和进程组。运行前重新核对该安装的版本。
- Tomcat 和 Java 项目共享真实 JVM 的版本解析与探测环境。Tomcat 原有 JDK 选择顺序和服务监管继续由其 provider 管理。
- SDKMAN 管理操作、静态 JDK 发行、系统版本库、Maven、IntelliJ 和旧数据导入继续迁移。非 macOS 实机待验。

[原版前审](../reviews/java-pre.md) · [真实 Java 项目](../evidence/macos/java-projects.md)
