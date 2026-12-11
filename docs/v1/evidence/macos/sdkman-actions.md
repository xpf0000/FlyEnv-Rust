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

[实际终端回执](sdkman-action-terminal.png) · [刷新后当前版本](sdkman-action-installed.png)

## Java 真实卸载

普通 Java 页从服务表确认能发现独立复制的 Amazon Corretto `8.0.472-amzn` 和系统 Oracle JDK 21.0.2。在 SDKMAN 页搜索精确候选，取消时物理发行目录和当前链接保持。确认后从共用终端隐藏任务，正常窗口收到退出码 0，当前标记与仅本地的候选行均移除。Java 服务表立即移除其精确路径，保留原有 Oracle JDK。Maven 默认链接继续指向原候选。两次正常窗口的四步 AppKit 断言均通过，重开后仍保持卸载结果。固定原版使用的 stock CLI 也通过同一隔离发行的卸载和再次卸载检查。[卸载完成窗口](sdkman-java-uninstalled.png) · [原版行为](../../reviews/sdkman-pre.md)

```sh
python3 tests/parity/verify-original-sdkman.py --sdkman SDKMAN --bash BASH5 --java-uninstall
python3 tests/ui/verify-sdkman-actions.py --sdkman SDKMAN --java-home JDK21 \
  --java-uninstall --screenshots-dir OUTPUT
```

## Java 真实下载安装

同一实际 SDKMAN 提供方目录中选择 `8.0.512.0+8.1-amzn`。先取消，隔离管理器的默认链接未变且候选目录不存在。再次确认，隐藏共用终端后继续下载，候选发布并设为当前后 SDKMAN 表显示卸载。实际传输文件为 102,952,216 字节，SHA256 `e6720fb691f51906b0345793353a061f7f8330951fddcdd6dd6d065a9f556cae` 与 Amazon 给该 macOS arm64 tar.gz 的发布值一致。[Amazon Corretto 8.512.08.1 发布](https://github.com/corretto/corretto-8/releases/tag/8.512.08.1)

新 JDK 的 `java -version` 返回 `1.8.0_512` 和 Corretto 标识。同一安装的 `javac` 编译测试类，再用其 `java` 执行并核对输出。Java 服务表出现新安装的绝对路径，重开后服务表与 SDKMAN 当前标记仍一致。此前的 Corretto 8 和 Maven 默认候选保留。两次普通窗口的五步 AppKit 断言均通过，隔离管理器、下载和编译文件随夹具退出回收。[安装后的 SDKMAN 页](sdkman-java-installed.png)

```sh
python3 tests/ui/verify-sdkman-actions.py --sdkman SDKMAN --java-home JDK21 \
  --java-install --screenshots-dir OUTPUT
```

SDKMAN 自身的正常窗口安装、默认确认的手工 PTY 输入、原版同状态视觉对照、独立审查和 Linux 实机继续验收。
