# 设置的本地关于信息

macOS arm64，NSH 0.8.1。`About.tsx` 从 NSH `appInfo()` 显示当前构建版本，并复用 Settings 的正常页签和主题组件。主页、仓库、支持页分别使用固定外部链接。

独立 TSX 夹具直接加载产品 About 组件，两次运行 `nsh test tests/ui/About.test.tsx` 均退出 0。一个临时构建元数据版本为 `0.1.0`，一个为 `2.7.4`，版本标签各自匹配。打开页面时记录的外部打开动作为空；三次点击按顺序记录三个固定 HTTPS 目标，由测试运行时拦截。夹具用私有临时树与项目的主题资源，清理后未留下重复应用。

旧版签名包 `a9130f5` 启动后原有四个标签可用，在同一实际窗口寻找 `tab-about` 得到 `Packaged window control unavailable for wait: tab-about`。关闭旧包后复查其进程已退出。

独立审查以固定原版和两轮签名 AppKit 组件夹具实拍。初版主页链接居中偏移、英文正文少一行，`fb5ad51` 修订后，1200×800 英文浅色与 860×640 中文深色均与原版同起点、同换行。版本对应夹具 Info.plist，三个 AXLink 均有名称和按下动作。原生卡片仍占满主区，顶部比原版高 8 点；标题、版本的辅助功能坐标与视觉位置不一致，VoiceOver 焦点效果未验。[原版及独立前审](../../reviews/settings-ui-about-pre.md) · [独立视觉复核与实拍](../../reviews/settings-about-post.md)

完整签名应用仍需执行 `python3 tests/ui/verify-packaged-onboarding.py --app "$app" --check-about`，从普通设置页进入并核对正在运行的版本。真实浏览器交接与站点在线状态未测试。
