# 设置的本地关于信息

macOS arm64，NSH 0.8.1。`About.tsx` 从 NSH `appInfo()` 显示当前构建版本，并复用 Settings 的正常页签和主题组件。主页、仓库、支持页分别使用固定外部链接。

独立 TSX 夹具直接加载产品 About 组件，两次运行 `nsh test tests/ui/About.test.tsx` 均退出 0。一个临时构建元数据版本为 `0.1.0`，一个为 `2.7.4`，版本标签各自匹配。打开页面时记录的外部打开动作为空；三次点击按顺序记录三个固定 HTTPS 目标，由测试运行时拦截。夹具用私有临时树与项目的主题资源，清理后未留下重复应用。

正常 Settings 导航、与签名 Info.plist 比对、英浅与中深同状态原生实拍继续验收。实际包入口的版本检查为 `python3 tests/ui/verify-packaged-onboarding.py --app "$app" --check-about`。[原版及独立前审](../../reviews/settings-ui-about-pre.md)
