# SDKMAN 版本目录的真实窗口

macOS arm64。复制真实 SDKMAN 5.22.3，在隔离目录使用 Bash 5.3.9，真实公开目录返回 Java 与 Maven 候选。Java 当前本地 Corretto 8.0.472-amzn 输出 `> +`，Maven 当前 4.0.0-rc-5 输出 `> *`。产品的 Java SDKMAN 标签和内嵌 Maven SDKMAN 页分别显示实际状态。跨页重返时原搜索及状态仍可用。两个当前链接和夹具文件大小在查询前后一致。

前期后端只有候选目录，真实 SDKMAN 用 PATH 中当前候选的 bin 确认当前版本，导致缺失当前标记。补齐临时目录的 bin 布局后同一 AppContext 回归通过。两个解析回归分别验证新旧 Java 表格与 Maven 多列标记，正式 wire 核对 101 个专属方法。NSH、Rust fmt、Clippy、架构运行时和反例通过。

```sh
python3 tests/parity/verify-original-sdkman.py --sdkman EXISTING_SDKMAN_ROOT --bash SUPPORTED_BASH
cargo test --locked --offline -p flyenv-application --test sdkman -- --include-ignored
python3 tests/ui/verify-sdkman-catalog.py --sdkman EXISTING_SDKMAN_ROOT --java-home JDK21 --screenshots-dir OUTPUT
```

线上读取实测使用本机已有 HTTPS_PROXY 和循环地址 NO_PROXY。原版已有的终端管理操作、独立后审、原版同数据截图及 Linux 实机留在后续切片。

[Java 当前本地候选](sdkman-java.png) · [Maven 当前候选](sdkman-maven.png)
