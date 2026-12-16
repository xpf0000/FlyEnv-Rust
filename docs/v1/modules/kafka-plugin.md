# Kafka 0.1.5 在 macOS 上的迁移

固定 c39c72d。依据 plugins/kafka、公共 VersionManager、ServiceManager、Conf、Log 和 PluginManager。原版 9099d5c4 引入，cb2cc12d 首次扫描和启动诊断，c0dbba79 消除陈旧扫描，d6feaa21 修复 KRaft 的 UUID 与非 ASCII 路径，89f834c4 校正侧栏。仅覆盖 macOS，不接管用户 Kafka。实测在隔离目录、私有双回环端口、测试主题下进行。

| 对照入口 | 实现与回归设计 |
| --- | --- |
| plugin.json、render/{Module.ts,aside.vue,Index.vue} | 官方 API 1 插件，cacheAndQueue 49，托盘、服务、分组、菜单。应用内受信适配，未启用不得创建目录，热替换、停用、卸载和失败恢复复用 PH18。入口与首次获取安装状态不依赖手动刷新。五个标签顺序是服务、版本、Topics、配置、日志。 |
| fork/Kafka/version.ts、index.ts | 原版只显示 Static 与 Apache 下载页。downloads.apache.org 和 archive.apache.org 的 2.13 预编译 tgz，最低 3.5.0，主次版本分组，空结果延迟 1500 ms 再取。保留公共缓存与取消，验证官方摘要、发布目录与归属，识别现行与旧版 static-kafka 路径。管理目录以外的安装不允许强删。 |
| allInstalledVersions、_versionFromLibs | 标准根和用户目录查 bin/kafka-server-start.sh，去重。有 libs 优先读 kafka-clients 与 kafka_2.x 的 JAR 版本，不启动 JVM，缺失则按 60 秒限制执行同目录 kafka-topics.sh --version。保留失败行、降序、可选性，按目录与文件身份失效，验证安装后立即重扫。 |
| render/policy.ts、store.ts、fork/Kafka/policy.ts | 服务表 Java 列 160，选择框 140，运行和过渡时禁选，缺少候选跳 Java 页。复用 Java 模块安装列表，17+，处理旧版本格式、候选 num 回退，主版本、细版本降序后按路径。flyenv-kafka-java-bindings 按规范化 bin 存储，异步初始化、变更排队、页面读取无副作用。仅有效扫描后清理消失的安装，新行默认最高候选，不覆盖手动绑定。独立监听随插件回收。启动重验绑定 java -version；Java 失效仍可停。 |
| initConfig、kraft.ts、tests/kraft.test.ts、Config.vue | 每版本独立 kafka-版本/config、logs 和 data。原版单节点 KRaft 双监听与副本数 1，首次创建 server.properties，刷新 server-default.properties，不覆盖现有编辑。按 Java 属性 UTF-16 码元转义。配置随选择，ini 编辑、properties 扩展、加载默认，无常用面板。保留旧数据及 meta.properties，缺失时先 storage random-uuid 取最后一条完整 22 位 URL 安全行，再 format -t 和 -c，失败不启动。 |
| _startServer、_stopSignal、Logs.vue | 原版 JAVA_HOME、PATH、LOG_DIR、1G 堆，启动脚本以发行根为工作目录，明确配置参数。保留现有前台服务监管、实际 PID、早退和两份启动日志，TERM 仅限原实例，版本切换、部分失败及宿主关闭待测。日志按 server.log、启动错误、启动输出优先，标签与工具沿用原版。 |
| Topics.vue、_bootstrapServer、_ensureBrokerReachable、_topicsExec | 当前版本和 Java 变化清空重取，两个空态、手动刷新、420 点新增弹框、取消及确认删除。读取 advertised.listeners 中 PLAINTEXT，缺失时回退 127.0.0.1:9092。先做 3 秒 TCP 可达性检查，再以分离参数调用原版 kafka-topics.sh，60 秒终态。列表去空并排序，名称 1–200 位 ASCII 字母数字和点、下划线、连字符，分区整数 1–100，复制因子 1。创建及删除防重，失败提示，旧目标回执不得覆盖当前表。原版 removeTopic 调用 fetchTopics 时 fetching 仍为真，会跳过重读。迁移在删除成功后释放互斥再按该调用重读，避免重复删除，刷新失败不重放删除。 |

长任务由授权的安装实例持有。扫描复用现有安装缓存，服务由监管器持有至退出，下载和主题调用持有到回收或明确失败。替换前停止新工作并排空原代次。主题操作固定版本、绑定、目标，禁止页面离开后自动重发。独立前审核差已通过。

按[独立清单 KAF01–21](../reviews/kafka-plugin-pre.md)逐项复验。Conf/setup.ts 136–182 未传 version 时仍取当前项，变更写入成功且目标运行空闲才在约 800 ms 后重启，失败有限重试，重启失败不回滚已保存文件。885e2c2b 删除的 scripts/kafka-version-fetch-test.ts 和 scripts/kafka-install-detect-test.ts 以 043533fa 版本保留 macOS 断言，包括两架构目录与 URL、旧 4.3.1 和新 4.2.1 并存、可用标识及无 JVM 命令错误。KAF21 对齐公共 delDialog.vue 的 600 点首窗，主确认只定位，强删要求精确输入 Force Delete，按目录合并请求，停服前及实际删除前分别校验归属。
