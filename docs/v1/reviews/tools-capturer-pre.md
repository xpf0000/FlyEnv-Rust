# Capturer 前审

/root/pre 独立从 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 调查后核对 C1–C7，通过。起点 2a50faab，main ahead 14，原版 clean，新仓库已有未提交 Tools 导航和文案、主题、参考工具等改动，未检出 Capturer 实现。全部 NEW。原版实拍见 [证据目录](../evidence/macos/tools-capturer/)。

C1 保留 Images index=2（与 ImageCompress 同值，原版前置 QR、Wifi）、收藏、悬停录键、规则插入及独立草稿。C2 原版 main.ts → setup.ts → OptionalRuntimes，d8ab0cd0、35b9285d、1e5051d3 要求启动注册、清空胜过迟到、失败可重试。C3 未激活按四舍五入秒严格超过三天锁定，修正热键跳过试用。C4 IPCHandler 隐藏 150ms 不主动显示，Capturer.ts 主屏三试，5e029208 加载失败回收。三组 scripts/{capturer-shortcut-startup,main-process-lazy-bundle,main-process-resource-path}-test.ts 在 043533fa 可读，885e2c2b 删除，未执行。C5 窗口图/全屏回退/八柄。C6 七工具含双向标签、编辑、撤销。C7 先剪贴板，再另存或按规则输出，取消保留复制，拒绝越界并对重名确认。

所有权与动效：Tools 串行配置并复用 ImageCompress 许可源；启动只恢复快捷键。主线程独占 AppKit 面板和不可变请求，重复拒绝，鼠标随动即时反馈，控件沿用公共悬停/按下和系统对话框过渡。退出、失败或交付图片后立即释放屏幕缓存和 Esc，不复用原版两分钟网页。跨页不取消已经开始的截图。无版本、服务、托盘或项目流程。

对应 capturer.C1、capturer.C2、capturer.C3、capturer.C4、capturer.C5、capturer.C6、capturer.C7。

## capturer.C6 纯色遮罩增量

/root/pre 独立前审通过。原版 1117bc2b 的 masaike.svg、dfe36675 和 7131b55f 的 Mask.ts 及 RectCanvas.ts 确认，区域在拖动时画 2 点蓝框，松手后提交。用户要求新输出改为不透明纯色，保留手绘路径和三档宽度。新颜色应覆盖旧遮罩，普通标注仍在遮罩之上。
