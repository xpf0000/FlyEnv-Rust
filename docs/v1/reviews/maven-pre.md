# Maven 本地安装与版本入口前审

固定原版 c39c72d 在 Java 的第四个标签内展示 Maven。原版 `VersionManager/all.vue` 在 macOS 提供 Local、Static、Homebrew、MacPorts、SDKMAN，同一入口支持自定义目录和刷新。Windows 原版为 Local 和静态库，Linux 根据平台显示支持的软件源。

原版 `src/fork/module/Maven/index.ts` 从用户配置目录、已安装环境、MacPorts 的 /opt/local/share/java、SDKMAN candidates/maven 和包管理器目录找到 mvn，以实际 `mvn --version` 探测 Apache Maven 完整版本。Windows 使用 mvn.cmd。rc 等版本后缀保留，安装包解包路径和静态版本目录的真实存在由各平台分别检查。原版 Homebrew 使用精确 maven，MacPorts 限定 maven 及具名版本，描述校验后再显示。

两份真实 Maven 在独立的临时项目通过 `validate --offline`，分别是 Apache 官方归档 3.9.11 和已安装的 SDKMAN 4.0.0-rc-5。每个项目目录含空格，使用同一真实 Oracle Java 21 和各自的 Maven 临时仓库。真实命令读取各自 `pom.xml`，分别返回 BUILD SUCCESS。3.9.11 归档下载后核对 Apache 发布的 SHA512。 [官方归档](https://archive.apache.org/dist/maven/maven-3/3.9.11/binaries/)

```sh
python3 tests/parity/verify-original-maven.py --maven MAVEN_3_BIN MAVEN_4_BIN --java-home JDK21
```

首段保留独立 Maven provider，由 Java 页面消费。沿用公共安装发现与缓存、版本偏好和软件源操作。SDKMAN 管理、静态发行与其他平台保持待验。
