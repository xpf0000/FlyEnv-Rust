# Java 项目正常窗口验收

macOS arm64，两套真实工具链是 Oracle 21.0.2 和 Homebrew 25.0.4.1。隔离 SDKMAN 目录指向各自的真实安装。普通 Go/Java 项目基座通过当前安装列表返回两个 JDK 的完整路径，随后在 Java 项目详情分别绑定。

1. 两个目录含空格。每个项目从界面登记自己的命令、端口与环境文件。启动时应用及项目文件都提供失效的 JAVA_HOME。一项启动不需要另一项停止。
2. 两个实际 JVM 同时处理本机 HTTP。响应包含选中的版本、实际工作目录、独立变量和对应 JAVA_HOME。PID 68023、68056 分别持有 54666、54667，界面 PID 与监听身份一致。
3. 界面读取第一项目实际日志。停止第二项目后第一项目仍由原 JVM 响应。停止第一项目，重新打开窗口，原登记与版本绑定等同。再次启动和关闭后两个端口都已回收。
4. 用例覆盖同版本但不同路径的两份 JDK、无关工具的版本文本拒绝。两套历史原版用例也已复跑。Tomcat 改用同一版本身份解析后，以实际 9.0.120、10.1.63 及 Java 21 再跑，两个真正的 JVM 分别处理 JSP，错误候选恢复与最终端口回收通过。
5. Java 的 Rust 测试、12 段原生窗口步骤、架构运行时及反例、100 个模块方法的 wire 检查、NSH 和相关库 Clippy 通过。

```sh
python3 tests/parity/verify-original-java.py --java-home JDK21 JDK25
cargo test --locked --offline -p flyenv-application --test java
python3 tests/ui/verify-java-projects.py --java-home JDK21 JDK25 --screenshots-dir OUTPUT
```

独立实现后审、原版同数据截图、正式 SDKMAN/Maven 操作与非 macOS 验收继续进行。

[JDK 安装列表](java-installed.png) · [两个真实运行项目](java-projects-running.png) · [日志](java-project-log.png)
