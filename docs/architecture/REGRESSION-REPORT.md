# 重构回归与性能对照

验收环境为同一台 Apple M1、8 GiB、macOS 15.0.1。每组服务或 UI 测试使用独立数据根，只启动本次测试拥有的进程。生产应用的标识、版本与第一轮发布相同。以下结果按真实覆盖面记录。

| 范围 | A6 结果与证据 |
|---|---|
| Rust 工程与边界 | 两份 Cargo.lock 随 workspace 更新。默认工作区 39 项通过、5 项 opt-in，另运行全部适用 opt-in。fmt、Clippy -D warnings 通过。架构门禁检查真实 crate 依赖、TS 相对/alias 导入、反向依赖、硬编码及 manifest；负例拒绝改名依赖、环和私有模块导入。AppKit 再通过实际 bridge 比对两个注册模块的能力。[执行清单](evidence/A6/commands.jsonl) · [运行时清单对照](evidence/A6/manifests-final.log) |
| 服务与版本 | 真实 Nginx 安装包 1,825,696 字节，SHA-256 与预期一致。扫描、安装选择、取消/重试、暂存清理、HTTP、端口冲突、关闭与卸载通过。未知长度/网络中断/校验失败有受控测试。下载至安装本轮实测 3.45 秒。[真实后台](evidence/A6/nginx-native.log) · [公共层测试](evidence/A6/final-workspace.log) |
| 配置与日志 | revision 冲突、符号链接/硬链接、编码、权限、UTF-8 分块、轮转和截断有 Rust 断言。原生 Editor 的缩进、撤销/重做、查找替换以及保存后 nginx -t 均通过。完整工作流在独立客户端核对 HTTP 正文与 access log。[AppKit E2E](evidence/A6/full-nginx-ui.log) · [Editor](evidence/A6/editor.log) |
| 页面、外观与设置 | 主题、中英文、主题色、两次启动偏好、宽窄窗口及占位页通过。A0/A6 十组同尺寸截图，RGB 差异为 0.1686%–1.1122%。最大差异来自 brew 完成后等待版本刷新再发通知的时机。[截图与逐图对照](evidence/A6/ui/comparison.md) |
| 长任务与退出 | 真实 PID 和退出码来自 Rust。控制器测试覆盖重复确认/调用、转页、迟到事件、取消/失败重试、部分刷新失败、关闭失败与退出取消。取消订阅后不继续投递，重新订阅可恢复。[控制器](evidence/A6/StaticController.log) · [退出](evidence/A6/Lifecycle.log) · [事件](evidence/A6/Subscription.log) |
| 终端与包管理 | 真实 PTY、键盘 Ctrl+C、resize、保留会话、退出码、两模块同键隔离和清理通过。实际 Homebrew 仅查询版本。实机百度拼音产生“你好”，原生鼠标拖选及独立 headless 粘贴用例通过；系统剪贴板既有内容保留。[输入、选区与资源数据](evidence/A6/terminal/README.md) · [仿真器及 Homebrew](evidence/A6/emulator.log) |
| 第二模块 | Redis 8.6.0 与 Nginx 1.27.5 同窗并行，分别返回 RESP PONG、HTTP 200；保存的 timeout=23 由运行中服务读回。停止 Nginx 后 Redis 仍能响应，结束后两个端口均释放。另测 Redis 独立根、非法配置、端口冲突、重启更换 PID 和 Drop。[第二模块报告](SECOND-MODULE-VALIDATION.md) · [Rust 实测](evidence/A6/redis-native.log) |
| ohmyrust | doctor、audit、deps 实跑；最终 audit 为 0 个 error，42 个 warning 均在 NSH 生成 runner。单独检查手写 Rust 的 49 个文件，audit 评分 100，0 findings。strict 返回 2，fmt/Clippy/test/deny/machete 五项通过。deps 报告 15 个多版本 crate。[审计](evidence/A6/final-audit.log) · [严格门禁](evidence/A6/final-strict.log) |

## 性能口径

- 开发宿主的页面切换测五轮，服务/配置页中位数由 A0 的 240/226 ms 变为 A6 的 209/224 ms。0/1/5 个真实 PTY 的宿主及子进程 footprint 中位差为 −0.20/+0.36/+0.48 MiB。机器内存压缩和短期采样会影响结果。[界面计时](evidence/A6/ui/page-switch.tsv) · [终端样本](evidence/A6/terminal/memory.csv)
- 128 MiB 实文件的 64 KiB 日志尾部测试交错执行旧、新 Release 各五轮，每轮 31 次热读，五轮中位数的中位数为 63 和 146 微秒。旧测试直接取模块返回的 JSON Value，新测试调用正式应用路由，增加了响应序列化及测试客户端的反序列化。这个差值衡量完整调用路径，同时包含测量边界变化。轮询周期为 850 ms，单次返回量仍有界。[原始十轮样本](evidence/A6/performance/log-tail-samples.json) · [构建条件](evidence/A6/performance/log-tail-build.json)

### 同机 Release 对照

同一台 Mac 各跑两轮，第一轮先启动旧版，第二轮先启动新版。下表各格均按「旧版 → A6」排列。每个版本启动三次，记录从创建进程到首个窗口可见的中位数；系统文件缓存沿用当时状态。[正序样本](evidence/A6/performance/paired.tsv) · [反序样本](evidence/A6/performance/reverse/paired.tsv)

| 指标 | 第一轮 | 第二轮 |
|---|---:|---:|
| 首个窗口可见（ms） | 228.8 → 206.7 | 205.4 → 200.8 |
| 切换到配置页（ms） | 46.7 → 48.3 | 48.8 → 46.1 |
| 返回服务页（ms） | 31.3 → 32.9 | 33.3 → 34.2 |
| 服务页 RSS（KiB） | 83,104 → 182,672 | 83,472 → 83,616 |
| 配置页 RSS（KiB） | 138,608 → 230,320 | 137,680 → 137,456 |
| 空闲日志页 RSS（KiB） | 137,472 → 229,376 | 136,720 → 136,496 |
| 128 MiB 日志页 RSS（KiB） | 174,192 → 252,264 | 172,928 → 162,840 |
| 128 MiB 日志页 CPU（%） | 1.10 → 0.25 | 1.05 → 1.20 |

服务页 RSS 的首轮差距在反序测试中缩至 144 KiB。再以新、旧、旧、新顺序启动四个独立进程，两版都分别出现约 81 MiB 和 289 MiB 的 RSS，同档位差异小于 1 MiB。高占用的触发条件仍待定位，目前样本无法量化版本自身带来的内存变化。应用包占用由 37,584 增至 37,768 KiB（+184 KiB，约 0.5%）。[四次独立进程及 physical footprint](evidence/A6/performance/memory-check/README.md) · [旧包大小](evidence/A6/performance/before/release-size.txt) · [新包大小](evidence/A6/performance/after/release-size.txt)

## 验证边界

Windows/Linux GUI、ConPTY、UAC、GTK 与桌面组合仍待对应实机；macOS Developer ID、公证、系统 Helper、第三方插件宿主未纳入本轮。未实际执行系统包安装/卸载、系统剪贴板往返及候选窗定位。正式产品选型维持 **CONDITIONAL GO**。
