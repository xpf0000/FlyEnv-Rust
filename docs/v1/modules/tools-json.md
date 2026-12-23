# JSON 工具验收

开发工具分类中的 `JsonParse` 迁移覆盖多标签状态、JSON/JSON5、JavaScript、PHP 数组、PList、XML、YAML、TOML 和 URL 输入识别，递归键排序，以及原版全部输出目标。原版行为核对和复跑证据见[前置调查](../reviews/tools-json-pre.md)，迁移状态与当前 macOS 验证见[证据记录](../evidence/macos/tools-json.md)。

| 操作 | 正式验收 |
| --- | --- |
| 输入与识别 | 在两个独立标签中测试 JSON/JSON5、PHP 数组、PList、XML、YAML、TOML 与 URL 纯文本。展示实际输入类型、错误与新结果。清空输入、合法 `0`/`false` 和 TOML 整数作为独立回归。 |
| 输出与排序 | 核对 JSON 缩进、压缩、JavaScript、PHP、YAML、XML、PList、TOML、TypeScript、Go Struct/BSON、Rust Serde、Java、Kotlin、MySQL、JSDoc。嵌套对象排序保留数组项顺序。 |
| 界面 | 从 Tools 正常入口验证 800 和 1200 点下的并排编辑器、输出工具栏、增删标签、输入区域焦点和编辑器滚动。分隔条偏好通过 Rust 私有配置存储。按原版同状态截图复核控件顺序、尺寸和主题。 |
| 原生文件操作 | 使用隔离目录验证原版文件过滤列表、读取空文件、取消打开和保存、导出当前已编辑结果、写入后提示和 Finder 选中。原生保存对话框预填与输出格式对应的文件名。 |

## 当前单工具目标状态

`tools.json-converter` 本轮缺陷闭环已验收。四类同格式目标继续走原版 formatter，数字索引键遵循 JavaScript 对象枚举，显式保存的 `720` 点分隔条在重启后恢复。后续用户反馈的输出格式菜单裸文本显示已补上主题弹出层、搜索框和选项样式，并在两个窗口宽度实测。JSON Minify 切换时输出编辑器视口残留也已修复，并通过双宽度实际窗口截图验收。独立前审和后审均通过，macOS arm64 正常入口、Rust、wire、NSH 与 AppKit 回归结果见[证据记录](../evidence/macos/tools-json.md)。
