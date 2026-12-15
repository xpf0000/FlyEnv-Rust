# W1-L2 共享日志滑块独立后审

log_drag_review 在 9f3a9d7 工作树先读原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 Log/index.vue、setup.ts、util/Editor.ts 和 log-toolbar-pre.md，再查 TSX diff、测试源、现有运行回执和实图。仅审阅现有证据，没有另起应用或另跑测试。

## 发现与处置

1. 初次 log-auto 视觉验收需重拍。log-auto.log 文件专项 1/1 通过，但 log-missing-pane.png 和 log-empty-pane.png 右下角实际出现红色 “Operation failed · missing field `fontSize` at line 1 column 68”。verify-log-files.py 仅写 editorConfig.theme，配置解析失败。补完整 fontSize、lineHeight 和 theme 并断言没有失败通知。原版与当前内容图都显示浅底、三枚默认工具和独立卡片，长日志第二行在原版折成五行、当前折成四行，首排分别显示三个和六个 repeated。当前缩略图比原版偏淡，原版最右有细标尺。此次三图没有跨屏日志，无法从图核对 hover 和拖动。
2. 长单行的滑块拖动通过，轨道点击仍丢失行内位置。原版 Monaco minimap.js:950–980 从鼠标 y 取当前缩略图显示行，:891 用 viewModel 居中显示该行。首轮 Overview.tsx:91 的 lineAt 只传逻辑行，Log/index.tsx:201 固定 column 0，所以超长单行的任何缩略片段都跳到开头。建议复用绘图的片段起始 UTF-16 列，裁到行尾且避开拆开代理对，再由实际编辑器居中。原生 hooks.rs:631 使用 caret_box 定位。Setup 示例未启用软折行，需维持横向偏移。增加单行点击中段的实际移动断言。
3. 拖动按实际内容高度和视口高度计算，移动用 setScrollOffset，释放与中止均清理 drag。普通文件 onScroll 保留只读与可见区获取，应用日志 follow 仍由原有位置判定。Setup 原生滚动事件保存 offset.x，拖动保留横向位置。log-drag-test.log 5/5 覆盖 340 条中英文混合记录上下拖动、一条超长逻辑行内滑块 y 改变且逻辑行保持 1。log-settings.log 证实预览隔离、保存、失败和重开，未实测 Setup 的水平滚动后拖动、选区保持、尺寸变化与追尾切换。
4. starts 仅依赖 lines，缓存在内容变化时按逻辑行数线性重算，拖动没有逐行调用原生几何查询。Canvas 每可视预览行用二分查找，行数受轨高限制。metrics 同时依赖滚动位置和静态采样，Canvas 引用 metrics 可能随每次滚动重画，建议分离 rows、stride 和滑块几何。未测帧率。固定 64 个 UTF-16 单位采样与原版按实际展示行的投影有差异，尤其在不同字号和多字节混合文本中，拖动的物理滚动比例仍取真实编辑器值。

结论为滑块拖动专项有实测支持，点击同一逻辑行内不同位置和同状态视觉待复核。未将这批局部测试扩大为全部日志消费或完整系统回归通过。

## 行内点击代码复核

修订后 Overview 传入采样片段行内列，越界点击限制到末预览行，低代理码回退一位。LogView 用此列定位，Setup 保留未折行的逻辑行入口。单长行测试在拖动 110 点后点击 y230 并检查滑块增量超过 180 点，能区分固定零列回顶的旧实现。首轮反馈的行内点击缺失已在代码修正，实际运行以修订后的专项回执为准。

## 修订后验收

- log-valid-final.log 的正常 AppKit 文件专项 1/1 通过，卡片起点 (294,78)，884 × 702 点。已核对独立配置包含 accent、editorConfig.theme=auto、fontSize=16、lineHeight=2，首次等待缩略图后断言无 Operation failed。逐图查看 log-valid 中三张 pane 图，错误通知均已消失。缺失显示 No Logs 和三枚禁用图标，空文件显示空白第 1 行和可用图标，实体内容显示折行与高亮。长行四行对原版五行、浅淡预览和右侧标尺余差仍在。
- log-click-test.log 5/5，log-click-final.log 5/5。两轮单行滚动回执均通过。修订后的测试先拖动再点击，点击后滑块继续下移且逻辑行仍为 1。代码已单独计算 sampling，只依赖 starts 和高度。Canvas draw 仅消费采样与文字，滑块位置由独立 metrics 计算，解除预览绘制对滚动信号的直接依赖。日志含字体和 Tokens 的宿主警告，未测量帧率。
- 本次复核通过 W1-L2 滑块拖动、单行内点击、静态采样分离及三态截图夹具修正。截屏本身没有展示跨屏拖动，交互依据来自专项测试。未追加 GUI 或测试运行。
