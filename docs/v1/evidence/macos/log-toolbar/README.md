# 共享日志卡原版工具栏

正常 Nginx Error Log 和 Log，macOS arm64，英文浅色 1200×800。真实应用卡为 884×702 点，左下方依序定位、刷新、清空。共享控件实测三枚按钮各宽 52 点。Cmd+F 打开搜索和已有阅读工具，可从阅读工具栏关闭。 [原版源码与前审](../../../reviews/log-toolbar-pre.md)

Nginx 真文件验证缺失、零字节、非空、取消清空、实际清空及两日志相互隔离。共享 AppKit 测试另外覆盖权限读失败恢复、只读粘贴、尾部增量、CJK 和 UTF-16 着色。 [真实内容](log-content-pane.png) · [空文件](log-empty-pane.png) · [缺失](log-missing-pane.png)

```sh
nsh test tests/ui/LogReader.test.tsx --target macos
python3 -B tests/ui/verify-log-files.py --screenshots-dir OUTPUT
```

两条命令退出 0。共享测试 5/5，正常 Nginx 文件专项 1/1。测试 340 条混合长短行以及单条跨屏长行，向下拖动 110 点后点击缩略图 y230，滑块相对起始位置超过 180 点，逻辑行仍是 1。按编辑器实际内容和视口高度定位滑块。设置预览也复用此组件，python3 -B tests/ui/verify-editor-settings.py 通过预览隔离、设置保存、重开和失败后重试。

原先的浅色截图夹具缺少字体字段，首次修正后又检测到缺少 accent。现已补齐并加入失败提示断言。三张图均使用自动编辑器主题、字号 16、行高 2。长行折成四行，原版为五行。缩略图颜色、标尺和项目日志抽屉样式继续验收。[工具栏后审](../../../reviews/log-toolbar-post.md) · [缩略图后审](../../../reviews/log-overview-post.md)
