# macOS 发行窗口复测 eae1a62

2026-12-12 在 macOS 15.0.1 arm64 复用 A8.6 发行包，对照从 `eae1a62` ZIP 解包并通过严格签名检查的应用。与 [`fd793df` 的对照](../window-fd793df/README.md) 使用相同脚本、Homebrew Nginx 1.27.5、引导完成设置及 Service 入口。五轮换序，各自使用私有数据根，同根冷开和重开各一次。20 个进程均正常退出，测量脚本退出 0。[原始样本](windows.csv)

```sh
python3 scripts/version-measure/compare-windows.py \
  --before 'dist/a86-release/FlyEnv Native PoC.app' --after "$app" \
  --before-label A8.6 --after-label V1-preflight-eae1a62 \
  --after-onboarding --open-nginx-service --rounds 5 --output windows.csv
```

| 耗时 | 冷开中位数 A8.6 → eae1a62 | 冷开配对中位差 | 重开中位数 A8.6 → eae1a62 | 重开配对中位差 |
| --- | ---: | ---: | ---: | ---: |
| 首个窗口 | 225.6 → 248.2 ms | +23.9 ms | 221.5 → 238.0 ms | +18.0 ms |
| 首个可选 Nginx 版本行 | 291.2 → 340.5 ms | +48.1 ms | 287.2 → 330.6 ms | +36.9 ms |
| Service 操作至可选行 | 6.6 → 31.8 ms | +24.0 ms | 6.8 → 31.5 ms | +22.3 ms |
| 成功读到行的那轮探测 | 6.6 → 8.2 ms | +1.9 ms | 6.9 → 7.1 ms | −0.2 ms |

A8.6 读到行需要一次辅助功能探测，`eae1a62` 的十次启动均需要两次。该分布与前一包一致。新包首轮冷开首窗 724.7 ms，保留在样本。配对差包括脚本的 10 ms 轮询与未命中探测，仍需定位 TSX、原生挂载与 AX 更新各段耗时。先前的正式 Rust 列表路径复测覆盖 `fd793df`，同根重开版本探测为零。[Rust 路径对照](../nginx-installed-fd793df/README.md)
