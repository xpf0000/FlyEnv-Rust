# Tomcat 服务与站点前置审查

固定原版 `c39c72d`。生产 Tomcat 入口仍待实现。原版 `Tomcat/Module.ts` 注册 Web Server 第四项，服务、版本、`server.xml`、`web.xml` 和日志共用选择。版本页提供静态包与 Homebrew。`Host/Tomcat` 是站点页的独立表单，不能由普通静态目录站点代替。

| 固定原版入口 | 产品验收 |
| --- | --- |
| `fork/module/Tomcat/index.ts` 的安装发现 | Unix 发现 `catalina.sh`，以同目录 `version.sh` 的实际 Apache Tomcat 标头解析完整版本。Windows 使用 `.bat`。继承用户选的路径、原版静态包目录、平台软件源、缓存、鉴别和错误，不照搬原版在扫描时把脚本改成 0777 的副作用。 |
| `Tomcat/setup.ts`、`_initDefaultDir`、`_startServer` | 每个精确 bin 可选 `CATALINA_BASE`，默认按 major 分存。首次从对应实际发行复制十个配置文件，已初始化目录保留。前台运行创建 logs、temp、work 和 webapps。显式 JDK、CATALINA_HOME、CATALINA_BASE 与 JVM 运行代次分别核对。Unix 运行 `catalina.sh run`，同一次运行的 stdout/stderr 合并为 `catalina.out`。已有目录只从隔离副本导入。 |
| `Ports.ts`、共用 `ServiceStart` | `server.xml` 取 shutdown 与每个 Service Connector，保留端口偏移，跳过注释、非监听的重定向值、负值和零。Linux 遇实际低端口才走原版受控授权。产品以 JVM 和监听共同证明就绪，换版或保存后校验失败保留原运行实例与数据。 |
| `ServerXML.ts`、`Site.ts`、`Host/Tomcat` | 稳定站点 ID、appBase、展开目录与 WAR、Contexts、RewriteValve、访问日志、多域共用端口及 SNI 证书独立审查。空 Context 清理只针对托管节点，保留手工节点与原始配置。保存失败同时恢复站点登记、`server.xml` 和生成的 Context 文件。TLS 链接保留正确 scheme 与非默认端口。 |
| 后续消费者 | 站点登记、侧栏、托盘、具名组与 MCP 复用实际已验证目标。Podman 的 Tomcat Compose 表单持有镜像和挂载语义，不能与本机服务的数据归属混用。版本卸载须保留 `CATALINA_BASE` 与 WAR。 |

历史 `4ce79270` 引入 Unix 前台运行，`211b6ca5` 修正空 Context，`36759021` 修正 HTTPS 链接，`361e0a02` 补站点配置、控制与回滚测试，`8e757254` 增加 Linux 实际监听参数，`885e2c2b` 删除了这些测试脚本。将删除前的 `tomcat-server-xml-test.ts`、`tomcat-site-test.ts`、`tomcat-renderer-setup-test.ts`、`tomcat-site-controller-test.ts`、`tomcat-site-save-test.ts` 与固定原版源码放在临时归档，Node 22 实跑 5/5。原 Linux/Numa 联合脚本直接载入固定源码时因 Numa 新增依赖缺少旧 mock 导出而无法打包。用引入该断言的原版 `8e757254` 的源码与脚本重跑通过。Linux 分支为进程夹具，实际低端口尚未授权验证。

## 两套发行的真实前台基线

从 Apache 官方发行源下载 9.0.120 与 10.1.63，分别核对官方 SHA-512。脚本只解包至临时根，对应 Oracle Java 21 和 Homebrew OpenJDK 25。每份 `CATALINA_BASE` 含空格且独立于发行目录。只放行回环外发，配置禁用 shutdown socket，HTTP 用高端口，10.1.63 另外使用 `portOffset=15`。前台 PID 持有对应回环监听，实际 JSP 返回私有标识及正确 Tomcat 版本。每版重启后重新执行 JSP，读取真实 `catalina.out` 与访问日志，确认端口回收。[Apache 9.0.120 归档](https://archive.apache.org/dist/tomcat/tomcat-9/v9.0.120/bin/) · [Apache 10 系下载](https://tomcat.apache.org/download-10)

| Tomcat | 监听端口 | 首次与重开 JVM PID |
| --- | --- | --- |
| 9.0.120 | 62715 | 42612、42662 |
| 10.1.63 | 62729 | 42740、42768 |

```sh
python3 tests/parity/verify-original-tomcat.py --archive TOMCAT9 TOMCAT10 \
  --sha512 SHA512_9 SHA512_10 --java-home JDK21 JDK25
```

生产首段目标是两版本可选、私有配置与运行数据目录、真实 JSP、选定 JDK、常规日志并确认停止和失败恢复。完整站点登记、WAR 管理、静态软件源、系统权限、既有目录显式导入、跨平台和独立视觉检验分别待验。
