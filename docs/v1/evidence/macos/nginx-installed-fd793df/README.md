# Nginx 默认 Service 入口的后端对照

2026-12-12，在 macOS 15.0.1 arm64 主机从 `b65459a`（A8.6）及 `fd793df` 干净归档分别编译隔离测量入口。两版的常规 Nginx 发现请求均先读 `nginxPreferences.get`，再把已保存的目录交给 `application.installed` 的单模块 `load` 查询。回放相同 Rust 请求和 JSON 结构，同时保留两版原有的下游查询及缓存。Redis 继续走直接扫描，用作同进程的缓存与版本命令对照。

```sh
python3 scripts/measure-version-discovery.py --revision b65459a --revision fd793df \
  --verify-revision fd793df --rounds 5 --compare-items --target-dir ISOLATED_TARGET \
  --output scan-control.jsonl --nginx-installed-load-output installed-load.jsonl
```

每组共 20 个独立进程，五轮交替换序，每轮每版以空应用根启动再同根重开。系统文件页缓存保持原状。两个真实发行项（Homebrew Nginx 1.27.5 和 Redis 8.6.0）的路径、版本、来源、PATH 状态、别名和安装目录均一致。所有进程退出 0。发布原始数据时归一化私有实验根路径。[默认入口样本](installed-load.jsonl) · [直接扫描对照样本](scan-control.jsonl)

| 默认入口首轮，ms | 冷根 A8.6 → fd793df，中位数 | 冷根配对中位差 | 重开 A8.6 → fd793df，中位数 | 重开配对中位差 |
| --- | ---: | ---: | ---: | ---: |
| 进程创建至首个 Nginx 列表 | 93.61 → 92.81 | −0.80 | 71.38 → 66.64 | −3.03 |
| 读取 Nginx 偏好 | 1.16 → 1.23 | +0.11 | 0.39 → 0.42 | +0.02 |
| 单模块安装查询 | 86.66 → 84.69 | −1.96 | 66.03 → 60.06 | −4.11 |

直接扫描对照中，进程创建至首个 Nginx 列表的配对中位差为冷根 +3.91 ms、重开 +4.66 ms。默认入口和直接扫描的各进程都只执行一次 Homebrew 环境命令，冷根各执行实际 Nginx 和 Redis 版本命令一次，同根重开零条版本命令。默认入口第一次查询两版均为 Nginx 8 次和 Redis 52 次目录读取，同进程第二次 Nginx `load` 为零次目录读取。直接扫描的两次 Nginx 请求仍各为 8 次。

该回放确认实际 Service 列表后端路线在本机保持版本探测与目录缓存行为，未出现发行窗口观测到的约 29–35 ms 的配对中位差。原生窗口的额外轮询涉及 TSX、原生挂载和辅助功能，下一层原因仍需在该窗口路径实测。原版在没有当前版本时也默认切到版本管理，依据固定原版 `src/render/components/Nginx/Index.vue` 的 `checkVersion()` 和 `src/render/core/Module.ts`，因此保留默认页语义。[发行窗口对照](../window-fd793df/README.md)
