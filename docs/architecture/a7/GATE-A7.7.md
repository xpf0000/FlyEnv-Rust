# A7.7 完整回归与发行验证

从 `8440afa` 的契约与 CI 提交开始。本文件首次进入 Git 的提交即 A7.7 提交。macOS arm64 的 Nginx、Redis、模块注册、真实 PTY、关闭回收及发行包通过。**阶段结论为 CONDITIONAL PASS**。下一项内置模块可在这些已验证能力内迁移。锁屏期间未取得物理拼音输入和 Release 编辑器、日志页的完整界面采样。[测试矩阵](REGRESSION-REPORT.md) · [架构验收](FINAL-REPORT.md)

## 回归中修复的问题

- 在终端直接运行的 Rust 测试中，Nginx 与 Redis 扫描同时返回空列表。用能正常返回的命令缩小到 Darwin 的进程组清理，复现 `EPERM`。探测本身已经输出结果，父进程在只剩已退出组长时尝试发信号，错误覆盖了结果。让控制管道的观察进程一直存活到父进程清理该组。正常命令的 stdout、stderr、退出码 0 和 7 现在都有确定性断言，超时、宿主异常结束和无关进程存活的原测试也通过。[首次失败](evidence/A7.7/cargo-test--p-flyenv-platform---locked-completed_probes_preserve_output------nocapture.log) · [修正后六项平台测试](evidence/A7.7/cargo-test--p-flyenv-platform---locked------nocapture.log)
- PTY 测试遇到 Ctrl+C 早于 sleep 获得前台、或下一行在终端处理 VINTR 时被冲掉的时序窗口。现在由前台作业报告 ready，测试发 Ctrl+C，待 shell 提示符重新出现才发送退出命令，保留原有 TTY、尺寸、字符、信号和退出码断言。[workspace 复测](evidence/A7.7/cargo-test---workspace---locked-run3.log)
- 真实下载首次在 GitHub 直连阶段失败。为测试输出增加下载进度错误，复核 HTTPS 后对测试进程使用已有代理。重试得到发布者摘要并完成取消、重试、服务和卸载；独立 AppKit 操作也通过。应用的允许来源、校验及超时策略保持有效。[Nginx 全链路](evidence/A7.7/cargo-test--p-flyenv-application---locked---test-workflow------include-ignored---nocapture---test-th-run3.log)
- 性能测试驱动遇到 macOS 辅助功能对象树回环，两次访问器崩溃。改为遍历窗口、按元素去重，测量进程使用独立的窗口恢复设置。锁屏时目标控件仍无法访问，驱动报告失败。增加可独立复跑的 `--service-only`，只采实际可获得的启动及空闲样本。[所有尝试及退出码](evidence/A7.7/commands.tsv)

发行 ZIP 使用同一个应用 ID 和 NSH 版本；新目录解压后，arm64 架构、依赖许可清单及严格签名验证均通过。产物位于 Git 忽略的 dist/a7。带本机路径或主机名的截图仅留在该目录的 qa-screens，其余截图和逐图摘要进入证据。[发行验签](evidence/A7.7/release.txt) · [图像摘要](evidence/A7.7/screenshots.tsv)
