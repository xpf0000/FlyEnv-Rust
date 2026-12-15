# 共享 Static 和 Service 的正常 macOS 窗口

在 macOS arm64 使用相同的 ZincSearch 0.4.10 停止行、用户设置和原版目录，比较固定原版与正常 AppKit。三组通过两等宽槽、200／120／120 点固定槽、安装按钮命中范围、横滚时 Action 不移动和真实点击详情。800 另核对实际系统剪贴板写入对应官方 URL。

| 窗口 | 原版 Vue | 新版 AppKit |
| --- | --- | --- |
| 800×600 英文浅色折叠 | [Static](original/original-800-en-zincsearch-static.png) · [Service](original/original-800-en-zincsearch-service.png) | [Static](en-800-static.png) · [Service](en-800-service.png) |
| 960×600 英文浅色展开 | [Static](original/original-960-en-zincsearch-static.png) · [Service](original/original-960-en-zincsearch-service.png) | [Static](en-960-static.png) · [Service](en-960-service.png) |
| 960×600 中文深色展开 | [Static](original/original-960-zh-zincsearch-static.png) · [Service](original/original-960-zh-zincsearch-service.png) | [Static](zh-960-static.png) · [Service](zh-960-service.png) |

[独立同态复核](../../../reviews/shared-tables-post.md) · [原版 DOM 度量](original/layout.jsonl) · [像素测量](raster.log) · [测量脚本](measure-raster.swift)

从仓库根运行。

```sh
python3 -B tests/parity/original-renderer/zincsearch-probe.py --original-checkout ../FlyEnv --shared-widths --screenshots-dir ORIGINAL_OUTPUT
python3 -B tests/ui/verify-shared-tables.py --screenshots-dir NATIVE_OUTPUT
```

同一 macOS 构建还通过原生 Static suite 2/2、ServiceTable suite 3/3、Nginx 真实 Common 三场景，并用已有本机 Nginx 与 Redis 在隔离根完成 HTTP 200、RESP PONG、配置读取、分别停机和端口清理。Redis 在 Nginx 停止后保持响应。
