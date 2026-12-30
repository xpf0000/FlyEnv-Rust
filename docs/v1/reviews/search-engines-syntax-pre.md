# 搜索配置与日志的原版语言和颜色

独立核对固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 及其插件、本地 Monaco 0.55.1 和本目录原版截图。未读取本轮实现，未启动窗口。

## 正式入口

|模块|配置文件及语言|日志文件，均为 ini|
|---|---|---|
|Elasticsearch|`elasticsearch.yml`、`jvm.options`、`log4j2.properties` 均为 ini|`logs/elasticsearch.log`|
|Meilisearch|`meilisearch.toml` 为 ini|`meilisearch-<版本>-start-error.log`|
|Typesense|`typesense-server.ini` 为 ini|`log/typesense.log`|
|ZincSearch|`zincsearch.env` 显式指定 ini|`zincsearch-<版本>-start-{out,error}.log`|
|OpenSearch|`opensearch.yml` 为 yaml，`jvm.options`、`log4j2.properties` 为 ini|`<cluster.name>.log`|

依据为 `src/render/components/{Elasticsearch,MeiliSearch,Typesense,ZincSearch}` 的 `Index.vue`、`Config.vue`、`Logs.vue` 及 `plugins/opensearch/render/{Config.vue:12–20,118–123,Logs.vue:34–53}`。OpenSearch 按所选文件重建配置组件。扩展名只用于文件处理。公共 `Conf/index.vue:87,107` 和 `Conf/setup.ts:234–249` 取 `configLanguage ?? 'ini'`，禁用时只读，折行 off。公共 `Log/setup.ts:138` 调用 `EditorConfigMake(log.value,true,'on')`，只读折行，沿用 ini。搜索模块未覆盖语法或主题，`src/render/util/Editor.ts:4,9,22–56` 注册内置 ini、yaml。原版自定义 TOML 仅用于 Tools 的 Json 与 CodePlayground。此结论限文本编辑器，不约束常用配置表单和解析器。

## 主题与分词

`src/main/core/ConfigManager.ts:200–203` 新配置为 vs-dark、16、行高 2。渲染端 `store/module/EditorConfig.ts` 初值 auto，`store/app.ts:244–246` 载入偏好。`Setup/EditorConfig/index.vue:8–21` 另有 vs-light、hc-black、hc-light。只有 auto 随应用或系统切换，FlyEnv 的 vs-light 在 Monaco 内置主题表未命中，按 `editor/standalone/browser/standaloneThemeService.js:282–290` 回落 vs。默认深色背景 #1e1e1e，vs 背景 #fffffe。

|Monarch token|vs-dark|vs|
|---|---|---|
|type.yaml 键，含点号|#3dc9b0|#008080|
|string.yaml 普通值、单引号与双引号值|#ce9178|#0451a5|
|keyword.yaml 布尔、null|#569cd6|#0000ff|
|number.yaml、number.float.yaml、number.ini|#b5cea8|#098658|
|number.hex.yaml|#5bb498|#3030c0|
|comment.yaml、comment.ini|#608b4e|#008000|
|operators.yaml 冒号及列表短横线、INI 普通文本|#d4d4d4|#000000|
|delimiter.square.yaml、delimiter.bracket.yaml、delimiter.comma.yaml、delimiter.ini|#dcdcdc|#000000|
|key.ini|#9cdcfe|#863b00|
|string.ini、string.escape.yaml|#ce9178|#a31515|
|metatag.ini|#dd6a6f|#e00000|

- YAML 的 `- name: primary`、后续缩进 `port: 9300` 和带引号的键均识别为键。行内列表 `[cluster_manager, data, "ingest", true, 7]` 对应三段字符串、关键字、数字。`[false, true , 0]` 中 `true ` 因尾随空格归 string。
- `false  # local` 保持 keyword，`9200 # port` 的数值归 string，单独的 `9200` 才为 number。`TRUE` 是 keyword，`yes`、`"true"` 是 string。`fly#env`、`"fly # env"` 完整归 string，`fly # env` 的后半段归 comment。IP、`host:9200`、路径、`${path.home}/data`、`${HOSTNAME}` 整体为 string。
- INI 的 `api-port=8108` 仅 port 为 key，`rootLogger.level = info` 仅 level 为 key。`http.port: 9200` 只高亮数字，裸 true 为普通色。行首 `#`、`;` 是注释，前置空格或 `key=1 # comment` 的井号不着注释色。行首首个方括号段为 metatag，后续 `[INFO]` 无日志级别专色。
- 词法色还会叠加括号装饰。`editor/common/core/misc/textModelDefaults.js:12` 默认启用，`editor/common/core/editorColorRegistry.js:71–73` 深色前三层为 #ffd700、#da70d6、#179fff，浅色为 #0431fa、#319331、#7b3814。YAML 和 INI 均声明 `[]`、`{}`、`()`。

## 可复验的证据与限制

前审使用 Node 24.14.0 和固定版本的本地 Monaco。仓库复验入口是 <code>node tests/parity/verify-search-syntax.mjs ../FlyEnv</code>，在前审所用词法样本之外还会核对新版的实际标记和主题。脚本直接调用 Monaco 的 MonarchTokenizer、TokenTheme，取内置 yaml 语言对象和 ini 模块，逐行保留状态，覆盖 51 行 YAML、20 行 INI 及四套主题。未模拟选区、装饰、字形栅格化或超长行。

`broad-official/original-*-800-zh-dark-tab*.png` 与 `*-1200-en-light-tab2.png` 正文取样确认相同深色底、INI 键值和注释色。Typesense 的 `[server]` 两图各有 294 个 #dd6a6f 文本像素和 100 个 #ffd700 括号像素。`original-opensearch/layout.jsonl` 的 800 深、1480 浅均为 vs-dark。`*-config-yaml.png` 键和值命中 #3dc9b0、#ce9178，`*-config-updated.png` 的 true 命中 #569cd6，`*-log-service.png` 时间戳为 metatag。浅色编辑器、其余语法边界和高对比主题由本地 Monaco 取证，未作对应截图验收。
