# 二维码生成 · 独立后审

/root/post 独立核对原版 c39c72df、dc05542c..f85533bf、前审清单、实机日志和同状态截图，macOS arm64 APPROVED，4 项行为 16 条断言无生产阻断。

- QR1 真实入口、双尺寸、语言和收藏重开通过。工作区已有外框差异及证据边界单列。
- QR2 表单和短窗滚动、选级、颜色变化及共用 picker 兼容通过。英文默认及控件以无 rebuilt 的冻结轮为准。
- QR3 编码、异常、恢复和迟到保护通过。注入响应与真实 Vision 解码分列。
- QR4 系统面板、覆盖、取消、重试、PNG 和 Finder 通过。最新错误提示无 ownership JSON。审查建议已落实，按轮次区分错误展示与早期新建目录实测，注明 HTTP Serve 只跑生命周期，保留首次 Finder 失败、热更新和历史门禁问题。详见[证据](../evidence/macos/tools-qr/README.md)。

## Tomcat 面板注册的 L2 增量复核

/root/post 对照 /root/review 的增量前审及[历史实测配对](../evidence/macos/tomcat-native-impact.md)。从 75bc79e8 到本次工作区，登记实现仅 lib.rs 新增私有模块声明和 TomcatPanel 注册。原 FlyEnv 方法、宿主名和注册保持，逐项比较历史修订中的相关原生方法体与当前一致。APPROVED 限以下 macOS 既有路径的源码影响，本轮未重跑工具，原审查及未验项保留。

- QR4。对照 c39c72df 的 qr-code.png 和保存后定位。85beec63 端口 49369 读回 1024² 并解码飞行测试-123，49477 拒绝受管目录后新建目录重试。首次定位探针失败保留，错误文案另见 f85533bf。save_tool_qr 仍先选路径，再走 tools.ext.generateQr。Tomcat 调用独立路由，只复用导出逻辑，原失败不定位按控制流核对。

PARITY tool.qr-code-generator QR4 /root/post APPROVED a195c0714e219d864389196d2b57bc259857bc59c1f41682ff7a1aff18e314fe
