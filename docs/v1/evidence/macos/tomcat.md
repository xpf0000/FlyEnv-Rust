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

## tomcat.catalina-log · 2026-12-24

原版 Logs.vue Unix 分支与 e1d220d9 的路径一致。起点实窗在 JSP 后 5 秒内找不到 console 编辑器，出现 Access Log 与 Catalina Output。因移除分段与切换目标，按上方 verify-tomcat.py 命令重新运行。两份归档来自 archive.apache.org，对照独立 .sha512 文件通过。macOS arm64 App.tsx 1200×800 四窗退出 0，9.0.120 PID 96723 端口 54218，10.1.63 PID 97304 端口 54219，保存、JSP、直接进入日志看到 org.apache.catalina、无分段及访问编辑器、访问文件仍有 GET、停止和重开均通过。[单页](tomcat-direct-log.png)。不是原版同状态视觉签收。

## tomcat.static · 2026-12-24

起点缺 tab-static，普通窗口等待 5 秒失败。接入 versions 后运行
`JAVA_HOME=$(/usr/libexec/java_home) python3 tests/ui/verify-tomcat-static.py --version 10.1.63 --screenshots-dir OUTPUT`。
独立空根真实 POST、[目录](tomcat-catalog.png)、真实下载并跨页返回、[发布](tomcat-installed.png)、执行 catalina.sh version、自动选中、取消删除、错误短语禁用、确认删除及保留 server.xml 字节通过。未写系统包。后续补原版 AppDir 识别与目录绑定，另验。架构 self-test 与 runtime、nsh check、Tomcat 3 单测通过。ohmyrust doctor 退出 0、audit 0 errors，deps 报 32 组重复依赖，未改依赖。
