# SDKMAN 已安装状态和 Java/Maven 目录前审

固定原版 c39c72d 的 `Sdkman/index.ts` 由 SDKMAN 的 Bash 初始化文件与 `sdk list` 驱动。Java 解析新四列和旧六列，厂商名会继承到下一行，标识符保留厂商后缀。Maven 和 Gradle 在多列文本中区分当前版本与已安装版本。Java 与 Maven 的版本库消费同一个 SDKMAN 管理器。历史解析用例已按 [Java 原版前审](java-pre.md) 复跑。

真实 SDKMAN 5.22.3 的代码、平台与候选元数据放到临时目录。该目录各有一个真实 JDK、Maven 候选，两个 current 指向临时目录下的相对候选名。用 Bash 5.3.9 的独立会话读取公开版本目录，`sdk current` 与 current 指向一致。Java 现行输出将本地候选标记为 `> +`，实际 8.0.472-amzn 是当前 JDK。Maven 4.0.0-rc-5 在多列输出标记为 `> *`，同一行后续版本没有该状态。macOS 自带 Bash 3.2 用同一真实 SDKMAN 会在初始化输出 `bad substitution`，即使后续命令退出零也不能把该次初始化视为成功。

```sh
python3 tests/parity/verify-original-sdkman.py --sdkman EXISTING_SDKMAN_ROOT --bash SUPPORTED_BASH
```

目录读取、默认切换、真实安装和卸载需分别验收。产品在版本库揭示当前版本、本地候选身份和终端回执。Java 与 Maven 保持自身的安装表与偏好。真实用户的候选目录不作为验收写入位置。

原版窗口的已有管理动作使用 SDKMAN 的 `sdk install/uninstall`，安装默认切换由 stock CLI 的确认流程决定。使用同一 CLI、隔离目录与官方下载源，实际安装 Maven 3.9.11、核对真实 `mvn --version` 和当前候选，再卸载此默认版本。当前链接已清除，原有 Maven 4.0.0-rc-5 保持可执行。

```sh
python3 tests/parity/verify-original-sdkman.py --sdkman EXISTING_SDKMAN_ROOT --bash SUPPORTED_BASH \
  --maven-actions-java-home JDK21
```

Java 使用同一终端，传的是带厂商后缀的候选标识。用真实 Corretto `8.0.472-amzn` 的独立磁盘副本复跑，`java -version` 返回 `1.8.0_472`。卸载当前候选同时清除默认链接，隔离目录内原有 Maven 4.0.0-rc-5 及源 JDK 均保留。再次卸载同一已删除候选时，stock CLI 退出 0 并报告 `is not installed`。应用应依据版本表与目录复查确认结束状态。

```sh
python3 tests/parity/verify-original-sdkman.py --sdkman EXISTING_SDKMAN_ROOT --bash SUPPORTED_BASH --java-uninstall
```
