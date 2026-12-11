# SDKMAN 安装和卸载的真实窗口

macOS arm64，SDKMAN 5.22.3，Bash 5.3.9 和 Oracle JDK 21.0.2。普通 Java 窗口内的 Maven 页搜索 3.9.11，取消后原 Maven 4 默认链接未变，目标目录尚不存在。确认后，实际 SDKMAN 在共用 PTY 安装 3.9.11。隐藏终端等待完成，返回终端显示退出码 0 和设为默认的回执。SDKMAN 目录标记为当前，Maven 安装表同时出现旧版和新版的实际绝对路径。运行新安装的 `mvn --version` 返回 `Apache Maven 3.9.11`。

隔离 SDKMAN 启用了内置校验，服务端响应没有显示可用摘要。复跑以另行按 Apache 发布的 SHA512 校验和解包的 3.9.11 为参考，核对安装的 `bin/mvn` 和 `maven-core-3.9.11.jar` 字节一致。确认卸载后，3.9.11 目录和默认链接删除，Maven 安装表只去掉这次删除的路径。原有 Maven 4 及 Java 当前链接保留。重开正常窗口后仍可搜索到可安装的 3.9.11 和原有 Maven 4。整个流程只写隔离根目录。

前期一次 NSH 热重载切断 AppKit 测试会话，另一次线上下载超过 NSH 单步 30 秒。最终复跑在宿主外限时等实际可执行文件出现，再进入 UI 断言。九个 AppKit 步骤均通过。真实原版 stock `sdk install/uninstall`、两个 SDKMAN 解析回归、桥接确认与候选格式回归、架构、Clippy、NSH build/check 和 102 个专属方法的 wire 校验也通过。

```sh
python3 tests/parity/verify-original-sdkman.py --sdkman SDKMAN --bash BASH5 --maven-actions-java-home JDK21
python3 tests/ui/verify-sdkman-actions.py --sdkman SDKMAN --java-home JDK21 \
  --apache-maven VERIFIED_APACHE_3911 --screenshots-dir OUTPUT
cargo test --locked --offline -p flyenv-sdkman
cargo test --locked --offline -p flyenv-application --test sdkman
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
```

Java 安装卸载、SDKMAN 自身安装、默认确认的手工 PTY 输入、原版同状态视觉对照、独立审查和 Linux 实机继续验收。

[实际终端回执](sdkman-action-terminal.png) · [刷新后当前版本](sdkman-action-installed.png)
