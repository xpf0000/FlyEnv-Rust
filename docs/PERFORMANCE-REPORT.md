# 性能实测

设备为 2020 Mac mini、Apple M1（4 性能核、4 能效核）、8 GiB、macOS 15.0.1。原应用为已安装的 FlyEnv 4.21.2 arm64 Release。按应用进程及其应用内 helper 汇总 RSS、CPU，服务本身排除。RSS 为驻留页，会重复计算共享页，也会随系统压缩和换页变化。原应用已经运行超过 20 小时，测试期间机器还承担 NSH 首轮编译。

| 指标 | 原 FlyEnv | 原生 PoC | 口径 |
|---|---:|---:|---|
| Release 应用体积 | 511.2 MiB | 36.7 MiB | 对 .app 使用 du -sk，换算 MiB |
| 新进程到首窗 | — | 721.4、309.7、265.3 ms | 保留已运行的原应用，未清空系统文件缓存 |
| 后台空闲 RSS / CPU | 27.5 MiB / 0.0% | 82.8 MiB / 0.1% | 双方均停留在错误日志页；原版后台驻留更久。各 5 次、1 秒间隔的中位数 |
| Nginx 服务页 RSS / CPU | 368.7 MiB / 0.0% | 174.4 MiB / 0.0% | 前台选中服务页，五次采样中位数 |
| 配置编辑器 RSS / CPU | 411.7 MiB / 0.1% | 91.7 MiB / 0.0% | 前台打开配置页，同样采样 5 次 |
| 1 / 5 个终端物理内存增量 | — | +5.52 / +18.83 MiB | 同一 AppKit 开发宿主，包括实际 Shell，使用 Darwin physical footprint。原版活动会话未创建或关闭用户终端 |
| 下载及安装 CPU | — | 170.273 ms CPU / 2.783 s 墙钟，平均单核 6.117% | Nginx 1.28.0，Release 后端单次下载，含限流后核对元数据、解包和发布，排除子进程 CPU |
| 大日志尾部读取 | — | 中位 61 µs，p95 68 µs | 128 MiB 实文件，读取最后 64 KiB 并构建 JSON 值。Release、同步落盘后预热一次，31 个样本。排除编辑器渲染 |
| 切换至编辑器 / 服务页 | — | 中位 170.4 / 96.7 ms | 已启动的 Release，5 次系统辅助功能 AXPress 到目标控件可见，包含控件树遍历；未测动画帧率 |

重现进程采样使用 `python3 scripts/measure-process.py PID`。原版各样本见 evidence/flyenv-service.csv、flyenv-editor.csv、flyenv-log-idle.csv。后台 RSS 在高内存压力下尤其不稳定，不能据此推导日常占用。服务页和编辑器均是实际 Nginx 页面，PoC 实现的其他模块数量明显少于完整 FlyEnv。

Release 启动脚本 scripts/measure-launch.swift 记录新进程创建至 CoreGraphics 首次报告本进程可见窗口的时间，10 ms 轮询，连续三次。该指标包含创建原生窗口，未等待版本扫描完成，也未重启操作系统。终端和日志的测量边界分别见 [终端验证](TERMINAL-FEASIBILITY.md) 与 [后端实机证据](backend-evidence.md)。


本机两个服务页分别有 7 个和 1 个应用进程。PoC 的五个服务页 RSS 样本为 65.6–174.4 MiB，构建时的内存压力使同一页在数秒内发生换页。日志页上，长时间驻留的原版 RSS 反而更低。因此，体积差异比内存比例更适合直接引用。上述启动样本是三次独立进程启动；首轮之前没有清理系统缓存，原版保留用户运行中的会话，缺少可对比的冷启动值。

启动用 [Swift 测量脚本](../scripts/measure-launch.swift) 和 [启动样本](evidence/poc-launch.csv) 复核。页面交互见 [辅助功能测量](../scripts/measure-navigation.swift) 和 [五轮响应时间](evidence/poc-navigation.csv)。各页原始采样分别为 [服务页](evidence/poc-service.csv)、[配置页](evidence/poc-editor.csv)、[日志页](evidence/poc-log-idle.csv)。内存与交互数据采于同版本 Release；最终重新打包的唯一界面调整为通知显示位置。

最终 ZIP 解压后再进行三次同口径启动，首窗分别为 771.5、188.7、208.8 ms；完整 ZIP 为 17.3 MiB。[归档实测](evidence/macos-release.txt)
