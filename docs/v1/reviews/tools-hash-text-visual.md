# Hash Text macOS 视觉复核

独立视觉 reviewer 为 `timestamp_visual`。复核截图为 [800×600 pt](../evidence/macos/tools-hash-text/hash-text-800-hex-abc.png) 和 [1200×600 pt](../evidence/macos/tools-hash-text/hash-text-1200-hex-abc.png)，依据固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `HashText/index.vue`。

原版算法标签为 `w-16`，prepend 槽额外有左右各 20px 内边距，每行 `margin: 5px 0`，文本输入启用四行 autosize，摘要行使用带 prepend 标签的输入框和仅图标复制按钮。新版现在复刻为 64px 标签内容区加 40px 槽内边距，总宽 104px。摘要行高度约 32px、行距约 42px，两种窗口截图均通过内容区滚动访问全部结果。当前截图与原版组件结构相符，未发现可确认的阻断性视觉差异。

原版 Electron 同状态截图未能生成，因此本次根据固定原版源码与新版实窗截图复核，不能认定为像素级截图对齐。
