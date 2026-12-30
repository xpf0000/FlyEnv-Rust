# 搜索引擎的 macOS 验收

本轮对照 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 和 FlyEnv-Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，保留任务开始时的未提交内容。平台为 macOS 15.0.1 arm64、NSH 0.8.1。修订号用于定位工作区起点。每份记录的实际结果包含本次修改。逐项来源、任务范围和既有变动摘要见[独立前审](../../../reviews/search-engines-pre.md)及[冻结的 42 项计划](../../../reviews/search-engines-plans-pre.md)。

| 入口 | macOS 版本源 | 真实运行 | 结果 |
| --- | --- | --- | --- |
| Elasticsearch | Static | 8.19.27、9.6.0，自带 JDK，文件域与两种 TLS | [实测](elasticsearch/checks.md) · [双向](elasticsearch/parity.md) |
| Meilisearch | Static、Homebrew | 1.24.0、1.51.0，共享 TOML、独立索引 | [实测](meilisearch/checks.md) · [双向](meilisearch/parity.md) |
| OpenSearch | 启用插件后仅 Homebrew | 官方插件 0.1.1，3.9.0 引擎与同版 Dashboards | [实测](opensearch/checks.md) · [双向](opensearch/parity.md) |
| Typesense | Static、Homebrew | 29.1、30.2，API 与 peering 同一进程 | [实测](typesense/checks.md) · [双向](typesense/parity.md) |
| ZincSearch | Static | 0.4.10、1.0.0-beta3，浏览器、双日志和认证搜索 | [实测](zincsearch/checks.md) · [双向](zincsearch/parity.md) |

[实测终端摘录](processes.md)可按版本核对索引重开、启动组与托盘、超时重试和 MCP 操作。

## 同状态对照

[侧栏的来源、位置和公共回归](sidebar.md) · [英文浅色](navigation-en-light.png) · [中文深色](navigation-zh-dark.png) · [折叠侧栏](navigation-folded.png) · [停用 OpenSearch](navigation-disabled.png)

| 模块 | 选取的页面 | 原版和新版 | 运行态 |
| --- | --- | --- | --- |
| Elasticsearch | jvm.options，1200 × 800 | [Vue](elasticsearch/original-tab3.png) · [TSX](elasticsearch/native-tab3.png) | [9.6.0](elasticsearch/running.png) |
| Meilisearch | 常用配置，800 × 600 | [Vue](meilisearch/original-common.png) · [TSX](meilisearch/native-common.png) | [1.51.0](meilisearch/running.png) |
| OpenSearch | 服务，800 × 600 | [Vue](opensearch/original.png) · [TSX](opensearch/native.png) | [受控 wrapper](opensearch/running.png) |
| Typesense | Homebrew，800 × 600 | [Vue](typesense/original-brew.png) · [TSX](typesense/native-brew.png) | [30.2](typesense/running.png) |
| ZincSearch | 错误日志，1480 × 800 | [Vue](zincsearch/original-tab4.png) · [TSX](zincsearch/native-tab4.png) | [0.4.10](zincsearch/running.png) |

另见 Meilisearch [底部实验字段](meilisearch/last-field.png)、[从启动组启动](meilisearch/startup-group.png)和[运行中重新选择目录](meilisearch/startup-directory.png)。四个内置模块的服务表对照图和侧栏图标尺寸在各自的实测页。保留完整窗口以便复核布局，标题区、字体、按钮阴影、编辑器及工具提示的渲染受原生控件影响。

四个内置服务在 800、1200、1480 点各采一组运行态对照。原版按 ASide.ts 选择同一条 reactive 行，检查图标已经变为运行中。截完运行态再点停止，等表格恢复，逐帧断言其余页面图标处于停止态。新版用实际程序启动，核实监听归属、停机与版本选择。800 点中文深色对照见 [Elasticsearch 原版](elasticsearch/original-running.png) 和 [新版](elasticsearch/native-running.png)、[Meilisearch 原版](meilisearch/original-running.png) 和 [新版](meilisearch/native-running.png)、[Typesense 原版](typesense/original-running.png) 和 [新版](typesense/native-running.png)、[ZincSearch 原版](zincsearch/original-running.png) 和 [新版](zincsearch/native-running.png)。Elasticsearch 原版夹具显示 9.4.4，新版运行 9.6.0。安装路径、版本文字与运行 PID 不参与几何比较。

[界面逐项复核](display.md)列出卡片、双层配置、文件选择组、编辑器着色和公共回归。内置模块用 2× 截图测位置和颜色，OpenSearch 用单独的 1× 原图检查裁剪与阴影。每个模块的服务、配置和日志页都通过正式页面加载。

## 本轮定位并验证的边界

- 在原版和新版的两倍图上独立提取横向分界线。首轮 41 对窗口存在超差。服务和版本页标题总高修为 59 点，Meilisearch 卡片标题为 49 点，缩窄时按原版换行。检查按状态覆盖空表、已装、运行、Static、Homebrew、配置和日志。允许同一条线误差 0.5 点，即一个物理像素。此项只衡量指定位置，不断言整窗像素相同。

- 五个模块的原版 Index.vue 每次挂载都执行 checkVersion。实窗在没有选择时手动打开服务并刷新，当前页保持。离开后再回来，重新进入版本管理。窄窗侧栏只显示图标，1200 和 1480 点窗口分别验证无版本的英文和中文原因。
- 执行固定提交的 versionFilterSame、versionFixed 和 versionSort。重复程序取首次发现，移除重复后按发现顺序的逆序进入稳定排序。1.24 和 1.24.0 等价，1.25 排在二者之前。应用接口测试将前两个目录对调，确认同分行随之换位，序列中加一个链接路径未产生第三份副本。原有来源和归属校验独立保留。仅本轮五个提供方采用此顺序。
- 原版 ElProgress 对没有百分比的任务显示 0%。从静态表的同一行分别注入零字节和 1024 字节，尚无总量时保持 0% 和空轨。四个内置模块的 25% 轨道都是 281 点，填充 70.5 点。进度协议保留字节数和未知总量。首次列表查询显示原版加载文字，无可用版本时显示独立空态。
- 在内存目录中执行固定提交的五个 fork 入口使用的 versionLocalFetch 和版本比较函数。50 组检查覆盖系统目录、自定义目录、命令查找、同名入口、软链接、安装目录与 Cellar 混合。四个内置模块优先直放的程序，插件优先 bin/opensearch。Typesense 的扫描名是 typesense-server，Cellar 目录筛选使用 typesense。
- 原版 Unix 通过 which 的首个结果找真实目录。首轮应用接口对两个 PATH 命中返回了两项。修正后只列第一项。明确将第二项的目录加到自定义目录后恢复两行，第二项属于环境变量目录，但不标作当前命令。受管目录与自定义入口重叠时，排序沿用原版，归属仍由既有的原生校验决定。原版按真实目录首次访问记住深度，因而从较浅入口走过的子树，不因较深入口而扩大搜索。使用访问过的目录和边重建顺序，不重做文件读取。
- Homebrew 复用同一批已验证的环境探测。临时目录名字刻意与 fallback 先后顺序相反，首轮按路径排序的断言失败。修正后优先 PATH 上当前 brew 的 Cellar，其次依次取备用目录，公共 roots 仍维持之前的排序。空管理器和已发现管理器在两套视图下分别执行 0 次和 2 次查询。没有为排序增加请求。
- 同一可执行程序可由较早的 nanobrew 和较后的 brew 链接到达。原先按真实路径去重会漏掉第一个 brew。用两个不同程序与一个链接验证当前目录。删除链接时曾使两个程序的调用次数从各 2 次增加到 4 次。优先项单独取自 PATH，把它与真实程序的缓存条件分开后，移除和恢复链接都能切换优先顺序，两个程序始终各调用 2 次，链接本身为 0 次。普通模块的探测代次未改变。
- 冷进、旧选择和备注分别验证。无有效选择时先到版本管理，有效的旧 path 与 version 可恢复第二行。手工导入旧资料时，设置页的预览、执行、结果与持久化文件逐层比较。四个内置服务和启用的 OpenSearch 均保留模块、版本、程序和安装目录四项组成的备注键。只有旧路径键时，实窗编辑后转为四项键。
- Meilisearch 使用原版六组 28 项，检查中文与英文共 56 条提示。原版 commonItem.vue 的文本框与选择框采用 Element Plus 默认的 11 点与 12 点内距。NSH 的实际边框占 1 点，用 10 点与 11 点内距。按实际文字起点复验 db_path 和 env。修改前在三个宽度下分别偏左 2.5 点和偏右 1 点。修改后最大的起点偏差为半点，选择框起点一致。卡片按原版 --el-box-shadow-light 使用浅色蓝影或深色黑影。1023、1024、1279、1280、1535、1536 点宽时分别显示 2、3、3、4、4、5 列，窄窗滚到底部仍可保存末项。配置中的磁盘路径和密钥沿用保护。未授权目录受限，客户端 CA 文件用源码路径验收。原版同名常用字段仍是目录选择器。
- Meilisearch 用原版 Vue 和新版 NSH 各自的输入框重做一次分段编辑。输入 100 和一个空格，停顿超过 500 ms 后再输入 MB 和尾随空格。初稿会丢掉中间空格。修正后两个源码页都得到 `http_payload_size_limit = "100 MB"`。粘贴带首尾空格的地址、整数和路径，手工保存、立即保存及导入后比对的四个 NSH 用例通过。
- TLS 实测覆盖 1.24.0、1.51.0，每个版本均用临时客户端证书单独连接。服务端和客户端使用不同密钥。早期尝试让桌面进程代用户执行 HTTPS 探测，在要求客户端证书时把已启动的实例误判成失败。正式实现根据真实进程、启动器与回环监听识别 TLS 服务，不发 HTTP 探测，不导入私钥。独立客户端单独核实证书、匿名拒绝和健康响应。普通 HTTP 的既有版本、密钥及端点归属校验保留。HTTPS 入口校验至返回受管 URL，未操作用户浏览器里的证书选择对话框。
- 新版共用表格有两种既定行距。回归测试用旧语言模块的参数复现 Homebrew 行高被错误压至 49 点。为 Homebrew 独立传入原版表内距后，Gradle 夹具恢复 55 点，搜索引擎仍是 49 至 50 点。原有 Static 参数不影响 Homebrew。旧语言模块的视觉差异保留在其既有范围。
- 服务重扫先核对已载入的 Static 行，再发布选择。慢目录测试让 MCP 一侧的发行来源暂停，首次试验中本地核验等待超过三秒。按版本独立下载的四个提供方将远端拉取与已发布列表分开加锁后，暂停期间可读 1.0，恢复后目录为 2.0。旧式单任务提供方保持原顺序。已在读取的 UI 目录单独回连，补查失败保留原行，不产生新的失败通知。
- 手动刷新按原版先清空当前行。把正式页面的清空策略加入慢目录回归后，首次复现“扫描先完成、目录返回旧状态”。改为已在加载时先登记补查，只有返回有效行才读本地状态，扫描不必等待远端。清空和保留旧行两种情况下都只需一次补查。断网空表与来源校验失败各自验证，二者都不会恢复旧列表，后者保留错误。
- 四个内置模块各自从缓存安装后，将版本缓存换成只含 `0.0.1` 的临时清单，再移开与放回测试安装目录。服务页重扫后原行先显示安装、后显示卸载。清单未被重写，程序文件的 inode 未变。随后还原原清单，验证取消和确认删除。
- Typesense 分开获取 tap 与配方。缺省 part 的请求保留旧格式。用隔离的 .NET、Erlang、Typesense 访问不支持的来源和分步组合，六项都在查找管理器前得到 unsupported_capability，旧 .NET MacPorts 查询仍返回空表。
- AppKit 选框按原版显示隐藏项。无可选安装时 Meilisearch 可打开目录选择，取消或选中均未创建路径绑定。Meilisearch 和 OpenSearch 显示空日志且三个工具禁用。恢复程序、重扫后继续检查所选文件。OpenSearch 的两个 CA 选择框各选同一无扩展名测试文件，仅验证选择，不作签发。
- OpenSearch 的默认 CA 由桌面数据根下的 server/CA 提供。独立 HOME 的首轮测试误落 Library/Application Support/FlyEnv/CA。修正后即使目录不存在，打开配置页也只返回两个文件名，不创建目录。普通隔离配置仍使用自己的 CA 及已绑定的私有签发目录。配置按钮随缺字段、服务状态和正在进行的操作而变。与原版一样，手输空格属于非空输入，实际使用证书前保留文件和密钥校验。
- 五个配置编辑器按原版在 Unix 排除 /etc、/private/etc 和 /opt/local 的目录项。/opt/local2 与 /opt/homebrew/etc 不是同一目录。开服、日志文件和证书选择继续各自校验。
- 五项服务从启动组启动，在侧栏停启，再通过配置页的 ⌘S 检查写入和重启。未改动时文件时间和 PID 均不变。更换端口或插件节点名后仅用新配置重启，原文件其他部分逐字保留。托盘停止后核对 PID、端口和所选程序。各页的 service.consumers 给出本次观测。
- 前台探针先核对窗口与进程归属。Elasticsearch 停止后，有时 HTTP 和 transport 已释放，JVM 仍在关闭。单凭端口关闭或服务按钮出现无法确定进程已回收。实机脚本在 UI 步骤外等待原进程退出，再确认服务按钮恢复可用。

## 服务表和进程

[同状态截图及失败复验](service-table.md)涵盖五项服务的错误行、悬停菜单、备注、启动组、配置重启和停止超时。Elasticsearch 8.19.27 关闭 JVM 时实测等待约 32 秒，保留 60 秒期限。其余四项的普通停止等待 10 秒。未经验证的程序不能接管进程或改写环境。

## 如何复现

在 Rust 仓库根运行。原版放在相邻 `../FlyEnv`，使用上述提交和它自己的 JS 依赖。前台 AppKit、托盘与 Finder 检查需要测试登录会话与辅助功能许可。窗口脚本为每次运行准备独立 HOME、旧版目录与状态，禁用真实用户数据发现。单独做 Rust 实机测试时也为 FLYENV_POC_HOME、FLYENV_DATA_ROOT 设新目录。需要附加到同一个 App.tsx 的窗口检查顺序执行。NSH 复用同名的步骤文件，并行运行可能串用操作。

```sh
export OUT="$(mktemp -d)" FLYENV_POC_HOME="$(mktemp -d)" FLYENV_DATA_ROOT="$(mktemp -d)"
python3 -B tests/parity/original-renderer/search-probe.py --full --screenshots-dir "$OUT/original"
python3 -B tests/parity/original-renderer/search-opensearch.py --screenshots-dir "$OUT/original-plugin"
node tests/parity/verify-search-syntax.mjs ../FlyEnv
node --experimental-transform-types tests/architecture/search-engines.mjs ../FlyEnv
python3 -B tests/ui/verify-search-navigation.py --screenshots-dir "$OUT/navigation"
python3 -B tests/ui/verify-search-navigation.py --installed --screenshots-dir "$OUT/installed"
python3 -B tests/ui/verify-search-issues.py --screenshots-dir "$OUT/builtins" | tee "$OUT/issue-probe.log"
issue_id="$(awk '/^Original overlay probe --issue-id / { print $NF }' "$OUT/issue-probe.log")"
python3 -B tests/parity/original-renderer/search-probe.py --overlays --issue-id "$issue_id" --screenshots-dir "$OUT/overlays"
python3 -B tests/parity/check-search-layouts.py --overlays --reference "$OUT/overlays" --native "$OUT/builtins"
python3 -B tests/ui/verify-search-navigation.py --overlays "$OUT/overlays" --screenshots-dir "$OUT/tips"
python3 -B tests/ui/verify-search-issues.py --screenshots-dir "$OUT/builtins" --finder
python3 -B tests/ui/verify-search-engines.py --full --interactions --screenshots-dir "$OUT/builtins"
python3 -B tests/ui/verify-opensearch-plugin.py --screenshots-dir "$OUT/plugin"
python3 -B tests/ui/verify-opensearch-plugin.py --desktop --screenshots-dir "$OUT/plugin-desktop"
python3 -B tests/ui/verify-opensearch-plugin.py --reference "$OUT/original-plugin/receipts.jsonl" --screenshots-dir "$OUT/plugin"
python3 -B tests/parity/check-search-layouts.py --plugin --reference docs/v1/evidence/macos/original/opensearch-plugin/shots --native "$OUT/plugin"
python3 -B tests/parity/check-search-layouts.py --plugin --reference "$OUT/original-plugin" --native "$OUT/plugin"
python3 -B tests/ui/verify-search-progress.py --screenshots-dir "$OUT/progress"
for probe in SearchPaths InstalledRows ServiceTable MeiliSearchCommon SearchStatic SearchBrew ConfigActionsReview StaticVersions PackageCatalog PackageCatalogUpgrade BrewUpgradeDialog TerminalProviders; do
  nsh test "tests/ui/$probe.test.tsx" --target macos
done
python3 -B tests/ui/verify-search-cache.py
python3 -B tests/ui/verify-search-legacy.py
python3 -B tests/ui/verify-search-bindings.py
python3 -B tests/ui/verify-search-panels.py --screenshots-dir "$OUT/panels"
python3 -B tests/ui/verify-search-panels.py --finder --screenshots-dir "$OUT/panels"
python3 -B tests/ui/verify-search-panels.py --paths --screenshots-dir "$OUT/paths"
```

从各发行包解出二进制文件，不复用个人开发实例。MEILI_NEW、MEILI_OLD 分别指向 1.51.0 和 1.24.0 的 meilisearch，TS_NEW、TS_OLD 指向 30.2 和 29.1 的 typesense-server，ES_NEW、ES_OLD 指向 9.6.0 和 8.19.27 的 bin/elasticsearch。ZINC_STABLE 和 ZINC_BETA 指向表中两个原版 darwin_arm64 压缩包，ZINC_BIN 为稳定版解出的 zincsearch。FLYENV_SEARCH_FIXTURES 目录中的四个文件名按 `tests/ui/verify-search-releases.py` 的 ASSETS 取值。

```sh
export FLYENV_TEST_MEILI_NEW="$MEILI_NEW" FLYENV_TEST_MEILI_OLD="$MEILI_OLD"
export FLYENV_TEST_TYPESENSE_BINS="$TS_OLD:$TS_NEW" FLYENV_TEST_ELASTICSEARCH_BINS="$ES_OLD:$ES_NEW"
export FLYENV_TEST_ZINCSEARCH_BIN="$ZINC_BIN"
export FLYENV_TEST_ZINCSEARCH_STABLE_ARCHIVE="$ZINC_STABLE" FLYENV_TEST_ZINCSEARCH_BETA_ARCHIVE="$ZINC_BETA"
cargo test --offline --locked -p flyenv-application --test search_engines -- --test-threads=1
cargo test --offline --locked -p flyenv-application --test search_engines -- --ignored --nocapture --test-threads=1
cargo test --offline --locked -p flyenv-application --lib composition::mcp::services::search_engines -- --ignored --nocapture --test-threads=1
cargo test --offline --locked -p flyenv-application --test elasticsearch_service --test meilisearch_service --test typesense_service -- --include-ignored --test-threads=1
cargo test --offline --locked -p flyenv-zincsearch --test live -- --include-ignored --test-threads=1
python3 -B tests/parity/verify-original-meilisearch.py --original-checkout ../FlyEnv --current "$MEILI_NEW" --older "$MEILI_OLD"
for engine in elasticsearch meilisearch typesense zincsearch; do
  case "$engine" in
    elasticsearch) binary="$ES_NEW" ;;
    meilisearch) binary="$MEILI_NEW" ;;
    typesense) binary="$TS_NEW" ;;
    zincsearch) binary="$ZINC_BIN" ;;
  esac
  python3 -B tests/ui/verify-search-stop.py --module "$engine" --binary "$binary" --screenshots-dir "$OUT/stop"
  python3 -B tests/ui/verify-search-running.py --module "$engine" --binary "$binary" --screenshots-dir "$OUT/builtins"
  python3 -B tests/ui/verify-search-releases.py --module "$engine" --packages "$FLYENV_SEARCH_FIXTURES" --screenshots-dir "$OUT/releases"
  python3 -B tests/ui/verify-search-releases.py --module "$engine" --online --screenshots-dir "$OUT/online"
done
python3 -B tests/ui/verify-search-stop.py --module opensearch --screenshots-dir "$OUT/stop"
python3 -B tests/parity/check-search-layouts.py --issues --reference "$OUT/original" --native "$OUT/builtins"
for engine in meilisearch typesense opensearch; do
  python3 -B tests/ui/verify-search-brew.py --module "$engine" --screenshots-dir "$OUT/brew"
done
python3 -B tests/ui/verify-search-consumers.py --saved-restart --module meilisearch --binary "$MEILI_NEW" --alternate "$MEILI_OLD" --screenshots-dir "$OUT/groups"
python3 -B tests/ui/verify-search-consumers.py --saved-restart --module typesense --binary "$TS_NEW" --screenshots-dir "$OUT/groups"
python3 -B tests/ui/verify-search-consumers.py --saved-restart --module zincsearch --binary "$ZINC_BIN" --screenshots-dir "$OUT/groups"
python3 -B tests/ui/verify-search-consumers.py --saved-restart --module elasticsearch --binary "$ES_OLD" --screenshots-dir "$OUT/groups"
python3 -B tests/ui/verify-search-consumers.py --saved-restart --module opensearch --screenshots-dir "$OUT/groups"
python3 -B tests/ui/verify-search-consumers.py --visibility --module meilisearch --binary "$MEILI_NEW" --screenshots-dir "$OUT/visibility"
python3 -B tests/ui/verify-search-consumers.py --visibility --module typesense --binary "$TS_NEW" --screenshots-dir "$OUT/visibility"
python3 -B tests/ui/verify-search-consumers.py --visibility --module zincsearch --binary "$ZINC_BIN" --screenshots-dir "$OUT/visibility"
python3 -B tests/ui/verify-search-consumers.py --visibility --module elasticsearch --binary "$ES_OLD" --screenshots-dir "$OUT/visibility"
python3 -B tests/ui/verify-search-consumers.py --visibility --module opensearch --screenshots-dir "$OUT/visibility"
```

OpenSearch 另在本机现有 Homebrew 3.9.0 与 Dashboards 上验证宿主。FLYENV_TEST_OPENSEARCH_ARCHIVE 使用相邻原版构建的 `dist/plugins-release/opensearch-0.1.1.flyenv-plugin`。本机 Homebrew node@22 缺失 libsimdjson.34.dylib，保持原样。实测指定 FLYENV_TEST_OPENSEARCH_NODE22，复制已装的 22.23.2 到临时测试目录。生产检测失败时保留错误。运行命令见[插件记录](opensearch/checks.md)。

在隔离窗口中验证复制时，AppKit 辅助进程在内存暂存原剪贴板。仅当剪贴板仍是该次复制的预期内容时才恢复，期间不会把原内容写入记录。文件选框和托盘脚本要逐个运行，共用同一份挂载测试入口的实窗探针也不要并行执行。

## 代码检查

```sh
node --test tests/architecture/opensearch.cjs tests/architecture/search-controls.cjs tests/architecture/frp.cjs
node --experimental-transform-types --test tests/architecture/{config-restarts,nginx-selection,scheduling,startup-groups}.mjs
python3 -B scripts/check-architecture.py
python3 -B scripts/check-architecture.py --runtime
python3 -B scripts/check-architecture.py --self-test
python3 -B scripts/check-wire.py --write --self-test
cargo test --offline --locked -p flyenv-core -p flyenv-platform -p flyenv-module-api --lib -- --test-threads=1
cargo test --offline --locked -p flyenv-core --test config_exchange --test log_rotation -- --test-threads=1
cargo test --offline --locked -p flyenv-elasticsearch -p flyenv-meilisearch -p flyenv-typesense -p flyenv-zincsearch -p flyenv-opensearch --lib
cargo test --offline --locked -p flyenv-application --lib -- plugins:: terminal:: composition::mcp::services:: versions:: version_migration::
cargo test --offline --locked -p flyenv-application --test package_catalog --test search_engines --test wire -- --test-threads=1
cargo test --offline --locked -p flyenv-application --test installed_lists --test restart_probes --test installed_budget --test runtime_cache --test service_directories --test homebrew_upgrade --test flyenv_versions --test node_installations -- --test-threads=1
../FlyEnv/node_modules/.bin/tsc --noEmit --pretty false --project tsconfig.json
cargo clippy --offline --locked -p flyenv-core -p flyenv-platform -p flyenv-module-api --all-targets -- -D warnings
cargo clippy --offline --locked -p flyenv-elasticsearch -p flyenv-meilisearch -p flyenv-typesense -p flyenv-zincsearch -p flyenv-opensearch --all-targets -- -D warnings
cargo clippy --offline --locked -p flyenv-application --no-deps --lib --test package_catalog --test search_engines --test meilisearch_service --test elasticsearch_service --test typesense_service -- -D warnings
for target in module.elasticsearch module.meilisearch plugin.opensearch module.typesense module.zincsearch; do
  python3 -B scripts/check-migration.py --target "$target" --self-test
done
python3 -B scripts/check-migration.py
```

针对公共服务页面检查文件操作和对话框，沿组件调用继续要求安装结果、首次初始化、停止失败及菜单证据。验证规则先以四个缺项反例复现遗漏，再执行推断测试和各目标实际探针。

四个内置模块各自的 `contract.json` 通过 shared 引用 [version-transfers.json](../../../../../contracts/version-transfers.json)。它是 [check-wire.py](../../../../../scripts/check-wire.py) 的生成输入，正式调用使用 [TransferWire.ts](../../../../../src/components/VersionManager/TransferWire.ts) 和各自的 Wire.ts。Typesense 的 tap 状态还使用 [bridge.json](../../../../../contracts/bridge.json) 生成的 [公共类型](../../../../../src/bridge/Wire.ts)。实现清单按正式入口记录。协议改动需同时核对原始 JSON、生成类型和 Rust 序列化结果。Meilisearch 的目录动作使用实际嵌入的 Folder.svg。该图标单独计入 ME-UI 的校验摘要，缺少 Common.tsx 或 CommonFields.tsx，或替换成其它图片都会使迁移检查失败。

架构、实际注册、自检和跨桥检查通过，核对 104 个类型、666 个模块方法。隔离 HOME 下 core、platform 和 module-api 单元测试分别通过 140、74、1 项。core 另有一项需要系统密码弹窗，按测试标记跳过。配置交换和日志轮转 3 项通过。另复跑安装列表、重启探测、扫描预算、运行时缓存、服务目录、Homebrew 升级、旧版发行目录和 Node 版本列表 8 组应用测试，其中 Node 子进程读取夹具执行两次。未启用需机器上已有 Nginx 或 MariaDB、MySQL 的两项。OpenSearch、搜索服务控制和 FRP 共 49 项通过。配置重启、选择和启动组等另有 9 项通过。五个搜索模块以及 core、platform、module-api 的 Clippy 按警告即错误执行。另借助相邻检出中已安装的 TypeScript 编译器执行整项目只读检查。检查本轮变动的 Rust 文件时使用 rustfmt 的 2024 版规则并跳过未改动子文件。

工作区全量检查保留以下起点问题。全库迁移检查最先停在 Apache 的 apache.foreground-service 后审摘要过期，任务开始时的代码在独立目录复现同一错误。ohmyrust doctor 和 deps 通过，audit 仍返回 2。前后均为 87 条错误和 271 条警告，路径、规则和级别无新增。对照消息时，files.rs 原有的长度警告从 1007 行变为 1009 行，多出的两行只声明并导出编辑器路径校验。cargo fmt --all --check 在原有插件清单、Caddy 测试、ai-cli 及 PHP 目录报告格式差异。应用库和搜索测试的 --no-deps 严格 Clippy 通过。严格检查扩大到所有依赖时停在 crates/modules/tools/src/json_converter.rs，单独检查应用全部测试时另有 crates/application/tests/wire/ai_cli.rs 第 255 行和 crates/application/src/settings/sources/macports.rs 第 459 行的告警。三处文件都与任务起点一致。开发 Helper 构建另有 Go 依赖警告。未更改上述无关业务和机器环境。

本地归档测试曾在 macOS 报 `WouldBlock`。非阻塞监听器接受连接后，客户端晚 80 ms 才写请求，测试服务器在 `read_exact` 时复现系统错误 35。只把已接收的连接切回阻塞后，保留原读取超时和不得重复下载的断言。该用例连续通过 40 次，含目录和归档的 55 项测试连续复跑两轮通过。

## 证据边界

- **原版窗口**　Electron 的四个组件用受控版本、配置和日志复拍 102 张图。其中 90 张用于布局对照，另有正常行菜单、失败提示、失败行菜单各 4 张，载入固定版本的真实 Vue 组件、样式和控件，原版侧栏取完整的 Aside/Index.vue 模板，脚本注入单项模块和受控状态，取用真实折叠、悬停和禁用计算，不执行系统按钮和窗口操作。悬停的 32 张图另跑，其中 22 张为侧栏，10 张为四个内置模块和 OpenSearch 的命令错误或无版本提示。插件其余页面另用[原版资料](../original/opensearch-plugin/README.md)及本轮两组宽度。新版生产 App.tsx 用相同数据和语言进行同态核对。单独的分组脚本检查启用、停用、隐藏和折叠。图标比较裁到无文字区，计算偏离主背景超过 55 的像素范围。公共原生窗口、字体栅格与编辑器仍有差异。
- **服务和数据**　窗口可复现状态使用短脚本生成版本输出。真实请求、PID、认证、写入、停机和重开在各页另测。OpenSearch 的受控配置和托盘流程使用隔离 wrapper，正式后端实测同版 JVM 和 Node。不会在已有开发服务上运行删除或停止试验。
- **下载与包管理**　四个目录均调原接口，首批版本数依次 10、46、9、14，缓存二读一致。四个 Static 页分别用已存在的原包和从原始 URL 在线下载的文件验证安装、解包、重扫、取消删除和确认强删。Elasticsearch 在线下载耗时约八分钟，复测过程中延长测试端等待。脚本为其保留 30 分钟上限，未耗尽该上限。应用超时没有改变。进度图使用生产 StaticTable 和可控事件，补足网络过程中难以复现的帧。Homebrew 使用 sandbox-exec、受限测试命令和真实内嵌 PTY，检查查询参数、信任、安装、卸载和回连，系统包管理器未修改。
- **保留保护**　既有进程、文件和凭据保护继续生效。[隐藏服务](sidebar.md#隐藏服务时会发生什么)保留原进程和按需载入。拒绝未授权目录、冒名监听、未验证的安装和破坏性接管。普通配置保存不降级 Elasticsearch 已有认证，Typesense 新建配置继续使用随机密钥和回环。Meilisearch 和 ZincSearch 外部地址受本地归属约束。启动不强制执行系统 Homebrew 的 unlink/link，不会仅凭旧 PID 记录接管进程。Elasticsearch 仍采用私有启动诊断，Typesense 使用匿名输出句柄。ZincSearch 仅在启动诊断中过滤凭据，编辑器和原始日志可能包含敏感内容。这些限制可能使原有的外部路径、跨版本共库或非本地设置需要额外处理。完整逐项说明在各模块双向记录。
- **未验范围**　Windows、Linux 与 Intel macOS 未实测。未替换系统 Homebrew、未对实际外部集群做破坏性操作，也未把 Meilisearch 的导入选项改成额外命令行参数。1.24.0 与 1.51.0 在相同 TOML 下的行为由原版脚本单独复现。
