# Http Serve 固定原版 macOS 窗口

实际原版组件、共享 CSS 与 Element Plus 语言环境在隔离 Electron 窗口运行。34 条实际布局记录已生成，保留三组常用阈值窗口及大窗口的代表画面。视觉探针中的系统面板和打开请求使用本地夹具，HTTP 则在独立探针走真实回环监听。 [独立前审](../../../../reviews/http-serve-pre.md)

| 视口 | 空态 | 运行 | 停止/恢复 | 操作 |
| --- | --- | --- | --- | --- |
| 1200×800 英文浅色 | [空态](original-1200x800-en-light-empty.png) · [拖入](original-1200x800-en-light-dragging.png) | [运行](original-1200x800-en-light-running.png) | [手动停止](original-1200x800-en-light-stopped.png) · [重开停机](original-1200x800-en-light-restored-stopped.png) | [二维码](original-1200x800-en-light-qr.png) · [移除确认](original-1200x800-en-light-remove-confirm.png) |
| 960×600 中文深色 | [空态](original-960x600-zh-dark-empty.png) · [拖入](original-960x600-zh-dark-dragging.png) | [运行](original-960x600-zh-dark-running.png) | [手动停止](original-960x600-zh-dark-stopped.png) · [重开停机](original-960x600-zh-dark-restored-stopped.png) | [二维码](original-960x600-zh-dark-qr.png) · [移除确认](original-960x600-zh-dark-remove-confirm.png) |
| 800×600 英文浅色折叠 | [空态](original-800x600-en-light-fold-empty.png) · [拖入](original-800x600-en-light-fold-dragging.png) | [运行](original-800x600-en-light-fold-running.png) | [手动停止](original-800x600-en-light-fold-stopped.png) · [重开停机](original-800x600-en-light-fold-restored-stopped.png) | [二维码](original-800x600-en-light-fold-qr.png) · [移除确认](original-800x600-en-light-fold-remove-confirm.png) |

[多目录同窗](original-1200x800-en-light-multiple.png) · [跨页保留运行](original-1200x800-en-light-returning-running.png) · [1519×934 运行态](original-1519x934-en-dark-running.png) · [布局](layout.jsonl) · [HTTP 实测](runtime.json) · [历史断言](history.log)

从仓库根运行。

```sh
python3 -B tests/parity/original-renderer/http-serve-probe.py --original-checkout ../FlyEnv --screenshots-dir OUTPUT
python3 -B tests/parity/original-renderer/http-serve-probe.py --original-checkout ../FlyEnv --runtime
```
