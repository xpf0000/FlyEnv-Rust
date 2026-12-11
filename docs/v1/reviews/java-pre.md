# Java 安装发现与项目的原版前审

固定原版 c39c72d 的 Java 模块有项目、服务安装表、JDK 版本管理和 Maven 四个入口。Java 项目共用 LanguageProject，每个项目绑定真实工具链，同时保留运行命令、工作目录、环境、日志和平台差异。IntelliJ IDEA 的打开操作来自项目入口插槽。SDKMAN 同时服务于 JDK 与 Maven 库。

| 源码 | 已核对行为 |
| --- | --- |
| `src/fork/module/Java/index.ts` | Unix 探测 `java -version` 和 `Contents/Home/bin/java`，合并系统 JVM、SDKMAN、包管理器、PATH 和用户目录。Windows 探测 `java.exe`。同一绝对执行文件去重，单独保留来源。 |
| `src/fork/module/Java/index.ts::fetchAllOnlineVersion` | 三个平台分别按自己的静态 JDK 文件布局检查安装。相同版本而厂商不同的包必须保留独立状态。 |
| `src/fork/module/Sdkman/parser.ts` | 解析继承的 vendor 名、符号当前/已安装列、新旧输出差异、带 + 的 GraalVM 版本和独立 identifier。 |
| `src/render/components/Java/Index.vue` | 与原版复用项目、已安装表、JDK 版本管理和 Maven 入口。实际 SDKMAN、静态下载和系统包操作要逐项验收。 |

将 `885e2c2b` 删除之前的 `java-online-installed-status-test.ts`、`sdkman-java-parser-test.ts` 和固定源码放入临时归档，以原版 esbuild 与 Node 22 成功回放两项。

实际 Oracle 21.0.2 和 Homebrew OpenJDK 25.0.4.1 各运行一个 Java 标准库 HTTP 项目，目录名含空格。两个响应分别给出精确版本、真实工作目录、独立环境变量和当前 JVM PID。监听由 `lsof` 复核，PID 65225、65231 分别持有 53688、53689。停止第二项目后第一 JVM 继续响应，两个端口最终释放。

```sh
python3 tests/parity/verify-original-java.py --java-home JDK21 JDK25
```

Rust 的 Tomcat 已能在 macOS 的 JDK bundle 和 Homebrew keg 探测实际 JVM。首段 Java 接入复用工具链版本证据、公共发现与版本缓存，以及现有独立项目前台进程。厂商同版本、SDKMAN 列表和操作、Maven 消费者、IDE 与其他平台继续单独核对，当前仅完成原版行为准备。
