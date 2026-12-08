# 可重复的重构基线

源提交为 `679d43e76334b5a41e18682ae73b8e6fc83e3aa7`，原版为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在本次验收的 Apple M1、8 GiB、macOS 15.0.1 上已有 nginx 和 redis-server，无需安装或改动系统软件。Rust 1.100.1、NSH 0.8.1、ohmyrust 0.2.1。[环境与分支](evidence/A0/environment.txt) · [业务依赖](evidence/A0/crates.txt)

## 保持相同的测量口径

A0 使用第一轮 arm64 Release 并以 git diff 确认从其交付提交到本次基线的 App.tsx、src、crates、ext、两份根工程配置和业务锁文件无产品代码差异。每个进程使用临时数据根。用 measure-launch.swift 测量 3 次从启动到 CGWindow 首个可见窗口的耗时；同一进程用 measure-process.py 每秒读取一次 RSS 与 CPU，共 5 次。服务页和原生配置 Editor 的切换使用 AXPress。运行在本机编译其他工作负载时，内存压缩和文件缓存会影响结果。这是同一 Nginx 切片的前后对照。

| 指标 | A0 观测 |
|---|---|
| 应用磁盘体积 | 37,584 KiB |
| 首窗 3 次 | 1207.0、327.9、228.4 ms，未清系统缓存 |
| 服务页 RSS、编辑器 RSS | 中位 66,784、81,936 KiB |
| 错误日志页 RSS / CPU | 中位 78,720 KiB / 0.0% |
| 服务→编辑 / 编辑→服务 | 五轮中位 125.9 / 69.1 ms，含 AX 控件查询 |

原始样本在 [A0 证据目录](evidence/A0/)。第一轮已验证的单/五终端增量和 128 MiB 日志原始口径见[历史性能报告](../PERFORMANCE-REPORT.md)。默认 Rust 测试、真实下载及 HTTP、PTY、控件交互和两次 AppKit 启动均分开记录；不得从编译通过推断运行行为。保留[原测试 ID](evidence/A0/ui-identifiers.txt)用于迁移后定位。

## A6 比对条件

固定窗口尺寸、英语及对应亮暗色，使用同一配置模板、非特权回环端口和独立临时数据根。比较 Nginx 服务、配置、日志、终端和设置页，保留 Screenshot 或明确标注差异。配置测试应检查保存的字节和 revision；服务测试由独立 HTTP 客户端断言正文；设置需要重启第二个进程。同一版本目录重复启动必须受锁和运行身份约束。外部 Homebrew 修改、Windows/Linux 和公证仍保留第一轮边界。
