# 共享日志卡原版工具栏

正常 Nginx Error Log 和 Log，macOS arm64，英文浅色 1200×800。真实应用卡为 884×702 点，左下方依序定位、刷新、清空。共享控件实测三枚按钮各宽 52 点。Cmd+F 打开搜索和已有阅读工具，可从阅读工具栏关闭。 [原版源码与前审](../../../reviews/log-toolbar-pre.md)

Nginx 真文件验证缺失、零字节、非空、取消清空、实际清空及两日志相互隔离。共享 AppKit 测试另外覆盖权限读失败恢复、只读粘贴、尾部增量、CJK 和 UTF-16 着色。 [真实内容](log-content-pane.png) · [空文件](log-empty-pane.png) · [缺失](log-missing-pane.png)

```sh
nsh test tests/ui/LogReader.test.tsx --target macos
python3 -B tests/ui/verify-log-files.py --screenshots-dir OUTPUT
```

两条命令退出 0。共享测试 3/3，通过正常 Nginx 入口的用例 1/1。软折行缩略图的滑块拖动及项目日志抽屉样式继续独立验收。
