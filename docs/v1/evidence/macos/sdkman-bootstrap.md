# SDKMAN 首次安装与终端回收

macOS arm64，在 Gradle 正常入口验证 1200×800 英文和 900×800 中文，并切到 Java 的 SDKMAN 页面确认任务共享。所有命令在私有 HOME 中执行。Homebrew、Bash 路径及发行脚本响应由测试夹具提供。对照[原版 Vue 实拍](original/sdkman-missing/README.md)和[首装范围](../../modules/sdkman-bootstrap.md)。

```sh
TMPDIR=/private/tmp python3 -B tests/ui/verify-sdkman-bootstrap.py --screenshots-dir "$OUTPUT"
cargo test --locked --offline -p flyenv-core --lib package_manager::homebrew
cargo test --locked --offline -p flyenv-application --test sdkman
```

- [英文缺失页](sdkman-bootstrap/en-sdkman-setup-missing.png)及[中文缺失页](sdkman-bootstrap/zh-sdkman-setup-missing.png)包含 SDKMAN 官网和安装按钮。取消确认时无命令记录。Homebrew 返回 23 时跳过发行脚本，下载命令返回 22 时显示失败。两种情况均保留诊断，可以再次安装。[Homebrew 失败](sdkman-bootstrap/en-sdkman-setup-brew-failed.png)
- [运行](sdkman-bootstrap/zh-sdkman-setup-running.png)期间从 Gradle 服务页、版本页及 Java SDKMAN 来回切换。终端恢复同一进程，目录刷新禁用。取消回收进程，安装目录仍为空。实际命令次数逐项检查。
- [完成](sdkman-bootstrap/zh-sdkman-setup-complete.png)时初始化文件已落盘，目录直到点击确认后才加载。[检测成功](sdkman-bootstrap/zh-sdkman-setup-detected.png)能显示候选 9.0.0。冷启动再次识别目录，不重复执行安装。
- Homebrew 回归 6 项通过。首装主进程退出后，仍活着的子进程保持写入互斥。关闭终端回收进程后允许下一次操作。反向用例验证 Homebrew 执行中拒绝首装。应用回归核对未确认和无会话恢复的拒绝，以及 SDKMAN 参数校验。通过 Clippy、架构和协议检查，协议新增一个专属调用。
- 实际 SDKMAN 发行脚本及本机 Homebrew 写操作未执行。缺少管理器的特定机器，以及使用自定义 Homebrew 前缀完成真实首装仍待实机覆盖。

双语最终窗口复跑 21 段通过。重拍使用 /private/tmp，缺失页保留原版的等宽文字与主要按钮样式。

`nsh check App.tsx`、`scripts/verify-redis.py` 和 `scripts/verify-workflow.py` 退出 0。Redis 返回 PONG，Nginx 同时返回 HTTP 200，停止 Nginx 后 Redis 仍独立运行。普通 Nginx 流程验证配置写入、日志、来源及重开后偏好。
