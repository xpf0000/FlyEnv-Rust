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

macOS arm64 上，隔离的 Chromium renderer 执行固定版 `JSONStoreTab`、真实解析与排序实现。用记录输出的对象代替编辑器端口，用真实主进程 TOML 解析函数代替传输端口，语言生成器在此探针之外。断言通过 JSON5 键引号和注释、Unicode、JSON 压缩、JavaScript 输出、嵌套升序、PHP 数组、PList、XML 属性、YAML 布尔数组、TOML 字符串及 URL 查询。运行退出 0。

原版三个边界有独立断言。清空已有输入时类型显示失败，仍把上一次 PHP 对象写回输出。`0` 和 `false` 已识别成 JSON，却被输出层按空数据处理。TOML 普通整数经原主进程解析实现返回 BigInt，输出层 JSON 深拷贝抛出序列化错误。后续验收应明确空输入的结果状态及整数表示，再与独立审查者核对。GUI 实际标签切换、各生成器和正式 NSH 接入继续验收。
