# tool.Capturer · VERIFIED · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 2a50faab。生产 d0a1d70e、7a63fb10、3fac6357，测试 4c09c267。7 NEW 已关闭，24 项断言通过，CLOSED / DELTA 各 0。无在途工作。仅 macOS 14+，实测 15.0.1 arm64，Windows 未验，Linux 原版不适用。

工具箱 → 图片和视频 → 屏幕截图。Tools 持有 tools/capturer.json 和全局快捷键，复用许可检查，主线程管理 AppKit 截图会话，Rust 在工作线程发布文件。自动命名限单个文件名，重名需系统确认，取消另存保留图片剪贴板。没有迁移用户真实旧数据库。宿主、对照图、逐项命令和已知边界见 [证据](../evidence/macos/tools-capturer/README.md)。已知其他转换器 Clippy 和仓库 audit 仍未通过。

[清单](../migration/tools-capturer.json) · [前审](../reviews/tools-capturer-pre.md) · [后审](../reviews/tools-capturer-post.md)

2026-12-20 用户指定 C6 调整。马赛克沿用原图标，区域拖动仅画蓝框，松开后填充纯色。手绘实时覆盖，两模式共用标注六色。此项替换原先的像素化行为。见[前后对照与导出验证](../evidence/macos/tools-capturer/README.md#c6-纯色遮罩增量)。
