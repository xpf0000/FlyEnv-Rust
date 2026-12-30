# NodeJS 内置版本的进度行

对照 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加任务开始时的工作区改动。

2026-12-29，macOS arm64。原版 Nodejs 的内置版本使用专属表。Native 通过 [versionsTab](../../../../../../src/modules/Nodejs/Versions/Index.tsx) 挂载真实控件，外部列表与异步进度由[组件用例](../../../../../../tests/ui/NodeProgressProbe.tsx)提供。另一行始终保留 Install。测量时未装软件，也没有把可控百分比当成真实网络速度。

```sh
python3 -B tests/ui/verify-runtime-progress.py --node --screenshots-dir "$OUT/node"
```

| 状态 | 传入百分比 | 显示 | 填充宽度 |
| --- | --- | --- | ---: |
| [启动](transfer-initial.png) | null | 仅忙碌指示 | 0 |
| [收到起始读数](transfer-received.png) | 0 | 0% | 0 |
| [下载中](transfer-partial.png) | 25 | 25% | 37 |
| [安装中](transfer-complete.png) | 100 | 100% | 147.5 |

[测量脚本](../../../../../../tests/ui/verify-runtime-progress.py)比较同一 830×650 窗口四帧。以完成帧中新出现的最长连续填充校准有效轨道，在同一行计算 2 倍图中的逻辑宽度。四帧分别核对忙碌项和空闲项的操作。结果退出 0。以下两项是 NodeJS 正式版本行的量测，独立于[公共表对照](checks.md)中 179pt 的记录。

- `static.initial` 从内置版本页挂载 24.14.0 的进度行。未知总量时操作区忙碌，百分比控件未出现。初次传入 0% 时填充为 0，另一行 25.0.0 的操作按钮仍在。
- `static.partial` NodeJS 专属版本行收到 25% 后显示 25%，实测填充 37/147.5pt。传入 100% 时才填满 147.5pt。独立传输测试另验 1/4 字节进度。

官方归档的实际取消、并行安装、重开、凭据校验和移除见 [NV3](releases.md)。组件脚本不涉及真实镜像或分发服务。
