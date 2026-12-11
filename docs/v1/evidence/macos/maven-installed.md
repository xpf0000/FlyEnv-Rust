# Maven 已安装与软件源实测

macOS arm64。普通 Java 页的 Maven 标签从隔离旧应用入口与 SDKMAN 目录发现真实 Apache Maven 3.9.11 和 4.0.0-rc-5。两个路径分别对应先以 SHA512 核对的官方归档和实际 SDKMAN Maven。选择 4.0.0-rc-5，来回切换 Local 与版本库，第二窗口仍选中原路径。夹具使用真实 Oracle Java 21。两份 Maven 的离线项目验证见[原版前审](../../reviews/maven-pre.md)。

Homebrew 和 MacPorts 的窗口行来自实际管理器。Homebrew 使用单独临时目录中本次下载的公开 API 缓存，MacPorts 使用本机已安装的只读目录。已确认 Homebrew 的 maven 与 MacPorts 的 maven3，按原版描述保留兼容的 MacPorts 行。Rust 回归检查 4.0.0、rc-10、rc-5 的真实顺序和异常输出。两份 Cargo 锁、架构运行时及反例、Clippy 和 NSH 通过。

```sh
cargo test --locked --offline -p flyenv-application --test maven
python3 tests/ui/verify-maven-installed.py --maven MAVEN3 MAVEN4 --java-home JDK21 \
  --brew --brew-cache PRIVATE_BREW_CACHE --screenshots-dir OUTPUT
```

实际系统软件包写入、静态版本、SDKMAN 管理、独立后审和非 macOS 验收继续进行。

[已安装](maven-installed.png) · [Homebrew](maven-homebrew.png) · [MacPorts](maven-macports.png)
