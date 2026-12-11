# 工具箱转换器窗口视觉后审

审查人 visual，macOS arm64，1200×800pt、英文、浅色。复看正常 AppKit 的三张实拍；原版从 `c39c72d` 读取 `Tools/Index.vue`、三个真实子组件及其原 store，在隔离 Electron 运行。登记项限制为此次 Native 已交付的三个工具。通过原版输入控件输入同一组数据，文件、剪贴板和外部 URL 均未调用。[原生三张窗口](../evidence/macos/tools.md) · [原版窗口几何读数](../evidence/macos/original/tools/tools-renderer.log)

| 工具 | 同状态结果与界面差异 |
| --- | --- |
| Base64 | 原版和原生均能将 😀 编码为 `8J-YgA`，在所验 URL-safe 模式把 `Z#g==` 读成 `f`。原版首张卡片 x=563、宽 594，两个五行 textarea 各高 115pt；原生使用带行号的编辑器、整行 Copy 和独立收藏按钮。原版在标题旁显示收藏星形按钮，复制按钮位于卡片底部中央。[原版](../evidence/macos/original/tools/original-tools-base64.png) |
| URL 编解码 | 两者显示 `Hello%20world%20%3A)` 和 `a%2Bb` 对应的 `a+b`。原版 textarea 各高 73pt，第一张卡片高 374pt；原生仍使用高编辑器，默认可视范围内显示的 Decode 内容较少。原版左树在已经收藏 Base64 之后先显示 Favorites，再显示分类。[原版](../evidence/macos/original/tools/original-tools-uri.png) |
| URL Parser | 同一条含测试用用户名/口令、IPv6、重复 tag 和加号的本地字符串，两个实现均显示 `tag=two`、`space=a b`。原版有七个基本字段及两个查询项，查询名和值各是可选择、可单独复制的输入框。最初 AppKit 实拍中每个查询项仅有一份 Copy。该独立复制入口已于 `a06ccf8` 补齐，需使用修订后的原生图确认版式。[原版](../evidence/macos/original/tools/original-tools-url.png) |

原版左树在未收藏时高 150pt，保存 Base64 后从 150 增至 210pt，并同时保留其分类入口。首页之外仍可直接打开收藏。首轮 AppKit 中收藏已写盘、首页可见，打开另一个工具时左侧树缺少这一分组。此项由单独的侧栏修补与正常入口回归跟进。原版折叠、返回、添加自定义工具和收藏使用图标，原生此段提供文本按钮；自定义工具仍属于未迁移能力。原版实际截图只展示工具工作区，外层全局侧栏留白。

复跑 `python3 tests/parity/verify-original-renderer.py --views tools --original-checkout ../FlyEnv --screenshots-dir OUTPUT`。夹具验证真实组件输入和读回的转换值，测量容器/输入尺寸，并分别保留三张截图。
