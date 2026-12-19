# 原版 JSON 工具调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `tools.json-converter`，待独立前审。

`Tools/Json/Module.ts` 将 `JsonParse` 注册到开发分类。`Tools/Json/Index.vue` 提供多标签、两侧编辑器、输入类型提示、输出格式和排序。切换标签保留各自的文本、目标语言与结果，编辑器布局存于 `PWS-JSON-LeftStle`。`ae14b040` 补入自动识别 JSON、JavaScript 字面量、PHP 数组、YAML、XML、PList 和 TOML。当前 `JSONStoreTab.checkFrom` 依次调用 JSON5、PHP、PList、XML、YAML、TOML，最后尝试 WHATWG URL。JSON5 由解析器读取。URL 只解析字符串，重复查询键取最后一个值。

`JSONStoreTab.transformTo` 支持四空格 JSON、压缩 JSON、JavaScript 字面量、PHP、XML、PList、YAML、TOML，以及 TS、Go、Java、Kotlin、Rust、MySQL、JSDoc 输出。`JsonSort.ts` 递归排序对象的键，保留数组项的位置。`FormatCode.ts` 提供语言格式化；TOML 使用主进程 `AppNodeFn` 转发到 `src/shared/toml.ts`。

## 链路实测

```sh
probe_home="$(mktemp -d "${TMPDIR:-/tmp}/flyenv-original-json-XXXXXX")"
electron_bin="$(node -p "require('../FlyEnv/node_modules/electron')")"
FLYENV_JSON_PROBE_HOME="$probe_home" "$electron_bin" --user-data-dir="$probe_home" \
  "$PWD/tests/parity/verify-original-json-tool.cjs"
```

macOS arm64 上，隔离的 Chromium renderer 执行固定版 `JSONStoreTab`、真实解析与排序实现。用记录输出的对象代替编辑器端口，用真实主进程 TOML 解析函数代替传输端口。断言通过 JSON5 键引号和注释、Unicode、JSON 压缩、JavaScript 输出、嵌套升序、PHP 数组、PList、XML 属性、YAML 布尔数组、TOML 字符串及 URL 查询。运行退出 0。

补测加载原版已安装的 `json_typegen_wasm` 0.7.0 包装与实际 WASM（SHA-256 `e935387b396d44c54923a92a4bce36b628849eac24e8826ff561964dd130479f`），在隔离 Chromium 中执行原版八种输出分支。断言了 TypeScript 的数组类型、Go 的 JSON 标签及 BSON 文字、Java 和 Kotlin 的列表及数值字段、Rust 的 Serde 属性、MySQL 的关联表和 JSDoc 的嵌套属性。观察到同一小数 `1.5` 在 Go、Java、Kotlin、Rust 和 JSDoc 有相应数值类型，MySQL 声明为 `score INT`。此证据来自生成文本及编辑器语言设置。

其余三个边界有实际断言。清空已有输入时类型显示失败，仍把上一次 PHP 对象写回输出。`0` 和 `false` 已识别成 JSON，却被输出层按空数据处理。TOML 普通整数经原主进程解析实现返回 BigInt，输出层 JSON 深拷贝抛出序列化错误。后续独立前审须核对这些行为的保留和修正。GUI 实际标签切换和正式 NSH 接入继续验收。

## 独立前审补充

固定入口使用 `json-parse tools host-edit`，标签是可编辑的 `card` 标签页，`tab-1` 不可关闭。左侧 Monaco 输入区保留识别类型和文件打开按钮，中间分隔条拖动后将宽度写入 `PWS-JSON-LeftStle`，右侧提供 JSON、压缩 JSON、PHP、JavaScript、TypeScript、YAML、XML、PList、TOML、Go、Rust、Java、Kotlin、MySQL 和 JSDoc 输出，以及升序、降序、取消排序和保存。

文件对话框覆盖 txt、json、js、xml、plist、yml、yaml、php、ts、mjs、ini、conf、cnf，取消和空路径无副作用。保存取消无副作用，成功后写文件、提示成功并在 Finder 中显示。切换标签抑制编辑器回调，卸载销毁两个编辑器。历史提交还包括 `9a852d51`、`5722fbb9`、`fc8cb7fe` 和 `0dcb9869`。原版未提供专用 JSON 回归测试。

适用于本轮的最小迁移可以先覆盖 JSON5/JavaScript、PHP、YAML、XML、PList、TOML、URL 探测，以及 JSON、压缩 JSON、JavaScript、TypeScript、YAML、XML、PList、TOML 输出。Go、Rust、Java、Kotlin、MySQL、JSDoc 和旧编辑器格式化依赖保持未迁移时，清单必须继续为 `MISSING` 或 `IN_PROGRESS`。

## 2026-12-19 增量前审结论

`tools.json-converter` 的 Reviewer `json_source_review (independent agent)` 独立对照固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，在未查看主 Agent 清单前核对本轮三个未闭合点。确认 PHP、YAML、XML 和 PList 同格式转换仍执行原版生成/格式化路径；排序后的整数索引属性按 JavaScript 枚举规则数值升序先于普通字符串键，普通键遵循所选排序方向；`720` 点是有效显式保存宽度，必须与首次居中的默认宽度区分。已将三项纳入本轮实现和断言，没有扩大到其他工具。
