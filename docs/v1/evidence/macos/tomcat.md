# Tomcat 两套发行的正式服务

macOS arm64，产品从 `1507034` 合入主线。Apache Tomcat 9.0.120 和 10.1.63 的官方归档先核对 SHA-512，再解包到测试目录。普通窗口分别用 Oracle Java 21 和 Homebrew OpenJDK 25。历史原版测试、实际版本和下载来源见[前审](../../reviews/tomcat-service-pre.md)。

生产 Rust provider 用实际 Java 21 与两套 Tomcat 运行独立 JSP。端口 49451 和 49452，记录首批两个可用 JVM 47484、47599。真实新候选含一个无法加载的 Server 类，失败后上一代 JVM 重启，原私有 JSP 可读。另留住候选回环端口，重启请求拒绝，旧 PID 和 HTTP 响应保持。应用所有者重开、访问两个目录的独立 JSP、最终确认端口回收。实际用例 1/1，6.91 秒。

四个普通窗口经过选择、`CATALINA_BASE`、保存 `server.xml`、打开 `web.xml`、真实 JSP、 Catalina 输出与诊断。实际窗口首次 9.0.120 JVM 50032、HTTP 50288，10.1.63 JVM 50173、HTTP 50289。正常窗口停机后检查实际访问日志并关闭端口。使用各自的 JDK 重开，两份 JSP 仍返回各自 Tomcat 版本。复跑退出 0。第一轮窗口夹具将数字零直接交给 NSH 谓词，改为显式布尔判断后通过，产品代码未随此修正改变。

```sh
JAVA_HOME=JDK21 FLYENV_TEST_TOMCAT=TOMCAT9:TOMCAT10 \
  cargo test --locked -p flyenv-tomcat --test foreground -- --ignored --nocapture
python3 tests/ui/verify-tomcat.py --archive TOMCAT9_ARCHIVE TOMCAT10_ARCHIVE \
  --sha512 SHA512_9 SHA512_10 --java-home JDK21 JDK25 --screenshots-dir OUTPUT
```

`FLYENV_TEST_TOMCAT` 将两份解包目录按平台 PATH 分隔符连接。用例使用回环与临时文件。Tomcat 单元测试 2/2、Clippy、NSH 检查、两份 Cargo 锁、架构运行时与反例、wire 39 DTO/枚举及 80 个模块操作通过。Homebrew 普通版本页与 MacPorts 路由拒绝已接入，实际软件包写入另验。

[运行 9.0.120](tomcat-running-1.png) · [运行 10.1.63](tomcat-running-2.png) · [server.xml](tomcat-server.png) · [Catalina 输出](tomcat-console.png)
