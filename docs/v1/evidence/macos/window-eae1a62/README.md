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

A8.6 读到行需要一次辅助功能探测，`eae1a62` 的十次启动均需要两次。该分布与前一包一致。新包首轮冷开首窗 724.7 ms，保留在样本。配对差包括脚本的 10 ms 轮询与未命中探测。先前的正式 Rust 列表路径复测覆盖 `fd793df`，同根重开版本探测为零。[Rust 路径对照](../nginx-installed-fd793df/README.md)

## 对齐首次进入的页签状态

固定原版 `c39c72d` 的 Nginx 页面调用 `AppModuleSetup('nginx').checkVersion()`。未选择版本时打开 Versions，已有选择时首次打开 Service。原版该判断可追溯到 `b51d8632`。此前的空偏好复测对 A8.6 相当于点击已选中的 Service，对 V1 则是从 Versions 切换并挂载 Service。

同一主机为三种入口各采集 20 个进程。已有选择的两组在各自新数据根的偏好中保存相同的本机 Nginx 绝对路径，目录缓存仍从空状态开始。直接打开组等待 Service 成为已选页签。往返组在两版都先打开 Service，再选中 Versions，最后点击 Service。表中配对差按轮取 V1 耗时减 A8.6 耗时的中位数。

| 入口 | 每次找到版本行所需探测 A8.6 → V1 | 冷开版本行配对差 | 重开版本行配对差 | Service 入口后配对差，冷开 / 重开 |
| --- | ---: | ---: | ---: | ---: |
| 无已保存版本，点 Service | 1 → 2 | +37.0 ms | +42.3 ms | +21.8 / +20.9 ms |
| 已保存版本，直接进入 Service | 1 → 1 | +1.6 ms | −0.4 ms | +0.1 / −0.1 ms |
| 已保存版本，Versions 切回 Service | 2 → 2 | −4.8 ms | +2.7 ms | −2.9 / −0.3 ms |

两版同样从 Versions 切回 Service 时，首轮探测均未命中，第二轮命中。相同入口下版本行的差异落在单次 10 ms 轮询间隔内，保留原版的首选页签规则和 A8.6 的版本缓存。此结论覆盖本机 Nginx 路径。未单独量化宿主挂载、AX 树更新或其他模块。[空偏好补测](explicit-entry.csv) · [已有选择](saved-entry.csv) · [页签往返](roundtrip-entry.csv)

使用上方命令，分别选 `--open-nginx-service`、`--saved-nginx-selection` 或 `--roundtrip-nginx-tabs`。新增采样记录第一次版本行探测的开始与耗时。A8.6 的行只用样式表示选择，两个版本均按同一可执行文件的 AX 标识测量。未加入口选项的旧调用也复跑了 A8.5 和 A8.6，保留原六列，四次启动均正常退出。[旧调用冒烟](legacy-entry-smoke.csv)
