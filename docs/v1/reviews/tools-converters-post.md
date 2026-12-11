# 工具箱首段独立后审

冻结 b9a21ce，对照 c39c72d 的 Tools/Index.vue、store.ts、Base64.ts、URLParse 与 UrlEncode 的视图和 store。核对三个正式注册 ID、URL 七个独立值、独立标准/URL-safe 选择、Unicode、拒绝无效编码、URL 编码保留加号以及旧收藏数组中的未知 ID。收藏写入检查修订并保留 custom 与额外字段，收藏顺序仍取已有数组。原版在 BaseDir/app.tools.json 存储。新版在数据根的 tools/app.tools.json 管理自己的私有副本；迁入现有原版收藏仍待交付。浏览与文本解析均不需要向外部 URL 发请求。

独立跑固定源码夹具 `node --experimental-transform-types tests/parity/verify-original-tool-converters.mjs /absolute/path/to/FlyEnv`。交作者修订的三个差异均已有可复跑输入。

| 输入 | 固定原版 | b9a21ce |
| --- | --- | --- |
| 工具标签 URL Parser，搜索 show url parser tool | 命中首页与收藏 | 未命中 |
| 查询串 ?z=x&10=a&2=b&z=y&01=c&4294967295=q | 整数属性 2、10 先升序，然后 z、01、4294967295。z 显示 y | 按首次出现返回 z、10、2、01、4294967295 |
| 标准 Base64，Z 与 g== 中间插入 U+0085 | 抛 Incorrect base64 string。换 NBSP 或 BOM 时解出 f | Rust 的 Unicode whitespace 接受 U+0085 并解出 f |

普通窗口与截图另由主线实测，本审查未占用 AppKit。

在 b914908 独立复跑 Rust 四项与原版夹具，逆向标签搜索、整数键排序和标准 Base64 的 U+0085 差异均已关闭。逐张检查主线三张正常窗口图发现 URL 查询行仅能复制值；固定原版对查询名与值各有一个只读输入与复制按钮。后续修订给两个字段独立的双语可访问名称及稳定操作 ID，保留既有值输入 ID。将实际 QueryParameter 和 Client.copyValue 编译到独立事件夹具，在 650 与 1200 点宽度下触发四次正式回调，完整 Unicode 键和含两个空格的值分别写入内存剪贴板。正式 NSH 场景另存 tests/ui/ToolsQueryCopy.test.tsx，本次未重新启动系统窗口或访问用户剪贴板。[其余三项正常窗口记录](../evidence/macos/tools.md)
