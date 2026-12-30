# 语言和运行时的 macOS 实测记录

2026-12-29 在 macOS 15.0.1 arm64 上，使用 NSH 0.8.1 和 Rust 1.100.1，从侧栏和正式桥接入口验证。原版 FlyEnv 固定为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Native 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 及已有修改。[工作包](../../../modules/language-runtime.md)说明模块归属、差异和数据保护。[前审](../../../reviews/language-runtime-parity-pre.md)记录起点与分工。PHP 和 PHP-FPM 不在本轮范围。

## 逐项索引

“场景”链接包含操作、检查点、截图和公共探针。行为正向核对原版入口，反向核对 Rust 实际效果。表中数字由独立前审清单和每个模块的验收报告计数，共 199 项行为、555 项检查。每个目标的条件排除分别给出原因。

| 模块 | 行为 | 场景 | 条件排除 | 同状态整窗 | 验收报告 |
| --- | ---: | ---: | ---: | --- | --- |
| Bun | 7 | [34](bun/checks.md) | 8 | [Vue](bun/original-bun-1200-en-light-projects.png) · [NSH](bun/native-bun-1200-en-light-projects.png) | [module.bun](../../../acceptance/module.bun.json) |
| Deno | 6 | [37](deno/checks.md) | 6 | [Vue](deno/original-deno-1200-en-light-projects.png) · [NSH](deno/native-deno-1200-en-light-projects.png) | [module.deno](../../../acceptance/module.deno.json) |
| .NET | 8 | [37](dotnet/checks.md) | 6 | [Vue](dotnet/original-dotnet-1200-en-light-projects.png) · [NSH](dotnet/native-dotnet-1200-en-light-projects.png) | [module.dotnet](../../../acceptance/module.dotnet.json) |
| Erlang | 6 | [34](erlang/checks.md) | 7 | [Vue](erlang/original-erlang-1200-en-light-projects.png) · [NSH](erlang/native-erlang-1200-en-light-projects.png) | [module.erlang](../../../acceptance/module.erlang.json) |
| Flutter | 17 | [34](flutter/checks.md) | 8 | [Vue](flutter/original-flutter-1200-en-light-projects.png) · [NSH](flutter/native-flutter-1200-en-light-projects.png) | [module.flutter](../../../acceptance/module.flutter.json) |
| Go | 15 | [37](golang/checks.md) | 6 | [Vue](golang/original-golang-1200-en-light-projects.png) · [NSH](golang/native-golang-1200-en-light-projects.png) | [module.golang](../../../acceptance/module.golang.json) |
| Gradle | 8 | [27](gradle/checks.md) | 12 | [Vue](gradle/original-gradle-1200-en-light-sources.png) · [NSH](gradle/native-gradle-1200-en-light-sources.png) | [module.gradle](../../../acceptance/module.gradle.json) |
| Java | 16 | [37](java/checks.md) | 6 | [Vue](java/original-java-1200-en-light-projects.png) · [NSH](java/native-java-1200-en-light-projects.png) | [module.java](../../../acceptance/module.java.json) |
| NodeJS | 67 | [34](node/checks.md) | 8 | [Vue](node/original-node-1200-en-light-projects.png) · [NSH](node/native-node-1200-en-light-projects.png) | [module.node](../../../acceptance/module.node.json) |
| Perl | 5 | [34](perl/checks.md) | 7 | [Vue](perl/original-perl-1200-en-light-projects.png) · [NSH](perl/native-perl-1200-en-light-projects.png) | [module.perl](../../../acceptance/module.perl.json) |
| Python | 8 | [34](python/checks.md) | 7 | [Vue](python/original-python-1200-en-light-projects.png) · [NSH](python/native-python-1200-en-light-projects.png) | [module.python](../../../acceptance/module.python.json) |
| RoadRunner | 7 | [34](roadrunner/checks.md) | 8 | [Vue](roadrunner/original-roadrunner-1200-en-light-projects.png) · [NSH](roadrunner/native-roadrunner-1200-en-light-projects.png) | [module.roadrunner](../../../acceptance/module.roadrunner.json) |
| Ruby | 5 | [34](ruby/checks.md) | 7 | [Vue](ruby/original-ruby-1200-en-light-projects.png) · [NSH](ruby/native-ruby-1200-en-light-projects.png) | [module.ruby](../../../acceptance/module.ruby.json) |
| Rust | 10 | [37](rust/checks.md) | 6 | [Vue](rust/original-rust-1200-en-light-projects.png) · [NSH](rust/native-rust-1200-en-light-projects.png) | [module.rust](../../../acceptance/module.rust.json) |
| Swoole CLI | 6 | [34](swoole-cli/checks.md) | 8 | [Vue](swoole-cli/original-swoole-cli-1200-en-light-projects.png) · [NSH](swoole-cli/native-swoole-cli-1200-en-light-projects.png) | [module.swoole-cli](../../../acceptance/module.swoole-cli.json) |
| Zig | 8 | [37](zig/checks.md) | 6 | [Vue](zig/original-zig-1200-en-light-projects.png) · [NSH](zig/native-zig-1200-en-light-projects.png) | [module.zig](../../../acceptance/module.zig.json) |

## 截图读法

每个目录按相同窗口、语言、主题和数据配对，`original-` 是固定版本渲染，`native-` 是正式应用。1200×800 英文浅色从空偏好开始，800×600 中文深色带第二项偏好，1480×800 中文浅色保留失联的选中项。多数目录的主图是项目列表，Gradle 的主图是来源页。已装表使用 `first` 比较尚未加 PATH 的状态，`service` 比较已设置状态，`sources` 比较版本来源。两端真实发现的宿主安装可能不同。不要把额外安装行当成同一份受控数据。出错后的通知见各目录的 `error.png`。原生字体、滚动条、系统面板和焦点圈按平台绘制。

- Maven 的 Local 独立于 JDK。两行样本 2.10.0 和 2.9.1，初始未加入 PATH，首行选中。比较[原版](java/original-java-1200-en-light-maven.png)与[迁移版](java/native-java-1200-en-light-maven.png)，同目录另有两组中文图。
- 配置对照[原版](shared/original-node-project-config.png)与[NodeJS](node/project-config.png)，日志对照[原版](shared/original-node-project-log.png)与[NodeJS](node/project-log.png)。另外 14 个有项目的模块各保留自身的 `project-config.png` 和 `project-log.png`。原版独立渲染的遮罩下没有主窗口侧栏。比较定位、选择器、操作顺序及正文边界。
- 传输分别核对[初始](shared/initial.png)、[已接收](shared/received.png)、[部分](shared/partial.png)与[完成](shared/complete.png)。托盘和启动组保留运行中与过期条目的截图，进程身份、监听和退出由独立检查确认。
- [NodeJS 专属版本行](node/transfer.md)独立实测，百分比来自正式的版本组件。验收报告的 `static.partial` 采用这组读数。模块场景表另保留公共控件的横向对照。
- [备注、PATH 与别名](shared/bindings.md)逐个覆盖 16 个模块和 Maven，含重开、两种 Shell 下的解析和删除。[Flutter 补测](flutter/doctor.md)包含实窗剪贴板和同一项目先后执行 flutter、dart 的回读。

具体命令、实测值和未覆盖条件见[复现步骤](measurements.md)。真实发行包、受控网络或命令、独立组件探针分别标注。受控结果限于所列分支，不能替代有权限的系统包管理器操作、真机或其他平台验证。

## 变更与输入核对

[后端、宿主及锁文件](changes-native.tsv)、[界面及契约](changes-frontend.tsv)、[测试、探针及门禁](changes-checks.tsv)按路径给出两列 SHA-256。第一列对应本轮起点，已修改或未跟踪的文件使用冻结快照，其余使用 Native 起点提交。第二列对应本轮提交前的工作区内容。短横表示文件在该侧不存在。清单覆盖实现和验证源码，独立审查、行为记录、说明文档、截图不在源码表中。

[本轮缓存输入](archives.sha256)是临时目录内 11 个测试归档的摘要。文件名前缀为测试用的相对路径，不代表发行商的原始命名。此表用于识别复现实验的输入，不改变每个发布者原有的校验条件。原包、临时 HOME 和诊断全文均未纳入仓库。
