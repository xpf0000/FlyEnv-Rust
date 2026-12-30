# 项目文档索引

接续开发从[开发手册](DEVELOPMENT.md)、[当前架构](architecture/README.md)和[模块接入步骤](architecture/ADDING-A-MODULE.md)开始。它给出源码入口、桥接调用、回归命令和待验证项。构建环境与安装包用法见[项目 README](../README.md)。以下报告保留各阶段实际运行时的条件和结果。

| 想查什么 | 文档 |
|---|---|
| 接续 V1 迁移及查阅候选验收 | [当前进度](v1/STATUS.md) · [逐项清单](v1/migration/README.md) · [发行验收条件](v1/RELEASE-CHECKLIST.md) |
| 版本扫描、已安装列表及重启探测缓存 | [A8.6 环境与目录缓存](architecture/a8/GATE-A8.6.md) · [A8 专项验收](architecture/a8/FINAL-REPORT.md) · [版本查询契约](architecture/a8/VERSION-DISCOVERY-CONTRACT.md) · [同机实测](architecture/a8/PERFORMANCE-REPORT.md) |
| 继续迁移下一个内置模块 | [A7 架构验收](architecture/a7/FINAL-REPORT.md) · [原版决策与新版实现](architecture/a7/LEGACY-ALIGNMENT.md) · [完整回归](architecture/a7/REGRESSION-REPORT.md) |
| 当初要验证什么，采用条件是什么 | [任务原文](../task.md) · [最终选型与采用条件](FINAL-REPORT.md) |
| 安装、修复与 Windows 授权方式 | [帮助程序迁移](v1/modules/helper.md) · [三端验收与未验项](v1/evidence/helper-checks.md) |
| 三端哪些操作走 Helper，如何减少提权 | [原版调用清单、免 hosts 域名与按次授权方案](architecture/HELPER-ALTERNATIVES.md) |
| 原版 FlyEnv 的功能在哪，新项目如何对应 | [原版源码分析](SOURCE-ANALYSIS.md) · [逐项功能映射](FEATURE-MAPPING.md) |
| TSX、原生扩展、Rust crate 如何分工 | [技术设计](TECHNICAL-DESIGN.md) · [Gate 0 工具链与桥接验证](GATE-0.md) |
| 窗口、侧栏、控件、主题及语言 | [Gate 1 桌面框架](GATE-1.md) · [Gate 5 外观与持久化](GATE-5.md) · [同尺寸对照截图](screenshots/) |
| Nginx 服务、安装、配置、日志 | [Gate 2 服务](GATE-2.md) · [Gate 3 下载](GATE-3.md) · [Gate 4 文件](GATE-4.md) · [后端实测与复现命令](backend-evidence.md) |
| PTY、Homebrew、中文输入与选区 | [终端可行性与实机记录](TERMINAL-FEASIBILITY.md) |
| 第三方插件、宿主权限与跨平台移植 | [插件可行性](PLUGIN-FEASIBILITY.md) · [平台验证矩阵](PLATFORM-COMPATIBILITY.md) |
| 发行质量、完整业务链及性能 | [Gate 6 综合验收](GATE-6.md) · [性能口径和样本](PERFORMANCE-REPORT.md) · [macOS 发行验签记录](evidence/macos-release.txt) |

[evidence/](evidence/) 存放命令输出、采样、测试步骤和部分实机截图。[workflow.steps](evidence/workflow.steps) 是端到端脚本会执行的输入；[native-workflow.txt](evidence/native-workflow.txt) 是一次成功运行的输出。重跑后注明测试环境与版本，便于判断历史结论是否仍然成立。
