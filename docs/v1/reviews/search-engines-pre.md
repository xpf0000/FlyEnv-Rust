# 搜索引擎分类独立前审

Reviewer 为 source_review，抽取以下清单时未接收主清单，2026-12-30 macOS。原版 ../FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 干净，Rust main a8715b64e8bbe9b2e6c9ee9defabbe160453200d 已有大量本地修改。先前未读 Rust 实现与测试，只读锁定原版、迁移约束、UI 基准、历史与回归源码。以下是源码推导，未在原版实跑服务、UI 或测试。相对路径以原版为根，C = src/render/components，F = src/fork/module，P = plugins/opensearch，B = Server.BaseDir，A = Server.AppDir，K = Server.Cache，V = 完整版本，R = 当前安装根。下列 ID 用于独立对照，交换后映射和起点见文末，不构成已通过后审。

## 入口与共用行为

- S01　src/render/core/{AppModules,type}.ts、C/Aside/Index.vue:221–235,351–377，src/lang/{en,zh}/aside.json。由 components/*/Module.ts 的 searchEngine 加入搜索引擎（Search Engine），排在 FTP 后、对象存储前。AppModules 初排 asideIndex，侧栏实际按 typeFlag 小写字母序，加上用户同类自定义项在前，空组隐藏。内置 Elasticsearch、Meilisearch、Typesense、ZincSearch，Windows 不显示 Typesense。P/plugin.json + P/render/Module.ts、plugins/registry.json 唯一同类插件 OpenSearch，三平台启用后在 Meilisearch 与 Typesense 之间，可安装、启停、更新、卸载热重载。禁用时注销路由、删除旧模块状态、当前页回首页，加载失败不阻断主应用。不得默认把插件作为内置强开。Qdrant、Podman 配方不属此分类。
- S02　四组 C/{Elasticsearch,MeiliSearch,Typesense,ZincSearch}/{Module.ts,aside.vue,Index.vue} 和 P/render 对应文件。均 isService、isTray，isOnlyRunOne 默认 true。内置图标边长 28，内距依前列顺序 5/5/0/4，OpenSearch 30/6。src/render/core/ASide.ts、C/Aside/{Index,ServiceSwitch}.vue、groupService、src/render/store/brew.ts。显隐 setup.common.showItem，模块显示即扫描，隐藏已有安装则触发停止。点名称导航，开关阻止导航，指向当前 path+version 状态。未初始化、任何项忙、未选择、无版本四类禁用反馈，开关失败须恢复并提示。区分侧栏、托盘、默认启动组及普通组服务可见目标、用户手动与自启后台授权，不为后台补交互。
- S03　src/render/core/{Module.ts,Module/Module.ts}、src/render/store/brew.ts。AppModuleTab 按模块缓存，初始服务 0，挂载 checkVersion 读取 server.current.version，缺失转版本管理 1，后续扫描选中不自动扭转已打开页。新扫描按 path + version 合并，保留 run/running，同步静态安装标志、备注。无有效偏好时按排序取首个 version && enable 保存，无可用项不凭空选。BrewStore.currentVersion 另有 current 为空时取第一行并保存的分支。验证未预选冷进、有效偏好重开、失效路径、同版本不同路径、一个失败的版本与多个并存。模块扫描多次请求合并，超时不能被迟到响应覆写。
- S04　C/ServiceManager/{index.vue,setup.ts,customPath.vue,EXT/index.vue,EXT/store.ts,VersionErrorTips.vue}。标题、自定义目录、专属工具、右侧刷新旋转禁用。七列固定顺序为版本 140、路径自适应、备注 140、环境变量 100、别名 120、服务 110、操作 100，末两列右固定。版本文本仅 emit，无任一消费者绑定手选，启动目标才切换。路径点击打开，失败行红色弹出错误，前三行向下。备注双击/悬停笔编辑、200 字、清空、失焦或回车保存、Esc 撤销、持久化。PATH 悬停、应用/外部两种勾、忙态，别名逗号连接，更多菜单添加 PATH、别名，Windows 另删版本。目录弹窗 600，添加、替换、删除，目录选择支持新建与隐藏文件，取消不改，变更即保存，关闭变更弹窗重扫。控制区有停止态播放、运行态停止/重启、操作中单行转圈并禁同模块，禁止错误行启动。
- S05　F/Version/index.ts 分发内置，插件走自己 worker。src/fork/util/{Version,BinVersionCache}.ts，src/main/core/BinVersionCacheStore.ts。Unix 扫 /、/opt、/opt/local、/usr、自定义目录一层、which 路径、匹配的 Brew Cellar 及 A 两层，Windows 用自定义目录、where.exe 和 A。检查直接、bin、sbin，真实路径去重，cwd 为程序目录。按二进制真实路径、mtime、大小缓存非空成功，Windows 大小写归一，失败可重试，替换失效。TaskQueue 限并发，版本从输出提取 2–5 段，versionFixed 比较降序（测 1.9/1.10），不能只读目录名。保留错误行、命令和诊断，失败行不阻断成功行。
- S06　src/render/core/Module/{Module,ModuleInstalledItem}.ts、F/Base/index.ts:77–109,337–418,466–665、src/fork/util/ServiceStart.ts:464–630。独占服务不同版本先停后切，停止失败或取消保留旧选择、PID、运行态，不启动新目标。成功停后先更新 path/version/bin 再启动，传目标扩展参数和 interactive，重复启动/停止合并，360 s 总预算、超时解锁丢弃迟到。Unix Brew Cellar 版本原有尝试 unlink/link --overwrite --force 非阻断，不能无依据增加其他链接修改。Base 启动先检查版本、Unix bin、清理旧属主进程、校验 B/pid 可写，再模块启动。spawn 默认 cwd 是 dirname(bin)，同步环境后叠加模块环境，追加 B/<flag>/<flag>-V-start-{out,error}.log，清旧模块 PID，早退仅报告本次 stderr 及 exit/signal，一次错误。默认 2 秒、ES 5 秒存活且有正 PID，PID 保存失败仅诊断，B/<flag>/<flag>.pid 和 B/pid/<flag>.pid 区分。不可把 HTTP 或配置探测擅加为四内置启动成功条件。Unix ES/OS TERM，其他 INT，严格 10 秒退出检查，PID 候选需进程归属及后代树，快照或读取失败保留记录，外部活 PID 不能误杀。Windows 核实树和退出，重启 stop 必须成功，主进程登记、退出清理、意外退出另测。
- S07　C/VersionManager/{index.vue,setup.ts,static/index.vue,static/setup.ts}、src/render/core/Module/{Module,ModuleStaticItem}.ts、src/render/util/Brew.ts:50–95、F/Base/index.ts:715–871。macOS 小号源选择、官网、刷新，Linux 无官网，Windows 标题+官网和 Static，非插件四者默认 Static，即便单源也有选择器。源在内存按模块保持。表头/行高 59，库名和进度弹性，版本 200、是否安装和操作各 120。库名复制实际下载 URL，非官网按钮。排序归一化降序。内置冷查各发一次 POST https://api.one-env.com/api/version/fetch ，{app:flag,os:mac|linux|win,arch:x86|arm}，Windows 固定 x86，代理，30 秒，失败空。仅非空列表缓存 fetchVerion-<flag> 1 小时，刷新及安装后重读命中缓存只核 zip/bin。安装直接采用已有行 URL，缓存包优先，解包抛错清理后再 GET 一次，无额外版本查询、校验服务或统计。进度按有总量时更新、下载中行操作禁用，离页/刷新按 URL+version+bin 接回。完成再刷新静态与已装。原版缓存安装未验 bin、IPC code 0 可能 data=false 仍短暂已装，属缺陷，应保留已有安全发布与错误保护，切勿用假成功证明安装。反例需捕获多余请求和误发布。
- S08　C/ServiceManager/{delDialog.vue,VersionDeleteOperation.ts,VersionDeleteController.ts}、src/shared/VersionDelete.ts。静态卸载显示手动删除/定位与备注，限可证明受管目录才显示强删二次确认，短语 Force Delete。取消不写，删除前复核身份、停服务、删除时再核，同目录单任务，已删除后刷新失败不得重删。保留外部目录和用户数据。
- S09　C/VersionManager/brew/{setup.ts,index.vue,Controller.ts}、src/fork/util/Version.ts:brewInfoJson。仅 Meilisearch、Typesense 和启用的 OpenSearch 使用 Homebrew，均无 MacPorts/SDKMAN 选择。区分缺管理器、brew 错误、空、混合成功，选择的 brew 执行 info --json --formula，批失败多个时逐项补读。数量排序、安装/卸载命令复制、真实内嵌终端、升级检查、清理、取消、关闭重开、任务完成后重读已装，单个失败不能吞没成功。Typesense 另有 T02。
- S10　C/Conf/{index.vue,setup.ts,common.vue,commonItem.vue}。默认无软折行源码，按模块持久化切换偏好，Ctrl/Cmd+S，未变跳过。无目标、缺文件及 Unix /etc、/private/etc、/opt/local 只读。底栏顺序为可选源码/常用，定位、保存带未保存标志、可选加载默认，导入、另存，可选文档外链。导入 5 MiB 上限，默认与导入仅改草稿，取消不变，另存默认 apache-custom.conf 和各自过滤扩展。原版 getDefault/loadCustom 更新 config 可能令立即保存误判未改，需核磁盘。写成功后反馈，当前服务运行且空闲约 800ms 后重启，补偿与重试有界，写失败不重启。M/T/Z 打开配置缺主文件或首次启动调用 initConfig，先主后默认，主存在则不重置主或补默认，不能仅因打开服务/日志创建。ES/OS 配置取当前安装。
- S11　C/Log/{index.vue,setup.ts,tool.vue}。只读软折行、选择复制查找、跟随变更，切页释放 watcher。空文件与缺文件分开，缺失本地化无日志并禁用，底栏定位、刷新、清空。读失败走已有权限回退，清空失败保留文本，Windows 另有写回退。核实追加、轮转、切版、长行、正确目标。
- S12　src/main/core/{mcpToolMetadata,MCPTools}.ts:19–30,502–622,707–800 和 F/Base/index.ts:list*。四内置均可 MCP 生命周期、查询、安装，不是数据库模块，OpenSearch 不在三个白名单。MCP 版本缺省首启用项，显式要求版本及可用，文件查询显式版本或运行项/首已装，只返 name/path/exists。MCP install_service 与页面不同，先重新查目录取目标，安装再刷新并携带结果通知 renderer。MCP start 直接传 v，不传 Meili UI 扩展目录，四内置不在 MCP SINGLE_INSTANCE_SERVICES 集合，切勿把 UI 的 current 持久化照搬到这里。服务登记与退出共用。
- S13　UI 同态核验沿 Main.vue 的 ElConfigProvider，src/render/style/{index,light,dark}.scss、C/Aside/Index.vue、各自 Index.vue。侧栏展开 280/收起 45、名称/开关独立、顶部退出/日志/组/折叠，设置在底，分类可滚，右侧顶部分段 mt-3，圆角 8、padding 4、gap 2、按钮高 28，卡片正文和底栏滚动边界。对照中英文浅深、默认 1200×800、可达窄窗与宽窗、键鼠、焦点、IME、空态/已有两版/忙/失败/恢复/目录弹窗/菜单/切源/长内容。不能拿仅预置选版本后的截图证明冷进。

## Elasticsearch

依据 C/Elasticsearch/*.vue、F/Elasticsearch/index.ts:32–252。

- E01　六个顶级标签依次服务、版本管理、elasticsearch.yml、jvm.options、log4j2.properties、日志。三个独立源码页指向当前 path+version 的 R/config/<同名>，扩展 yml/options/properties，默认编辑语言 ini。无常用、恢复默认、配置外链、额外文件选择器、服务 Web UI。日志只看 R/logs/elasticsearch.log。MCP 还列 elasticsearch_server.json、elasticsearch_deprecation.json、gc.log，缺 R 时均空。
- E02　仅 Static，版本官网 https://github.com/elastic/elasticsearch ，行名 Elasticsearch-V。A/elasticsearch/vV/bin/elasticsearch（Windows 加 .bat），K/static-elasticsearch-V.tar.gz（Windows K/elasticsearch-V.zip），解包提起子目录。brewinfo/portinfo 存在但页面明确禁用。探测 --version 取 Version: 数字。
- E03　ES_HOME=R，ES_PATH_CONF=R/config，模块 PID B/elasticsearch/elasticsearch.pid，Unix 只用 -p PID文件，保留前台、5 秒存活，Windows CMD -d -p PID文件，最多 120×1s，亦核实 app PID 登记。Unix 孤儿检索 org.elasticsearch.server/org.elasticsearch.bootstrap.Elasticsearch 再核归属。不要擅加安全配置、HTTP 探活、下载 JDK。

## Meilisearch

依据 C/MeiliSearch/{Index.vue,aside.vue,setup.ts,Config.vue,Logs.vue}、F/MeiliSearch/index.ts:35–238、static/tmpl/{macOS,Linux,Windows}/meilisearch.toml、src/lang/{en,zh}/meilisearch.json。

- M01　四个标签服务、版本管理、配置文件、日志。服务左侧文件夹后为运行时绿色 20px HTTP 图标，后接始终可见的工作目录文字、可点省略路径、编辑笔。无版本显示 needSelectVersion，setter 不写。工作目录存 localForage flyenv-meilisearch-storage-dir 按 bin 键，选择目录后持久化，不立即重启/搬数据。取消不动。启动按目标 bin 取覆盖，否则 B/meilisearch/<major.minor>，即使自选也先创建默认目录。对照同次切换 A→B，两个目录含不同业务标记，确认实际 cwd 切到 B。图标以任一 run 触发，点击重新读主文件第一条包含 http_addr 的行，按最后等号及冒号提取端口，缺字段 7700，固定 http://127.0.0.1:端口/，缺文件不打开。注释命中是原版边界。
- M02　Static + Homebrew meilisearch，官网 https://github.com/meilisearch/meilisearch/releases ，行名区分 MeiliSearch-V。Unix A/meilisearch-V/meilisearch、K/meilisearch-V，原版直接复制单文件设执行权并 --version 验证。Windows A/meilisearch/V/meilisearch.exe、K/meilisearch-V.exe，验证失败移除目标。探测 --version 解析小写 meilisearch 数字。原版 Unix chmod 0777 与保护边界需分开处置。
- M03　B/meilisearch/meilisearch.toml 与 meilisearch.default.toml 跨版本共享，原版三平台模板字节相同，SHA256 42fe5088bc6245cffbc3e90b683bfdfdca1ed7937dcb21cf0ef51ffad6d08d16。--config-file-path 主文件，cwd 如 M01。日志只显示 meilisearch-V-start-error.log，MCP 同时列 start-out、start-error 及主/默认配置。配置过滤扩展 conf，源码 ini。文档按钮原始地址 https://meilisearch.axllent.org/docs/configuration/runtime-options/ ，不能自行替换。
- M04　常用页并非平铺。C/Conf/common.vue 取字段 type 首次出现顺序生成六个默认展开、可独立收起组，组内 2/3/4/5 列随 md/lg/xl/2xl，gap-4。每张卡片复选框、截断名称、问号本地化帮助、整宽字段，未启用禁用编辑。以下为 28 字段组内顺序，括号说明控件与无活动值时的初始值，实际勾选取配置中未注释的项。布尔均 false/true 下拉，默认 false。
  - General 为 db_path（目录 ./data.ms）、env（development/production）、no_analytics（布尔）、log_level（OFF/ERROR/WARN/INFO/DEBUG/TRACE，默认 INFO）。
  - Network 为 http_addr（localhost:7700）、http_payload_size_limit（100 MB）。
  - Security 为 master_key（空文本）、ssl_cert_path（文件）、ssl_key_path（文件）、ssl_auth_path（目录）、ssl_ocsp_path（文件）、ssl_require_auth、ssl_resumption、ssl_tickets（三布尔）。
  - Performance 为 max_indexing_memory（2 GiB）、max_indexing_threads（裸值 4）。
  - Backup 为 dump_dir（目录 dumps/）、import_dump（文件）、ignore_missing_dump、ignore_dump_if_db_exists、schedule_snapshot（三布尔）、snapshot_dir（目录 snapshots/）、import_snapshot（文件）、ignore_missing_snapshot、ignore_snapshot_if_db_exists（两布尔）。
  - Experimental 为 experimental_enable_metrics、experimental_reduce_indexing_memory_usage（两布尔）、experimental_max_number_of_batched_tasks（裸值 100）。
  - 目录或文件选择器用当前值作起点、可见隐藏文件，目录可新建。500ms 深监听同步源码，字符串双引号、布尔与裸值不加引号，启用缺字段前插、停用移除，CRLF 归一。原版 split('=') 再 join(' ') 会损失内含等号的值，宽松正则会误伤同前缀键和注释，需保留既有数据保护。检查外部未知键、含等号、取消、切换及快速保存，核磁盘和实际启动效果。

## Typesense

依据 C/Typesense/*.vue、Module.ts、F/Typesense/index.ts:35–237、C/VersionManager/brew/setup.ts:126–141。

- T01　仅 macOS/Linux 正式入口，服务、版本管理、配置文件、日志，无额外 Web UI。Static + Homebrew，官网 https://typesense.org/downloads ，Typesense-V，A/typesense/V/typesense-server、K/typesense-V.tar.gz，解包上提。Windows fork 里有 .exe/.zip 不意味着页面受支持。--version 正常/非零退出都要从 stdout/stderr 查 Typesense 数字，其他内置不能套用非零退出特例。
- T02　首次 Homebrew 有 BrewCellar、空目录、未在安装/查询、typesenseBrewInitiated 为假时并行 addTap('typesense/homebrew-tap') 与 fetchData，回调置已尝试并保存，data===2 再尝试 fetchData，有进行中保护。不可将 tap 成功作为首批查询前置。brewinfo 基础名 typesense/tap/typesense-server，另搜索此全名的 @数字点版本并取 brewInfoJson。核实部分失败、空、刷新、重开不重复添加。
- T03　B/typesense/typesense-server.ini 及同名 .default，内容先 [server]，依次 api-key = xyz、data-dir = B/typesense/data、api-port = 8108、enable-cors = true、cors-domains = *、结尾换行。无常用或配置文档链接，扩展 conf。打开配置不会建立数据或日志目录。启动 mkdir log，读取 INI [server] data-dir 优先根 data-dir 再默认，缺目录创建后才等待 600ms，执行 --config=<ini> --log-dir=<B/typesense/log>。日志 B/typesense/log/typesense.log 无须当前版本，MCP 同一日志及主、默认。相对目录 mkdir 取原 fork 当前工作目录，程序 cwd 为 bin 目录，分开核实，勿假定以配置文件为基准。

## ZincSearch

依据 C/ZincSearch/*.vue、F/ZincSearch/index.ts:26–265。

- Z01　服务、版本管理、配置文件、日志、错误日志五页，任一运行显示绿色 HTTP 按钮，600ms 提示 ZincSearch UI。点击重读 B/zincsearch/zincsearch.env，解析 ZINC_SERVER_ADDRESS/PORT，空或缺文件默认 127.0.0.1:4080，0.0.0.0 与 :: 改回环，其他地址保留，http://host:port/。日志按选中 bin 对应 zincsearch-V-start-out.log 和 -start-error.log，不共用。MCP 同两日志及主、默认配置。
- Z02　Static 单源，官网 https://github.com/zincsearch/zincsearch/releases ，ZincSearch-V，A/zincsearch/V/zincsearch[.exe]、K/<URL pathname 文件名>。解包上提，Unix chmod 0755，macOS binXattrFix。扫描在每个 bin 旁先检查 .env，不存在才创建同级 data 及 .env，初始值同主模板六项但数据指向该 bin 的 data，无标题注释。已有 .env 不覆盖也不补 data，准备失败只禁用该行且不执行探测。再以 version 子命令匹配大小写不敏感 zinc version v?数字，缺结果转 null。此动作发生在版本缓存读取前，须处理既有外部路径保护，不能对任意目录扩大写权限。
- Z03　共享主文件 zincsearch.env 和 .env.default 与扫描文件独立，模板带标题和文档注释，六项为 ZINC_FIRST_ADMIN_USER、ZINC_FIRST_ADMIN_PASSWORD（原版均 admin）、ZINC_DATA_PATH=B/zincsearch/data、ZINC_SERVER_ADDRESS=127.0.0.1、ZINC_SERVER_PORT=4080、ZINC_LOG_LEVEL=info。仅源码，语言 ini、扩展 env、文档 https://zincsearch-docs.zinc.dev/quickstart/ 。启动逐行 trim 忽略空/#，首个等号分隔，剥首尾引号、保留其余等号、重复键后者覆盖。仅用户、密码、数据路径和端口缺失/空时回填，不能额外强制地址或日志级别。创建实际数据路径，传环境无附加参数，cwd 在 bin 旁，2 秒等待。验证 ZINC 自定义键、含等号、空值和别名目录，保留安全过滤与脱敏。

## OpenSearch 插件

依据 P/{plugin.json,render/{Module.ts,Index.vue,Config.vue,Logs.vue,LocalTLS.ts,store.ts,DashboardsPanel.ts},fork/OpenSearch/{index,homebrew,version,security,startup,tls,dashboards,coordination}.ts}。以下仅在插件安装、启用、平台适配时成立。

- O01　四个标签服务、版本管理、配置文件、日志。页面开时若 installedFetched 为假即主动扫描，先清目录缓存，bin/opensearch[.bat] 优先，再常规探测 --version 取 Version:。macOS 无 Static，原 in-memory static 改 brew，Homebrew opensearch，官网 https://opensearch.org/downloads/ 。原公共源默认在仅有 MacPorts 时可能取隐藏的 port，这是源默认边界。Linux 可 Static + Homebrew，Windows Static。P/fork/OpenSearch/version.ts → src/fork/util/OnlineVersionFetch/base.ts 使用 GitHub opensearch-project/OpenSearch tags?page=1&per_page=1000，严格三段 ≥2.19.0，各 major.minor 降序 HEAD 试官方包，首个 2xx/3xx，非内置版本 API。A/opensearch/vV/bin/opensearch[.bat]，K/static-opensearch-V.tar.gz 或 .zip。Linux x64/arm64，Windows x64，macOS 无静态包请求。
- O02　配置是一个顶级标签，卡头二级分段 opensearch.yml、jvm.options、log4j2.properties。每个优先存在的 R/libexec/config/<file>，否则 R/config/<file>，缺当前版本仅卡头不造文件。无加载默认，只有 yml 可切常用且语法 yaml。其余为 ini。日志解析 yml 顶级 path.logs 与 cluster.name 字面标量，缺值取 home/logs 和 opensearch，显示 <cluster>.log，日志 UI 不列 server/deprecation/gc。后端 home 按 R/libexec/bin/opensearch 是否存在决定 R/libexec 或 R，和 UI 逐文件判断不同。
- O03　P/fork/OpenSearch/index.ts + startup.ts。保留 wrapper，cwd=home，OPENSEARCH_HOME、OPENSEARCH_PATH_CONF，Unix -p <PID>，Windows 编码 PowerShell 隐窗 -s -p，敏感参数不记日志。删除旧 PID，捕获 start-out/error 和集群日志游标，500ms 只通过初步存活，之后每 500ms 最多 120s 检测，PID 属于此次启动树、Windows launcher 创建时间不变、JVM 主类 org.opensearch.bootstrap.OpenSearch 及精确 -Dopensearch.path.home/conf、仅本轮新增的 Node started 文本或 JSON 事件，全部满足才发启动成功并登记 JVM PID。读新日志 64KiB 尾，轮转/截断重置。旧日志、外来同名进程、异常退出、无效 PID、快照错误和超时均失败，报告最后日志并只回收此次树，保留附带清理错误。服务启动与 TLS 配置互斥。
- O04　P/render/{Config.vue,store.ts}、P/fork/OpenSearch/security.ts。常用页首行开发模式开关及说明。以规范化安装路径持久化 flyenv-opensearch-dev-mode，首次、切版本、转常用和 TLS 后读取实际 plugins.security.disabled: true。忙/无版本禁用。同路径合并重复应用，启用时移除原 disabled，其他活动 plugins.security.* 行加 # flyenv-dev-mode: 标记，再加 disabled true。关闭时只恢复带标记行并移除 disabled，保留无关内容。直接写盘后重载编辑器、停用时提示管理员说明、提示需重启。运行或忙时询问，取消保留配置不重启，确认才重启。
- O05　P/render/{Config.vue,LocalTLS.ts}、P/fork/OpenSearch/tls.ts。常用下方本地 TLS 标题、说明、两行证书/私钥文本框及独立文件选择、配置按钮、停服说明，默认 B/CA/FlyEnv-Root-CA.{crt,key}。无路径/运行/忙/缺输入禁用，后端复核实际进程且禁止启动中。操作快照、单任务、跨页可见进度，120s 超时退订不重放。验证用户 CA 及密钥配对、有效期、签发用途，分离节点和管理员身份，节点包括 localhost/主机名/127.0.0.1/::1。仅平铺安全配置，保留既有 DN 数组和无关键及注释，拒绝冲突的存储类型、嵌套或无效身份。新建 config/flyenv-tls/<uuid> 0700，5 个 0600 文件 root-ca.pem、node.pem、node-key.pem、admin.pem、admin-key.pem，不复制 CA 私钥。保留原权限备份 .flyenv-<uuid>.bak，临时文件，重读防并发修改后原子替换，失败仅清本次目录和临时文件。成功显示同版本备份路径、初始化提示、打开证书目录，刷新文件和开发模式，不替用户启动。
- O06　P/render/{Index.vue,DashboardsPanel.ts}。工具区首个 run && !running、有 version/bin/path 且正安全整数 pid 的真实运行行显示绿色 HTTP，不依赖当前选中。点击快照，重复点击共用一次，禁用转圈、tooltip 显示安装/启动，离页保持。prepareDashboards 返回 prepared=true 和字符串 generation（空串合法）才 openDashboards 同快照及 generation。200 是进度，2 分钟空闲、准备 16 分钟、打开 6.5 分钟，终态退订。只开 http 回环，浏览器失败独立报错，不重跑已完成请求。
- O07　P/fork/OpenSearch/{dashboards,coordination}.ts。准备阶段先探后端，禁止启动面板。读取 yml flat/nested http.port（默认 9200，范围首端，1..65535）、有 security.disabled 时忽略 TLS，否则 HTTPS 配置拒绝。GET 127.0.0.1 根不经代理，60 秒内网络错重试并最多一次 HTTPS 识别，401/403、非 200、版本不一致均拒绝。准备按版本锁，校验 Node。打开按 lifecycle 锁后重复探后端，是第二次必需调用。macOS 先查 Cellar/opensearch-dashboards/V 包版本和 CLI，不在才 brew info --json --formula opensearch-dashboards，stable 精确匹配才 brew install --force-bottle，重查，拒绝含 securityDashboards 的已有包。Linux x64/arm64 和 Windows x64 按相同版本官方包下载解包，校验 CLI+package 版本，仅移除新 staging 中 securityDashboards，替换失败还原旧版本。仅查包内 Node 或 macOS bin/use_node 指定 v22，不隐式安装任意 Node。
- O08　实例按 version+绝对 path+绝对 bin 的 SHA256 前 20 位，B/opensearch-dashboards 下 versions/vV、instances/<id> 与 cache/staging/.coordination 分开。PID/启动文件/配置/回环监听和 /api/status 200 精确版本都通过才复用。否则只回收已确认属主的旧面板，从 5601 起探 80 端口，生成绑定回环的配置，保留无关项，写数据目录、日志、launch.cjs、instance.json 和 PID。Node 环境 production、OSD_PATH_CONF、OSD_HOME，启动后查 /api/status 最多 60 次，校验版本与监听者。失败/取消回收本次子进程。跨 worker 的 generation、锁、超时、停止导致准备失效，防止迟到启动。
- O09　P/fork/OpenSearch/index.ts:_stopServer 和 dashboards.ts:stopInstance,stopAll。面板独立登记 companion、专属停止参数，不作为主服务状态。停主服务与面板须分别尝试、聚合失败与已成功 PID，均成功才发成功事件。只停面板不动主服务。中止进行中任务、失效旧 generation、恢复有效磁盘实例记录、核对路径和 PID 归属，跳过不可确认的外部实例，清理失败留痕重试。

## 历史与回归来源

- 已运行 git log -- <path>、git log -S <symbol> --all -- <path>、git log --all --diff-filter=D，查阅对应 git show。4ce79270 将 ES Unix 从 -d 切换到前台 spawn 5s。c9414b56 引入 Typesense findInError。963af8ee 将 Zinc 从 GitHub releases 改为统一 API。292a6cb0 修复 Meili 使用目标版本目录、独占启动合并。f84aed13 保留交互意图和超时，817241a3 引入版本缓存。d6feaa21 将 OpenSearch 从仅存活判定改为真实 JVM 和新增 started 并引入 TLS。
- 现存 scripts/service-start-diagnostics-test.ts:130–185 覆盖旧日志不能污染新失败、中文、非零和信号、ENOENT、早退、成功 PID。scripts/homebrew-upgrade-query-failure-test.ts 测部分失败、Linux 实际选中 Brew。scripts/renderer-operation-boundaries-test.ts:551–575 核实 OpenSearch 真正运行项、独立请求控制器和去重/退订。P/tests/startup.test.ts、P/tests/tls.test.ts 覆盖旧日志、PID 替用、TLS 缺失、证书身份与密钥保护、失败重试、跨页去重，真实 OpenSearch 测试限 Windows 且需 FLYENV_OPENSEARCH_TEST_ROOT。
- 885e2c2b 删除的脚本最后存在于 043533fa41973ca81e9bb3863a99314fb637bbe3。scripts/postgresql-pgadmin4-test.ts:1093–1102 明确 Meili 扩展参数不得读 currentVersion。scripts/service-spawn-smoke.ts:130–135 有 ES 9.4.2 fixture。scripts/bin-version-cache-test.ts、service-stop-snapshot-regression-test.ts、service-stop-batch-test.ts 检查有效缓存、失效与失败保留、停止快照及 PID。scripts/opensearch-dashboards-{backend,coordination,lifecycle,process,renderer,runtime}-test.ts 覆盖网络拒绝、跨进程 generation、部分停止、真实拆离子进程、准备与打开、失效/空 generation、重入/复用、超时与浏览器失败不得重放。
- 已识别原版疑点需在双向反查时单独处置，例如可写外部目录、危险文件权限、默认凭据、配置编辑同前缀/含等号、保存默认草稿、隐藏源默认值、解包误报。已存在的安全和数据保护保留，不能把发现的缺陷转成新增产品需求。需按真实入口收集请求、文件、子进程、终态与状态图证据，区分应用、MCP、插件和受控替身，尚无实测结论。

## 补充样式、任务与缓存反例

- S02/S04　src/render/style/index.scss:226–345,2656–2788,2887–2897，当前版本文字和路径 #409eff，非当前停止行的播放按钮默认隐藏、悬停出现，路径悬停 #fdab1f、错误 #f56c6c，忙禁用图标 #7c7c7c。主区 8/14/0，正文 20/8/20/0，卡头 14/12，文档内距 8，刷新图标 24。C/Aside/ServiceSwitch.vue 右侧禁用原因提示延迟 400ms。C/StartupGroup/class/StartupGroupRuntime.ts:27–34,88–96,121–149 保存 versionPath/bin，执行按 path 取已装目标，传本次交互意图，不沿页面当前标签推断目标。
- S04/S07　C/ServiceManager/EXT/store.ts 读 PATH 20s 超时、60s 间隔，别名按 bin 保存。src/render/core/Module/syncStaticInstalledFlags.ts 以每个具体包的 bin 存在性更新静态勾选，不能把其他路径的同版本判为本包已装。文件探测失败不影响已装主扫描。下载中为加载态禁用操作，静态表无专属取消按钮。

## 交换与处置

source_review 交换后核对原版、主清单及 Rust 存量，前审 APPROVED，仅限按以下范围实施。[双向计划](search-engines-plans-pre.md) 冻结 42 项。共用 S01–S13 按各模块实际可达入口验收。主清单 SHA-256 为 dada845ee5854cb0e21b9bb3b3c9638de25faa8c6afe6952af7879bbda403c24。在任务开始时保存的 start/ 逐文件复算下篇 dirty。禁止用后续修改覆盖起点。

- 各 Module.tsx 核对 ServiceManager 的 selectFirst、bindRowStop、keepColumns、commandsFirst、versionLabelOnly，含无选择冷进、旧路径、非当前行停止及菜单多出详情。验证用户组、托盘、侧栏和 MCP 真实控制链。四内置核对安装及文件白名单。OpenSearch 仅插件入口，沿用启停和卸载清理。
- ES/ME/TS 起点缺完整版本管理，按 E02/M02/T01–02 增补。github_release.rs 已走原接口及一小时缓存，复用时核请求次数和缓存损坏。官方包按真实布局含 ES 的 JDK 合法链接验收。下载、解包、发布、删除保留路径与数据保护。ES 缺配置时仅保留现有明确授权私有开发节点，真实发行目录不得擅自初始化身份、降级安全或改变启动条件。
- Meili、Typesense 的 new 早建文件或目录，核对 S10 的写入时机和已有主配置。Meili settings.rs 对导入、SSL、实验项、网络及外部存储有限制，M04 按项比对写盘、回读及进程，不以卡片可见代替。T02 的 tap 名与公式名分开，CatalogOperations.checkTap 和 brew.rs 的缺 tap 报告要连通，保留已有系统写入确认，首批查询独立。
- ZincSearch 保留已有扫描不向安装目录写 .env、密钥遮蔽和真实监听者校验。Z01/M01 分开记录点击重读与运行快照。私密字段、外部路径、PID 和数据归属等既有保护依 AGENTS.md 保留，明确受限效果，不授权扩大。每项可独立失败的子步骤在双向证据定位，功能未通、平台未验或差异未解不得关闭。后审另验 diff、系统结果与同状态截图。
- 交换后抽查原版隔离复拍 original-meilisearch-800-zh-dark-common.png 为两列，1200-en-light-running 为绿地球、工作目录与行内暂停和重启。单行模拟侧栏不证明真实开关与分组。复拍入口见 tests/parity/original-renderer/search-captures.cjs。
