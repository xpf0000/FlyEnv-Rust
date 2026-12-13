# Gradle 前审

runtime_first 先独立调查固定原版，再核对 [GRD1–6](../modules/gradle.md)。服务页与版本页分开，禁止复用 Maven 组合页额外带入 Local。SDKMAN 的空态与四列，以及原版复制命令指向 Maven 的问题已补入。MCP 可查和安装，无生命周期入口，随公共 MCP 联验。

本机隔离 HOME、GRADLE_USER_HOME、JVM user.home 与临时目录，已有 SDKMAN 的 Gradle 8.12、9.4.1 分别执行 --version 成功，JVM 21.0.2。原版服务返回 42 条，均为官方 distributions/gradle-版本-bin.zip，两段版本常见。9.4.1 实查 Content-Length 137878901，超过现有 128 MiB，单独声明包限额。校验官方同名 .sha256，兼容 bin/gradle 子目录，不扩大其他来源或包的大小限制。本阶段未执行软件构建。
