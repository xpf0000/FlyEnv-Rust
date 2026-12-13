# Gradle 双版本、软件来源及 SDKMAN

在 macOS arm64 上，以 c39c72d 的 Vue 源码与实际窗口为基准。工具来自已有的 SDKMAN 安装，Gradle 9.4.1 和 8.12 使用临时副本、私有 HOME、Gradle 用户目录及 JDK 21.0.2。只执行 `gradle --version`。Homebrew 与 MacPorts 页使用只读目录夹具，MacPorts 的安装勾按原版判断本机 `/opt/local/bin/gradle`。见[原版对照](original/runtime-pages/README.md)及[后审](../../reviews/gradle-post.md)。

```sh
cargo test --locked --offline -p flyenv-gradle --test gradle -- --include-ignored --nocapture
python3 -B tests/ui/verify-gradle.py --gradle "$GRADLE_A" "$GRADLE_B" --java-home "$JAVA_HOME" --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-gradle-static.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-sdkman-gradle.py --screenshots-dir "$OUTPUT"
```

- 双语窗口核对 900×800 深色中文和 1200×800 浅色英文。六列[服务表](gradle/zh-gradle-service.png)可选版本、保存备注、设置 GRADLE_HOME 和执行[命令别名](gradle/en-gradle-alias.png)。重开核对两版、备注和别名。四个版本来源为 [Static](gradle/zh-gradle-static.png)、[Homebrew](gradle/en-gradle-homebrew.png)、[MacPorts](gradle/zh-gradle-macports.png) 和 [SDKMAN](gradle/en-gradle-sdkman.png)。切出版本页再回来保留 SDKMAN。复制命令和真实操作都使用 `gradle` 候选，修正原版复制为 `maven` 的错误。
- 实包 9.4.1 为 137,878,901 字节，SHA-256 为 `2ab2958f2a1e51120c326cad6f385153bb11ee93b3c216c5fccebfdfbb7ec6cb`。Rust 实包脚本两项通过，耗时 31.14 秒。损坏缓存重取，取消后无残包，缓存重装网络包体 0 字节，重开回执可校验。官方包首次传输曾在 300 秒达到 94.69%。延长测试等待窗口后复测通过。
- 正式窗口校验实际 [下载](gradle/gradle-downloading.png)、[已装](gradle/gradle-installed.png)和[受管版本](gradle/gradle-managed.png)。清除探测缓存并用无效 JAVA_HOME 离线重开，[失败行](gradle/gradle-missing-java.png)仍不可选择，取消删除保留文件，再输入 [Force Delete](gradle/gradle-confirmed.png) 后目录移除、[列表为空](gradle/gradle-removed.png)、缓存保留。
- SDKMAN 隔离终端覆盖[过期目录](gradle/sdkman-gradle-stale.png)、[取消](gradle/sdkman-gradle-canceled.png)、命令失败 23、真实候选目录落盘后的[刷新失败](gradle/sdkman-gradle-refresh-failed.png)、单独重试目录、重开卸载。运行时隐藏后从终端列表恢复同一 PID，取消回收。Java、Maven 和 Gradle 实际目录只读回归通过。隔离 SDKMAN 的 Maven 3.9.11 安装与卸载窗口 9 段通过，Apache SHA-512 校验后的命令和核心 JAR 逐字节相同，保留 Java 与 Maven 4。
- 核心 83 项，SDKMAN 6 项，接口 1 项，Node 19 项，应用 18+1+5 项通过。架构、协议生成与负例、Clippy、格式、TS 类型、NSH 检查与调度测试通过。Nginx 配置写入、HTTP 200、日志与重开，Redis PONG、参数读取、并行 Nginx、独立停止均复验。ohmyrust audit 仍为 91 错误、69 警告，未申报全仓严格门通过。

旧 AppDir、实际系统包管理器写操作、MCP 和 SDKMAN 首装继续各自验收。参见[首装范围](../../modules/sdkman-bootstrap.md)。
