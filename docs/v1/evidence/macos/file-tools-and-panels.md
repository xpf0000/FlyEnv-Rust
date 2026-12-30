# 配置、日志工具栏和面板入口

2026-12-31，macOS arm64，App.tsx 开发宿主。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `5ec12a2dc5c313ba37e784bd0a81e39db5c18389` 及已经复核的[桌面兼容改动](plugin-desktop.md)。[前审](../../reviews/file-tools-pre.md)记录原版范围。[启动和错误提示](search-startup.md)单列。

用户在图 1–4 要求“所有模块有配置文件和日志的, 都统一下”，图 5 指出“这个面板按钮, 图标未居中, 按钮大小也不对”。按本仓已有 Nginx 右侧工具组和 RustFS 面板规格执行。原版缺少这组工具的入口依本次指令补齐。检查单位为逻辑点，截图按实际窗口缩放换算。

## 文件工具

* F1。原先在 Elasticsearch 的三个文件上找不到 config-search。配置的唯一右组现在由 Configuration 提供。常用模式查找先提交当前表单编辑并转到源码，重读保留现有草稿放弃确认。文件变化时以同一查询重算命中。站点 Vhost 的自有左组、运行时项目、.npmrc、系统 hosts 的快照与缺少 Helper 时的原重试入口分别核对。系统 hosts 的查找只读。
* F2。原先部分日志左侧单独放刷新，右侧没有查找。LogView 保留左侧定位和清空，右侧统一使用 FileSearchRefresh，包括项目抽屉和应用日志。可读日志允许查找，不能替换。缺失、空、载入、轮询、增量、轮转、确认清空与跟随条件沿用原控件。终端流和非文件输入保持原行为。
* 两键各 52×32，水平起点相差 51，边框重合 1。测试检查唯一 ID、顺序、宽高、启用条件和右端位置。按照导入名和本地别名核对 34 处 Configuration（含 Nginx 的 ConfigEditor）和 36 处 LogView，不再保留模块隐藏查找刷新或另放日志刷新的开关。这是源码调用数，实际打开的窗口范围见下文。
* 原位置在主窗口右侧 43 点处。开启工具或助手时，右下方浮钮会覆盖刷新键约 17 点。仅在主文件卡片与浮钮同层且浮钮可见时，将右组左移 20 点。关闭两者或进入隐藏浮钮的编辑态即还原。站点、应用日志、系统 Hosts、项目文件和环境文件的抽屉保持各自原边距。

四个内置引擎在三种窗口各开一次有安装、一次空目录，共 24 次。在已安装的服务逐页核对可用的配置和日志页，核验工具组宽 103、刷新键与浮钮至少相隔 3 点。用刷新键内坐标 (49, 26) 重新读取外部改动的 elasticsearch.yml。英文 1200 另测日志追加、轮转、刷新和清空。点击边缘均未打开助手或工具。ConfigActionsReview 的 800 点编辑态测试检查了进入、退出时的 20 点位移。

|窗口和浮钮|右侧留白|隔离窗口局部截图|
|---|---|---|
|中文浅色 1480，全部关闭|43|[Elasticsearch 配置](search-controls/configuration.png)|
|英文浅色 1200，工具和助手同时显示|63|[Elasticsearch 日志](search-controls/log-with-tools.png)|
|中文深色 800，Elasticsearch 和 ZincSearch 仅开工具，Meilisearch 和 Typesense 仅开助手|63|[仅显示工具时的刷新键](search-controls/dark-narrow.png)|

项目抽屉有独立的容器。Node 和 RoadRunner 都在 1200 点窗口核对了配置、环境文件右边距 20 点，日志右边距 12 点。缩到 860 点后日志仍留 12 点。应用日志在 860 点窗口留 21 点。两个项目分别检查了重复打开、不同项目间切换、只读日志和清空后继续追加。应用日志另核对载入前两键禁用和真实 Redis 生命周期。

## 打开网页面板

* F3。图 5 的旧点击框约为 36×26，地球向右偏约 5。PanelButton 固定 32×32，图标为居中的 20×20，开启中占同一位置。保留各入口的可用条件、打开地址、失败颜色、提示和减少动画设置。Meilisearch、ZincSearch、OpenSearch、Numa、CLI Proxy API、Temporal CLI、Temporal、ClickHouse、Neo4j、frps 和 NTP 用法接入。RabbitMQ 和 OpenClaw 保持专属动作并对齐尺寸。已有标准图标按钮和品牌图保留。
* 正式服务启动后，Meilisearch 1.51.0 和 ZincSearch 0.4.10 各验三种宽度。英文 1200、中文 1480 的浅色 2× 悬停截图中，背景为 64×64 物理像素，绿色像素在两轴均占 17–46，左右、上下留白各 17。另验中文 800 深色。OpenSearch 英文、中文各 16 个界面状态，只有有效运行行显示面板。单独的 PanelButton 测试覆盖首次点击、打开中、失败重试及禁用，相邻控件的位置不变。

[Meilisearch 运行时的面板入口](search-controls/meilisearch-panel.png)取自临时实例。图中保留服务名和相邻目录按钮，便于在 2× 图上检查中心。

## 复验

用隔离数据目录，先按[开发手册](../../../DEVELOPMENT.md)构建应用和插件 worker。下列输出均写到临时目录。把 APP 设为只读的本机已安装程序目录。

```sh
OUT="$(mktemp -d)"
export FLYENV_POC_HOME="$OUT/home" FLYENV_DATA_ROOT="$OUT/root"
APP="$HOME/Library/PhpWebStudy/app"
for name in FileSearchRefresh SystemHosts MeiliSearchCommon PanelButton ServiceTable PhpService; do
  nsh test "tests/ui/$name.test.tsx" --target macos
done
python3 -B tests/ui/verify-search-engines.py --full --interactions --screenshots-dir "$OUT/search"
python3 -B tests/ui/verify-search-running.py --module meilisearch --binary "$APP/meilisearch-1.51.0/meilisearch" --screenshots-dir "$OUT/meili"
python3 -B tests/ui/verify-search-running.py --module zincsearch --binary "$APP/zincsearch/0.4.10/zincsearch" --screenshots-dir "$OUT/zinc"
for locale in en zh; do
  python3 -B tests/ui/verify-opensearch-plugin.py --language "$locale" --screenshots-dir "$OUT/os-$locale"
done
python3 -B tests/ui/verify-opensearch-plugin.py --desktop --screenshots-dir "$OUT/os-desktop"
python3 -B tests/ui/verify-site-vhosts.py --installed "$(command -v nginx)" "$(command -v caddy)" "$(command -v httpd)" "$APP/frankenphp/1.12.2/frankenphp" --screenshots-dir "$OUT/vhosts"
python3 -B tests/ui/verify-app-log.py --redis "$(command -v redis-server)" --screenshots-dir "$OUT/app-log"
python3 -B tests/ui/verify-node-npmrc.py --lang en --screenshots-dir "$OUT/node"
for name in node roadrunner; do
  python3 -B tests/ui/verify-node-project-files.py --module "$name" --screenshots-dir "$OUT/$name-files"
done
```

20 个受影响目标分别运行 ConfigActionsReview、ConfigScrollbar、LogReader，覆盖四个内置搜索引擎、OpenSearch 和十五个语言运行时目标。每组分别通过 2、1、6 例，共 60 组 180 例。结果和命令在同目录各目标的 *-probes.json。配置的外部改动查找命中为 1 → 0 → 1。应用日志用隔离 Redis 的真实 PID，核对历史、替换、清空和新事件跟随。站点配置用四个实际可执行程序的临时项目，核对中英文。未进行其他操作系统或每个第三方系统程序的实机联调。
