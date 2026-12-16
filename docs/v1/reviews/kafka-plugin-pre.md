# plugin.kafka 独立前置审查 · macOS

独立提取于 ../FlyEnv 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，未读取主清单。以下是源码与历史断言，尚未运行软件、网络、测试或截图。R 指 plugins/kafka/render，K 指 plugins/kafka/fork/Kafka/index.ts，B 指 src/fork/module/Base/index.ts，M 指 src/render/core/Module。范围只含 macOS 官方 Kafka，保留现有监管与版本缓存，不加构建、其他平台或泛用插件执行器。

## 独立行为、边界和验收输入

| ID / 处置 | 固定原版入口 | 可复现行为与失败边界 |
|---|---|---|
| KAF01 ADAPT | plugins/registry.json 39–69、plugins/kafka/plugin.json、R/Module.ts、fork/index.ts | FlyEnv 官方 0.1.5，API 1，id/typeFlag kafka，cacheAndQueue 49，服务、托盘、路由 /kafka。registry 的 artifact.url 为空，sha256 为 6ff699f1a02fdc82f071252b6970162ea3bab864cd3d2e883570eb5045ccba15。插件包与 Kafka 软件包分开。仅可信身份启用原生适配，测试伪包、禁用、重装、旧代回包。停服失败保留监管和操作入口，回收前排空已接纳工作。 |
| KAF02 ADAPT | R/aside.vue、src/render/components/Aside/ServiceSwitch.vue、M/ModuleInstalledItem.ts 121,196 | showItem 非 false 才显示，非拖动行，kafka.svg 30px 内边距 6，运行染色。点击行导航，开关阻止冒泡，禁用提示、groupDo、serviceFetching。挂载补齐 start/stop 参数钩子与单份安装监听，离开释放监听。侧栏、组、托盘、服务页走同一绑定和错误状态。 |
| KAF03 ADAPT | R/Index.vue、R/lang、src/render/style/index.scss 226–270、light.scss 184、dark.scss 387、M/Module.ts 210–301 | soft-index-panel main-right-panel → mt-3 radio → main-block，依次服务、版本管理、Topics、配置、日志，按 checkVersion 选页。无当前版本首开版本管理仍主动 fetchInstalled(true)，并发合并，超时解除忙碌。主区 8px 14px 0，14px 字，段控件间距 2、内边距 4、按钮高 28。中英文跟随当前语言，插件字典按完整小写、基础语言、英文、键回退，替换全部占位。 |
| KAF04 ADAPT | R/Index.vue、policy.ts、src/render/components/ServiceManager | 服务表保留共享行操作与 Java 160 列，居中 flex gap-2，small 140 下拉，Java 主版本与路径，值为 home。run 或 running 禁改。无候选警告链接阻止冒泡去 /java。即使 Java 页从未进入也要发现已装 JDK。1.8→8、下划线转点、版本无法解析才回退 num 前两位，保留 ≥17。主版本降序、清洗版本降序、路径升序，同主版本不同路径都可选。 |
| KAF05 ADAPT | R/store.ts 的 init、getBinding、set/remove、reconcile、watchInstalledVersions | flyenv-kafka-java-bindings 按 trim、反斜线转正、合并斜线、去末斜线的 bin 键存非空 javaHome 和正有限 javaMajor。初始化单飞，渲染纯读，写队列失败可继续。监听 Kafka fetched、bin/path/version 和 Java bin/path/version/num。仅完整 Kafka 扫描后清理消失项，有版本且未绑定时自动配最新，已有选择含失效项保留，变化才写。测双实例同版本不同 bin、重启、未完成扫描、存储失败后重试，防失败扫描清空。 |
| KAF06 ADAPT | R/store.ts startParams/stopParams、K 205–225、fork/Kafka/policy.ts | 启动等绑定，缺失或主版本低拒绝，传入 javaHome。后台实际执行 home/bin/java -version，直接 argv，cwd 为所在目录，读两路输出解析引号内版本。缺失、未知、过旧均本地化报错，禁止格式化。停止参数可缺失，删除 Java 后仍可停。 |
| KAF07 REUSE | R/Index.vue Manager、fork/Kafka/version.ts、K 399–440、src/fork/util/OnlineVersionFetch/base.ts 194–253 | 仅静态包，隐藏 Brew/Port，官网 https://kafka.apache.org/downloads 。Apache downloads 和 archive 目录并行汇总三段版本，单源失败隔离，≥3.5.0 每主次取最新补丁，优先可用 CDN 再 archive，HEAD 验证，降序。空结果 1500ms 后再试一次，异常返回空，避免永久负缓存。mac 两架构均为 kafka_2.13-V.tgz。 |
| KAF08 ADAPT | K 399–440,568–579、B 755–875、M/ModuleStaticItem.ts | 缓存 Cache/kafka_2.13-V.tgz，新根 AppDir/kafka/V，旧根 AppDir/static-kafka-V，仅旧存在时优先旧，标志按实际包与 bin/kafka-server-start.sh。显示 Kafka-V，复制 URL，缓存解包、失败回退代理下载、进度、展平顶层、刷新本地列表。解包返回但缺 bin 不可宣告成功。安装按版本持有任务，取消回收自有临时文件，已落盘后刷新失败可单独重扫。卸载限制受管根，外部发现目录与数据保留。 |
| KAF09 ADAPT | K 465–565、src/fork/util/Version.ts 53–76,354–492 | 每轮重新枚举。/、/opt、/opt/local、/usr、自选目录、which kafka-server-start 真实所在目录一层，AppDir 与匹配 kafka 的 Brew Cellar 版本根两层。查 bin/kafka-server-start.sh 和共享裸名路径，真实路径及 bin 去重。先扫 libs 中 kafka-clients-版本.jar 或 kafka_2.数字-版本.jar 的 2–4 段版本，命中免启动 JVM，缺失再排队 bin/kafka-topics.sh --version，60s。失败隔离至行，enable、error、前两段拼接 num、版本降序。测热安装立即可见、坏行并列、同根替换 jar、两个进程复用缓存并统计枚举/命中/真实命令。 |
| KAF10 REUSE | K 55–149、fork/Kafka/kraft.ts | 模块 BaseDir/kafka/kafka.pid，实例 BaseDir/kafka/kafka-V 按版本消空格，与绑定键不同。校验 bin、版本后创建 config/server.properties，仅缺失时写，server-default.properties 每次重建。单节点模板见下。测中文、空格、增补字符路径，用户文件不被初始化覆盖。 |
| KAF11 ADAPT | R/Config.vue、src/render/components/Conf/setup.ts 136–182 | 监听当前 bin 立即 initConfig，完成解除 IPC 并刷新 Conf，空版本清路径。properties/ini，隐藏命令，默认文件还原。未显式传 version 时共享层取当前行，禁用或无改动跳过，写成功后仅运行且空闲者约 800ms 后重启，失败有界重试、期间再保存需跟进。写失败保留编辑，重启失败独立报告，切行隔离旧响应。 |
| KAF12 ADAPT | K 151–237、fork/Kafka/kraft.ts | Java 通过后初始化配置、data/logs。data/meta.properties 已有则跳过格式化。否则 cwd 为软件根，JAVA_HOME 与 PATH 前置 Java bin，bin/kafka-storage.sh random-uuid，取 stdout 最后完整匹配 22 位字母数字下划线连字符的行，容忍 CRLF/JVM 噪音。无 UUID 即使退出 0 也报 stderr 或本地化失败。随后 format -t UUID -c 配置路径，静态 quorum，无 standalone 和 initial-controllers，两步各 60s。失败禁止继续，启动失败重试保留已格式化数据，核查自改 log.dirs。 |
| KAF13 ADAPT | K 232–365、src/fork/util/ServiceStart.ts | 清本次 start-out/error，保留 server.log。cwd 软件根，bin/kafka-server-start.sh 加绝对配置路径，继承上述 Java 环境，LOG_DIR 为实例 logs，KAFKA_HEAP_OPTS 为 -Xmx1G -Xms1G。原版 waitTime 5000ms，再至多 60×500ms 探测 PID 文件/launcher JVM，EPERM 算存活，成功返回 PID，失败携带启动两路日志及原因。保留监管，实测端口与 Topics 另证可用，早退、端口冲突不残留假运行。 |
| KAF14 ADAPT | K 374–385、B 466 起、565 起 | 启动前处理旧服务和 PID 文件。停服钩子 kafka.Kafka 与 TERM，复用共享归属验证、进程树及等待退出。名称匹配不足以结束进程。测试陈旧 PID、无关 JVM、查询失败、重启接管、自有服务端口释放，失败保留可重试状态。 |
| KAF15 ADAPT | R/Logs.vue、K 581–601 | 当前版本变更立即清空再选 server.log、启动 error、启动 out，单卡 LogVM 与 footer ToolVM。后台枚举两配置、两启动日志及 logs 下 server/controller/state-change/log-cleaner/kafkaServer-gc 五种 .log，缺版本返回空。测切换、空文件、读失败与共享工具。 |
| KAF16 ADAPT | R/Topics.vue 1–110 | Topics 卡头刷新、主色新增。依次判无当前、无绑定、满高表，名称和居中 120 操作列，危险链接删除。只依赖当前版本和 javaHome，不要求 run。立即监听二者，清空再自动列举，加载防重，非数组回空，去空白行。 |
| KAF17 ADAPT | R/Topics.vue 新增和删除 | 新增弹窗挂 body，宽 420，标签 90，trim 输入占位 my-topic，分区 1–100，每次重置空名和 1。取消无写入，空名报错，creating 防重，成功提示、关窗、刷新。删除警告确认，取消无副作用。失败保留可重试状态。 |
| KAF18 REUSE | K 603–746 | 先校验新增/删除名 trim 后仅 ASCII 字母数字及 ._- 共 1–200，新增分区为整数 1–100。首条去空格后以 advertised.listeners= 开头的配置取 PLAINTEXT 地址，默认 127.0.0.1:9092。末冒号分端口，缺主机回退回环，拒绝非正整数端口，TCP 预检 3000ms，失败销毁 socket、提示 brokerUnavailable，不长等 CLI。测试自有动态回环端口。 |
| KAF19 ADAPT | K 603–746 | 需绑定 home 和 bin/kafka-topics.sh，沿用 Java 环境、软件根 cwd 与 60s 超时。argv 为 --bootstrap-server 地址，接 --list 去空行并按 localeCompare 排序，或 --create --topic 名 --partitions 数 --replication-factor 1，或 --delete --topic 名。保留非零退出诊断，避免 shell 拼接。 |
| KAF20 REDESIGN | R/Topics.vue 98–180 | 删除在 fetching 仍为真时调用 fetchTopics，原守卫会跳过刷新。切版本时旧请求也可能阻塞新读取并写回旧表。确认绑定初始目标，切换后拒绝过期确认，按版本、Java 与代次丢弃迟到结果并补读。删除成功解除忙碌后再刷新，刷新失败单独重试读取，超时先查实际结果，避免重复写入。 |
| KAF21 ADAPT | src/render/util/Version.ts → src/render/components/ServiceManager/delDialog.vue、VersionDeleteOperation.ts → src/main/core/ManagedVersionDirectory.ts | 600 宽首窗含备注，主确认仅定位，只有受管目标可二次输入精确 Force Delete。锁定目录、bin 与身份，按路径合并，停前及删除前重验。停止失败或目录置换不可删，删除后元数据与刷新失败均不重删。63e1377a，scripts/version-delete-test.ts、version-delete-ui-test.ts，复用公共删除断言。 |

## 默认配置逐行断言

下列 DATA 为实例 data 的 Unix 路径，非可打印 ASCII 按 UTF-16 码元写成反斜线 u 加四位十六进制，含代理对。文件尾保留换行。

```properties
process.roles=broker,controller
node.id=1
controller.quorum.voters=1@127.0.0.1:9093
listeners=PLAINTEXT://127.0.0.1:9092,CONTROLLER://127.0.0.1:9093
advertised.listeners=PLAINTEXT://127.0.0.1:9092
controller.listener.names=CONTROLLER
log.dirs=DATA
offsets.topic.replication.factor=1
transaction.state.log.replication.factor=1
transaction.state.log.min.isr=1
```

## 历史断言与证据缺口

- 9099d5c4 引入插件及 scripts/kafka-version-fetch-test.ts。cb2cc12d 修复安装检测、JAR 优先、首屏扫描、双目录和冷启动重试，新增 scripts/kafka-install-detect-test.ts。885e2c2b 删除两脚本，最后可读提交 043533fa41973ca81e9bb3863a99314fb637bbe3。用 git show 043533fa:scripts/kafka-version-fetch-test.ts 和同法读取安装脚本。保留两种 mac 架构在线结果非空、url/version/mVersion/versionSort 齐全、最低版本与 4.x，旧 4.3.1、新 4.2.1 同时启用且 num 有效、无命令错误，9.9.9 路径辅助函数断言。同期删除的 plugin-proxy-test.ts 覆盖插件目录代理和直连命中各一次，归公共插件层。
- c0dbba79 处理扫描后的新增目录不可见。d6feaa21 修复逐行隔离、UUID 噪音与路径转义。plugins/kafka/tests/kraft.test.ts 在固定提交仍含七例，两项跨平台纯函数直接继承，三项 Windows 批处理补丁不适用，另两项平台限定流程提取可迁移断言。模拟 JVM 报错阻断格式化，隔离中文空格路径、两动态端口、真实元数据、启动、空主题列表与自有进程停止。
- 89f834c4 将侧栏 el-switch 改为 ServiceSwitch 并补禁用提示。8e484337 涉及 plugins/tests/plugin-manager-dev-mode.test.ts，Kafka 仅作为旧凭据 fixture，开发模式隔离由插件层覆盖。
- ui-reference 未找到文件名含 Kafka 的对照图。需独立原版与迁移版同数据、语言、主题和有效窗口尺寸复拍，覆盖无版本、未装 Java、已绑定运行、Topics 空态/弹窗/确认/失败、配置和日志。未运行的源码断言不计入 macOS 验收。只验证受影响路径。
## 交换核差

独立提取后核对 [主清单](../modules/kafka-plugin.md)。KAF01–09、KAF12–19 的主行为对应插件、发现、静态版本、Java、KRaft、服务与 Topics 各行，细节与故障输入见上表。KAF20 对照 R/Topics.vue 的 removeTopic 和 fetchTopics，主清单明确记录原守卫导致删除成功不重读，改为释放互斥后重读且刷新失败不重放删除，方向成立。另请跟踪切换目标时原在途读取完成后补读当前目标。KAF10–11 的共享保存重启、KAF21 的受管删除和两份已删脚本已在主清单第 17 行补录并经独立复核，历史版本与确认条件相符。KAF01–21 前置源码核差通过，可进入实现。原版截图、系统验证与实现后审仍待独立取证。
