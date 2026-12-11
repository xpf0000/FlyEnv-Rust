# Elasticsearch 已安装服务首段前审

审查者 visual。原版固定 c39c72d。Memcached 已交付 memcached.foreground-service，故选尚未接入的 Elasticsearch。本机 macOS arm64 有两份真实发行 8.19.19 和 9.4.4，均带自己的 JDK。首段可以实施已安装表、显式选择、受管单节点启动/停止和精确版本的私有索引。安全启动模式、配置和日志操作需按下列边界验收。

| 原版入口 | 行为与首段验收 |
| --- | --- |
| Elasticsearch/Module.ts、Index.vue、aside.vue | 搜索组中 asideIndex=3，侧栏与组控共用服务。六标签依次为 Service、Version Manager、elasticsearch.yml、jvm.options、log4j2.properties、Log。挂载 checkVersion，缺少明确当前版本进入版本库；首段若延期版本库，应说明可用入口。已安装、选中的精确 bin、实际活动 JVM 单独表示。 |
| fork/module/Elasticsearch/index.ts | Unix 扫描配置 dirs 和标准分发目录，按实际 bin/elasticsearch --version 的 Version: X.Y.Z 输出和身份去重、排序。Windows 探测 elasticsearch.bat。不能只找 JAR 或依赖目录名。既有 app/elasticsearch/v版本/bin 下的归档安装需要可发现。 |
| 启停 | Unix 运行前台启动器，带 -p 私有 PID 文件、ES_HOME 和 ES_PATH_CONF。4ce79270 移除 Unix -d；Windows 仍采用批处理、-d、-p。公共 serviceStartSpawn 在 5 秒后登记派生 PID，这可能是启动器 JVM/原生进程。受管 owner 应证明进程组、实际 server JVM、pidfile、确切两处监听；HTTP 产品标头、版本、节点 process.id 及 cluster health 已准备后报告 Running。父进程活着或 GET / 已返回，索引仍可能恢复中。Unix 原版为 JVM 发 TERM，确认退出后清 PID。不要复用搜索所有 Java 或同名 Elasticsearch 后发信号的行为。 |
| Config.vue、Logs.vue、fork/getConfigFiles、getLogFiles | 三个独立编辑器按已选安装的 path+version 定位 config 下同名文档，无默认模板加载或常用字段。普通日志页读取选中安装的 logs/elasticsearch.log；fork 也枚举 elasticsearch_server.json、elasticsearch_deprecation.json、gc.log。启动器的当次 stderr/stdout 是另一用途。私有实现需保留当前选中目标、修订、游标与重启代次；JVM 参数、log4j 输出器允许外部资源，首段只执行已验证的安全选项，明确反馈其他配置。 |
| VersionManager 与来源 | 页面仅启用 Static，未开放 Brew/MacPorts。fork 另有 brewinfo/portinfo；portinfo 使用了与 Elasticsearch 不相符的 Web 服务器描述。Unix 安装目标 app/elasticsearch/v版本/bin/elasticsearch、缓存 static-elasticsearch-版本.tar.gz，解包后提平一层。Windows 为 .zip、.bat。未实现下载/卸载时保留来源待办，外部已安装路径不因此获得删除权限。 |

**真实运行和数据。** 仅复制发行中的 bin、lib、modules、jdk.app 到私有 APFS 副本。两份发行原本均已有 config、data 和 logs，本次只检查这些目录是否存在；没有读取其中内容或既有插件。私有配置显式采用单节点、IPv4 回环、独立 HTTP 和 transport 端口，两版分别使用独立数据/日志目录。配置关闭 GeoIP 下载与 ML，JVM 使用仅含 localhost 的 hosts 文件、回环代理和独立临时目录，保留引擎自带的 macOS 进程沙箱。第一次嵌套系统 sandbox-exec 后两个引擎都未通过自身沙箱启动；另外必须让 JVM 的 java.io.tmpdir 与分发代码分开，否则引擎会因文件权限范围重叠拒绝启动。

**首段授权与故障。** 实验的无认证模式显式写入私有夹具，只能证明该模式下的真实索引。发行的首次安全启动涉及 TLS、elastic 用户和 enrollment token，前台交互与标准输出重定向的行为不同。产品首次启动必须有明确模式；已有受保护实例不能降级为匿名，未实现 TLS/认证时应明确拒绝。禁止自动读取或重置已有 keystore、复制原安装全部配置或输出首次凭据。数据根绑定精确安装身份与版本，换版保留旧索引，不自动跨 major 接管数据库或原始复制数据目录作备份。端口被占、可判定配置错误、缺失 JDK、迟到保存与先停旧后新启动失败分别验旧 owner/恢复；组控、侧栏、退出均只停止已证实的 JVM。多节点、现存集群、Kibana 和跨平台尚未实测。[Elastic 的首次安全设置及跳过条件](https://www.elastic.co/docs/deploy-manage/security/self-auto-setup) · [Elastic 的数据路径及备份边界](https://www.elastic.co/docs/deploy-manage/deploy/self-managed/important-settings-configuration)

**历史与复跑。** 127da10d 引入模块，4ce79270 修正 Unix 前台启动，c9264299 增加三份配置与四份日志清单；86ff55af 和 c1e56ebc 修订公共启动的当次 stderr、早退与退出码。固定上游 scripts/service-start-diagnostics-test.ts 已实跑 8/8。真机私有夹具绑定两个回环监听、搜索已写入文档，在相同配置第二次启动后再次查询，退出确认两个端口均关闭。

```sh
python3 tests/parity/verify-original-elasticsearch.py --distribution \
  /path/to/elasticsearch/v8.19.19 /path/to/elasticsearch/v9.4.4
```

| 版本 | HTTP / transport | 首次启动器 / server JVM PID | 重开启动器 / server JVM PID |
| --- | --- | --- | --- |
| 8.19.19 | 49405 / 49406 | 76504 / 76533 | 76695 / 76712 |
| 9.4.4 | 49423 / 49424 | 76781 / 76796 | 77021 / 77058 |
