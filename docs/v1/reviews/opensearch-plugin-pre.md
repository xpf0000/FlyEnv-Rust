# OpenSearch 官方插件 0.1.1 · macOS 独立前审

审查人 os_plugin_pre，2026-12-16。原版 FlyEnv master 固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，工作树干净。Rust 侧起点 f1b778b1d812ef01cdeb5ab028a9d8dc71323cce，有其他工作包改动。独立提取时未读迁移主清单。下文是原版源码、历史和断言的审查，未运行测试、服务、网络、安装或窗口。独立清单交付后再交叉复核，结论见文末。

**关键判据**　已有两套同版本安装，A 正在运行而 B 为当前选择时，从服务页点 Dashboards，两个后端阶段必须始终绑定 A；配置和日志跟随 B。若此时停止 A，旧的准备结果不得启动面板，B 和无关外部进程不受影响。macOS 只通过 Homebrew 获取软件，同时识别用户已有安装。原版没提供 macOS 静态包、本地编译修复或管理员初始化流程。

下文 R 为 plugins/opensearch/render，F 为 plugins/opensearch/fork/OpenSearch，C 为 src/render/components。插件 fork/index.ts 导出 F/index.ts，插件内 lang/{en,zh,index}.ts 按完整 locale、语言前缀、英文回退，替换命名参数，供 renderer 和 fork 共用。REUSE 表示直接继承行为，ADAPT 表示保留语义并适配 NSH、Rust 或既有监管。

## 入口及安装

- OSP01 ADAPT。plugins/registry.json、plugin.json、R/Module.ts、src/main/core/ForkManager.ts。官方 API 1，opensearch 属 searchEngine，序号 4，OpenSearch、SVG、服务、托盘，异步载入。核验 dist/plugins-release/opensearch-0.1.1.flyenv-plugin 的 SHA256 为 55530ebe6967a2b15fab50d15d7cfb3fa7afde76f461212c345d6eee370dbc45，与 registry 一致，原 URL 为空。沿宿主市场及启停资格激活，验证未装、停用、坏清单不可调用，退出和撤销回收任务。
- OSP02 REUSE。R/aside.vue、src/render/core/ASide.ts。showItem 非 false 才展示，non-draggable，/opensearch 高亮，左侧 30×30、padding 6 SVG 和标题，run 类跟随当前 path+version 匹配。C/Aside/ServiceSwitch.vue 阻止点击导航，禁用提示 400ms 后在右侧显示，初始化、任一行 busy、需选择、未安装分别提示，注册 groupDo、switchChange 与状态，验证分组、托盘及开关。
- OSP03 REUSE。R/Index.vue、src/render/core/Module.ts、style/index.scss 及 light.scss、dark.scss。soft-index-panel main-right-panel 内 mt-3 单选组，依序服务、版本、配置、日志，main-block 仅挂当前页。会话记忆 tab，未选版本强制第 2 页，未取安装列表时 fetchInstalled(true)。内容外间距 8px 14px 0，分段组 padding 4、gap 2，按钮高 28、12px 字，主内容 padding 20px 8px 20px 0，卡头 14px 12px，保留焦点环与主题。
- OSP04 REUSE。C/ServiceManager/index.vue、setup.ts。左侧标题、自定义目录及 600ms 提示、tool-left 面板按钮，右刷新和 fetching 状态。表格版本 140、路径、备注 140、环境 100、别名 120、右固定服务 110 与操作 100。版本切换、路径打开、坏版本诊断、备注双击限 200 字和 Enter/失焦保存、Esc 放弃、环境与别名、启停切换与删除确认沿公共入口，验证相同版号不同路径。
- OSP05 REUSE。R/Index.vue、C/VersionManager/{index.vue,brew}、F/{index,version}.ts。macOS 仅 Homebrew 小单选、下载页 https://opensearch.org/downloads/ 和刷新。遗留 LibUse static 切回 brew，MacPorts 关闭、SDKMAN 默认关闭、mac() 返回空。区分未安装、检测错误、安装终端、全局包终端替换列表、查询中和空列表，保留库名命令提示和点击复制、可用版本列 150、已安装列 170 和操作列最小 210。brewinfo 只请求 opensearch，查询失败要反馈。安装、升级、卸载、冲突、终端和刷新沿原 Homebrew 集成。区分 OSP20 的伴随软件安装。
- OSP06 ADAPT。F/index.ts allInstalledVersions → src/fork/util/{Version,BinVersionCache}.ts。每次需看见新装目录。/、/opt、/opt/local、/usr、自选 dirs 和 which 解析的实目录向下一级，AppDir 和匹配 opensearch 的 Cellar 版本目录两级。查 bin/opensearch、直接文件及 sbin，按 realpath 去重。队列执行实际 bin --version，取 Version: 后 2 至 5 段，num 取标准化主次拼接，降序。空结果、单项 error/enable=false 与整批异常原返回 [] 分开。保留新架构缓存，验证命中免重复探测、路径目标/mtime/大小变更失效、刷新可见新增与删除。
- OSP07 REUSE。F/homebrew.ts、F/index.ts。若 path/libexec/bin/opensearch 存在，home 为 path/libexec，原 path/bin/opensearch 包装器负责 JAVA_HOME；否则 home 为 path。conf 为 home/config，兼容 Brew 指向 etc 的链接。按真实目标核验权限，测试空格、中英文、共享配置链接和切换后旧路径，不新增 Java 绑定列。

## 主服务、配置和日志

- OSP08 ADAPT。src/fork/module/Base/index.ts startService、F/index.ts _startServer、src/fork/util/ServiceStart.ts。校验 bin 和版本，先尝试停旧服务和面板，再确保 PID 目录可写。TLS 配置中拒绝启动。BaseDir/opensearch 下移除旧 opensearch.pid，开始记录日志游标。原 bin 带 -p PID 路径，cwd 为 home，EnvSync 加 OPENSEARCH_HOME 和 OPENSEARCH_PATH_CONF，敏感参数与环境不进诊断；追加 opensearch-版本-start-out.log、-start-error.log。500ms 早退检查不得提前发成功，starting 终态释放。
- OSP09 ADAPT。F/startup.ts。每 500ms 等待，最长 120s。启动进程仍在、PID 文件正整数、JVM 属本次启动树、可读命令含精确 org.opensearch.bootstrap.OpenSearch 和匹配的 -Dopensearch.path.home、-Dopensearch.path.conf，支持引号及尾斜杠。额外要求本次输出、错误或集群日志含 o.o.n.Node 或 org.opensearch.node.Node 的 started 行，或 JSON component/logger 与 message 精确命中。验收旧日志、仅有 PID、同配置外部 JVM、错误 logger、进程复用均不得误判。
- OSP10 ADAPT。F/startup.ts、F/index.ts。初始记录去重文件的 inode/长度，轮转截短重置位置，每个保留末 65536 字节，容忍 ENOENT，报告读取错误。启动器或 JVM 早退、非法 PID、快照失败、超时保持失败，终态前再读捕获最后 SSL 错误，附至多末 20000 字符。清理仅限确属本次启动的进程树，TERM 等待 10s，保留未确认登记，合并清理失败，禁止打印密钥。
- OSP11 ADAPT。F/index.ts _stopServer、Base._stopServer、src/main/core/ServiceProcess.ts。主服务按登记 PID、文件及 JVM 搜索名、版本级路径和后代核验归属，TERM 后等新快照确认，读取失败留现场。主服务与面板回收互不短路，双方完成才发一次成功；部分失败列已停 PID 及各自原因。验证停止、重启前清理、退出、禁用、外部同名 JVM 隔离及 OSP27。
- OSP12 REUSE。R/Config.vue、C/Conf/{index.vue,setup.ts}。满高 module-config、app-base-el-card，头部 opensearch.yml、jvm.options、log4j2.properties，按文件重新挂载。Vue 逐文件先查 libexec/config，再回退 config；F/index.ts getConfigFiles 按 OSP07 列三份，无版本返回空。仅 yml 为 yaml 且有源文件/常用切换，按模块记住模式，其他文件强制源文件，三者均无加载默认。保留打开、保存红点、快捷键、自定义导入导出，缺文件或原只读范围禁用。相同内容不写，保存成功才安排运行服务重启，原约 800ms 并处理重试和连续保存。验证换版、冲突、停止后旧请求不复活进程。
- OSP13 ADAPT。R/{Config.vue,store.ts}、F/security.ts。常用滚动区先放开发模式开关、标题及小字风险说明。flyenv-opensearch-dev-mode 缓存按 trim、斜杠标准化、去尾斜杠的安装路径分开，初始化合并，切路径和切配置模式重读实际 yml。未注释 disabled 为 true 可带行尾注释；缺失或读取异常原返回 false。按路径互斥，TLS 期间禁改，成功更新缓存并持久化，失败释放。防迟到读取覆盖较新变更。
- OSP14 REUSE。F/security.ts 和 R/Config.vue。删除生效的 plugins.security.disabled 行；开启时用 # flyenv-dev-mode: 保留其他生效的 plugins.security.*，去尾空白后追加唯一 disabled true；关闭仅还原标记的安全项。保留普通注释和无关配置。原后端可建缺失文件。成功刷新编辑器，关闭另提示 TLS、管理员及安全索引，均提示重启。run 或 running 时弹警告，确认才重启原实例，取消保留已写入内容。验收多次往返、写失败、重启失败。
- OSP15 REUSE。R/Logs.vue、C/Log/{index.vue,tool.vue,setup.ts}、F/{homebrew,index}.ts。随选版清空旧值，再读 yml 顶层 path.logs、cluster.name 并去两端引号，回退 home/logs 与 opensearch。界面卡片只读 <cluster>.log，页脚定位、刷新、清空，缺失禁用，初读后监听、刷新换监听、离开释放。原读取失败尝试授权读取，macOS 清空失败直接报错。后端 getLogFiles 另列 <cluster>_server.json、<cluster>_deprecation.json、gc.log，无版为空。启动诊断另见 OSP10。

## 本地证书

- OSP16 REUSE。R/Config.vue、R/LocalTLS.ts。开发模式下方 TLS 标题、说明、CA 证书和密钥两行带前后插槽输入，默认 BaseDir/CA/FlyEnv-Root-CA.crt 和 .key，省略号单文件选择，取消保留。配置按钮与停服提示，缺路径、运行或切换、开发模式写入、缺任一输入时禁用。成功更新编辑器和开发状态，显示初始化提示、备份路径和打开生成目录按钮，仅当前安装路径匹配时显示。
- OSP17 ADAPT。R/LocalTLS.ts → F/index.ts configureLocalTLS → F/tls.ts。控制器单飞跨页，快照路径和输入，开始清旧结果；进度非终态，120s 超时提示结果未知、检查文件，释放监听，迟到不重放。后端按配置目录合并，启动中或进程快照匹配同 home/conf 的 JVM 即拒绝，快照失败不能继续，进度 certificates。通知失败不抹掉已完成结果，失败可重试。
- OSP18 REUSE。F/tls.ts issueLocalCertificates、README.md。验证未加密 RSA CA 匹配、CA 标志、有效期及有 keyUsage 时允许签发。不同 Node/Admin 身份与密钥，随机 CN 后缀和序列，RSA 2048、SHA256、PKCS#8，有效期从当前前 60s 到最多一年且不超过 CA。两者客户端用途，Node 另有服务端用途和 localhost、主机名、127.0.0.1、::1 SAN。验证签名、错配、非 CA、过期及原 CA 不变，禁止安装系统信任。
- OSP19 ADAPT。F/tls.ts localTLSConfig、performConfiguration。只处理平铺安全键，拒绝嵌套、自定义密钥库/信任库、分离传输 TLS、非字符串数组 DN。保留既有节点与管理 DN 去重、无关项和注释。更新安全启用、传输与 HTTP 三项相对 PEM 路径和 HTTPS，回读比对。config/flyenv-tls/UUID 目录 0700，独占 0600 写 root-ca.pem、node.pem、node-key.pem、admin.pem、admin-key.pem。原 CA 私钥不复制。按原权限留同目录随机 .bak、暂存、复验原内容再原子替换。失败仅收本次生成目录和暂存，保留备份，报告二次错误。禁止改用户、角色、密码、自动初始化安全索引。用一次性 CA 和隔离副本验证。

## Dashboards 伴随进程

以下 D 表示 F/dashboards.ts，Q 表示 F/coordination.ts。先核对平台安装边界，再按点击链验收。

- OSP20 REUSE。D installHomebrewDashboards、findNode。macOS 查 BrewCellar/opensearch-dashboards/精确三段版本，package.json 同版且 src/cli/dist.js 存在。缺失才执行 brew info --json --formula opensearch-dashboards，30s 内 stable 必须同版，再 brew install --force-bottle opensearch-dashboards，240s 上限，10s 心跳，取消终止，再次核验。存在 plugins/securityDashboards 时明确报仅支持开发模式。优先内置 node/bin/node 及包内 node 目录深度至 4 的查找，macOS 后备解析 bin/use_node 指向的绝对路径并验 --version 为 v22，缺失报错。无跨平台归档或源码构建回退。
- OSP21 REUSE。R/Index.vue、DashboardsPanel.ts。installed 中首个 run 且非 running、version/bin/path 齐全、PID 正安全整数的实例才显示 tool-left。顶部 tooltip、绿色 #01cc74 链接，20px HTTP 图标左距 10，阻止冒泡。打开中禁点、同尺寸加载旋转、提示随安装/启动变化。跨页单例合并点击，冻结实际运行项。无效实例提示且不发请求。
- OSP22 ADAPT。R/DashboardsPanel.ts performOpen → F/index.ts prepareDashboards、openDashboards。先 prepare，只有成功且 prepared 为 true、generation 是字符串（初始空串也有效）才带同一快照和代次 open。两阶段空闲各 120s，进度码 200 仅重置空闲，最长分别 16min 与 6.5min。错误、未知终态、超时释放监听计时器，迟到忽略。仅 http 回环 127.0.0.1、localhost、[::1] 可交浏览器，浏览器失败另报，禁止重放前两步。
- OSP23 REUSE。D parseOpenSearchBackendConfig、defaultProbeBackend。两阶段各自重读后端 yml，兼容扁平与嵌套键。http.port 缺省 9200，范围取首项，限整数 1–65535。安全未禁且 HTTP TLS 开启时拒绝。只探测本机 127.0.0.1 根路径，绕过代理，60s 预算、单次最多 2.5s、网络失败间隔约 500ms，首次网络失败补一次 1.8s HTTPS 判别。401/403 立即报认证不支持，其他非 200、无 version.number 或版本不完全一致均失败。不得替用户切换开发模式。
- OSP24 ADAPT。D prepare/open/openInternal 与 Q。按 version、path、bin 合并准备，打开额外区分代次；运行时串行，前次错误不阻断后续。准备 900s，读代次、观察、探测、取得 software-版本 锁、复验、检查安装与 Node、复验，仅返回代次。打开 300s，验证代次，持 lifecycle 锁再探测、复用或另取软件锁后启动。停止立即拒新、取消在途、先失效代次、排队收尾，所有 pendingStops 结束才解禁。跨进程 .coordination/generation 随机值原子发布，观察间隔 350ms。原锁按 PID+token 核验，75ms 可取消等待，未知所有者 5s 报错，死亡所有者须独占复验、隔离再删，失效回收者直接报错。释放核对身份，释放失败保留已完成结果。既有监管适配须验证跨实例等价隔离。
- OSP25 ADAPT。D dashboardsPaths、openInternal、createConfig。BaseDir/opensearch-dashboards/instances 下，按版号、绝对 path、绝对 bin 以 NUL 分隔做 SHA256 取前 20 个十六进制字符。各实例独立 launch.cjs、opensearch_dashboards.yml、data、logs、dashboards.pid、instance.json、start.out.log 和 start.error.log。有 PID、入口和配置时查命令同时匹配入口和配置，读 server.port，1.2s 内检查 /api/status 版本与监听归属才复用，健康复用不依赖静态包目录。只停止确认归属的不健康实例。新面板从 5601 起最多 80 个端口试绑回环，端口耗尽报错。保留无关配置，改写回环 host/port、后端 HTTP 地址、数据与日志目的地，剔除冲突的安全配置。原逐行正则对 ssl 子键和多行 YAML 有局限，回归须覆盖无损保留及冲突识别。
- OSP26 ADAPT。D startProcess、defaultReady、panelOwnsListener。落盘初始元数据，以安装根为 cwd，Node 参数 --no-warnings、--max-http-header-size=65536、--unhandled-rejections=warn、启动入口、-c 配置、-p 端口，生产环境和 OSD_PATH_CONF、OSD_HOME，输出追加。入口加载原 CLI，取得 PID 后更新登记。最多 60 次 /api/status，单次 2s，间隔 500ms，10s 心跳，认证拒绝、200 版本不符或 PID 非该入口和配置的回环监听者立即失败。超时保留有限末尾日志，复验代次后才返回 URL。写 PID 或二次元数据失败、未就绪或被取消也要回收已创建进程，补报清理失败。验证请求 worker 退出后进程和日志仍由监管持有。
- OSP27 ADAPT。F/index.ts、D stopInstance/stopAll、src/fork/BaseManager.ts、src/main/core/{ForkManager,IPCHandler,MCPTools,ServiceProcess}.ts。准备阶段不登记；成功打开独立登记面板 PID、实际 item、dashboardsOnly 参数和 companion 标记，不覆盖主服务，普通状态排除伴随项。单独停止只处理有效面板，校验 typeFlag、后端版本/路径/bin 和派生入口、配置、数据、日志、PID 路径。TERM 前核归属，仅刚创建且缺于旧快照的本次 PID 需补查。全部停止合并内存及持久记录，坏记录跳过并告警，检查目录失败须报告，独立项全部尝试，成功去重，PID 登记清除后才清元数据。验证切版、跨 worker、退出重开、停用、部分失败与伪造路径。

## 回归出处及待验项

原版以 git log --all -S、按路径历史和删除前提交比对，13fd3ec0 初始插件，e828d49d 接入面板，d6feaa21 改为真实 JVM 就绪检查并加入 TLS，89f834c4 改用带禁用提示的 ServiceSwitch。817241a3 将 versionBinVersion 接到共享缓存。885e2c2b 删除下列 scripts 用例，最后存在于 043533fa41973ca81e9bb3863a99314fb637bbe3。可在 ../FlyEnv 以 git show 043533fa:scripts/opensearch-dashboards-runtime-test.ts 复读，以下均为已读断言。

| 原测试 | macOS 对应验收 |
| --- | --- |
| plugins/opensearch/tests/startup.test.ts | OSP07–11。真实 JVM 与包装器、同配置异父、延迟事件、旧日志、SSL 早退、快照失败和超时。原启动器 CREATED 比对和最后一项外部实机夹具限 Windows，macOS 以现有进程监管做等价归属验证。 |
| plugins/opensearch/tests/tls.test.ts | OSP16–19。签名、身份、SAN、EKU、期限、无效 CA、保留注释和 DN、重复请求、输入副本、备份、失败后重试、跨页进度与释放。 |
| scripts/bin-version-cache-test.ts | OSP06。共享版本探测入口、指纹及失效，保留宿主缓存优化。 |
| scripts/opensearch-dashboards-backend-test.ts | OSP23。延迟上线、认证只请求一次、取消与停止打断探测。 |
| 同前缀 coordination-test.ts | OSP24。跨进程竞争代次、观察终止、等待取消、崩溃回收、未知所有者、死亡回收者不死等。 |
| 同前缀 lifecycle-test.ts | OSP11、22、27。准备无 PID、伴随登记、仅一次成功事件、双方互不短路、单独停止不伤主服务。 |
| 同前缀 process-test.ts | OSP26。真实子进程脱离请求 worker 后持续写日志，Windows 控制台细节不适用。 |
| 同前缀 renderer-test.ts | OSP21–22。重复点击、版本快照、心跳和监听清理、浏览器失败、缺失与空代次区分。 |
| 同前缀 runtime-test.ts | OSP20、23–27。准备不启动、跨进程失效、健康复用、Homebrew 复用不依赖归档、清理失败和取消安装后无迟到进程。 |

实窗待按固定 Vue、Main.vue 语言与主题上下文捕获。中英文、浅深色、常规最小宽度 800 及宽窗，同数据核对无版本、已装和探测失败、选版不同于运行项、面板准备和失败、仅 Homebrew、三份配置、开发开关与重启确认、CA 选择取消和结果、日志缺失与正常。历史测试和前审不能替代 macOS 实机结果。原版同层参照 src/fork/module/DbGate/index.ts 与 src/shared/LoopbackPort.ts 的端口选择，不因此扩大其他模块全量实测。

## 交叉复核

2026-12-16，os_plugin_pre 对[主清单](../modules/opensearch-plugin.md)复查。表内第 1 行覆盖 OSP01–05，第 2 行覆盖 OSP06–07，第 3 行覆盖 OSP08–11，第 4、5 行覆盖 OSP12–19，第 6 行覆盖 OSP21–22，第 7 行覆盖 OSP20、23–27，第 8 行及文末引用覆盖既存与删除测试和版本缓存。主清单已采用本文件的细目。

逐项回查更正后的四处边界。F/homebrew.ts:8 以 libexec/bin/opensearch 文件存在决定布局。R/Config.vue:110、185 的确认仅用于开发模式写入后的重启，TLS 停服后直接提交。D:241、730 分开后端回环响应与面板监听者验证，新增主服务归属检查已注明 ADAPT。D:513–567、911–948、1019–1022 明确内置 Node 优先、外部后备要求 v22、运行时队列和跨进程分层锁。3.9.0 仅为本机测试安装样本。

**APPROVED**　通过前置遗漏审查。尚需按主清单完成原版窗口基准、实现、独立后审及 macOS 实测。
