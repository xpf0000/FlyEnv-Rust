# 语言和运行时第二轮前审

用户要求对齐语言和运行时，明确排除 PHP、PHP-FPM。目标由 INVENTORY.json 的 language 分组确定。固定相邻干净仓库 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Native 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d，起点状态表含 1523 个路径（453 个修改、2 个删除和 1068 个未跟踪），按逐项 SHA-256 快照区分存量。启动时已逐目标执行 check-migration.py --plan。全局检查在起点即报告 Apache 后审摘要过期，不能据此把本组标为完成。

## 独立调查和实施范围

三名独立 reviewer 先只接收范围和固定原版提交，从 Vue 入口、子组件、fork、控制器、底层系统行为及历史测试分别提取，再交换双方清单并反查 Native 起点。以下按交集和分歧明确实施方向。前审通过表示允许按给定边界实施，操作效果及截图须后审。

- review_shared 负责共用侧栏、服务表、项目编辑、运行、进程、环境与组操作。保留 Aside/Index.vue 最终按 typeFlag 的顺序。以 ServiceManager/base.vue 与 EXT/index.vue 为准，版本只读，路径打开目录，菜单仅 PATH、别名，空表显示本地化空态。不能因复用服务组件写入默认版本。检查项目全量编辑与快编备注的不同重启顺序，交互 sudo、后台拒绝、PID 文件和并发冷扫描。
- review_runtimes 负责 Bun、Deno、.NET、Erlang、Ruby、Perl、RoadRunner、Swoole CLI 的入口、来源和特例。核对 MacPorts 检测、独立项目预设、授权目录与附属下载。修复快编恢复环境的范围仅为 RoadRunner、Swoole CLI，普通解释器作为反例。原版 Ruby 检测误用 erl，保持已记录的修复。保留无法安全解释的旧数据及既有保护。
- review_special 负责 NodeJS、Go、Python、Java 含 Maven、Gradle、Rust、Flutter 和 Zig。Java 按 Java/Index.vue 使用项目、服务、版本、Maven 四页，SDKMAN 属于版本来源。Maven 默认 Local。Go 以 GoLang/gvm、shared/Gvm.ts 和 fork/module/GoLang 为准，区分 GVM 已装、可装及静态下载。核实创建流程、包命令、Rustup、Flutter SDK 与项目写入。以组件实际入口为准，保持独有顺序。

## 依赖、终态与回收

- REUSE 版本表、目录和别名控件。分类只通过语言入口选择，保护已有 PHP 两个入口。扫描为模块所有，冷校验按模块排队并在获取所有权后重新核对，保留取消与迟到结果丢弃。项目启动由模块运行时与进程监督器持有，真实退出或核实停止才能释放进程身份。后台启动不弹密码，不接受无关 PID。停止失败不得继续改动运行中配置。
- ADAPT 沿用下载器、原版目录与发布者 URL、缓存、归属凭据、删除确认和命令桥。下载由模块持有至成功、失败或取消，临时内容清理后允许重试，已提交内容独立刷新。归属、用户文件、软链接、授权目录、运行中进程和文件替换保护保持。GVM 终端由 Go 模块与 PTY 会话持有，用户明确触发后才启动，切页重挂只恢复，结束或取消后回收并刷新真实状态。禁止对开发者真实 shell、项目和服务执行安装或写入测试。
- 窗口按同尺寸、语言与主题比较。原版隔离复拍使用 tests/parity/original-renderer/language-runtime-probe.py，正常窗口使用 tests/ui/verify-language-runtime.py 与各项原有用例。1200×800 英文浅色下，原版服务卡片 x=294、y=78、宽 884、高 702，头 59，行高 53.2，列宽 140、自适应、140、100、120、100。800×600 与 1480×800 用于窄屏及宽屏复核。仅 macOS arm64 是本次主验环境，其他平台与实测缺口逐项记录。

## 独立清单和双向断言

本次 16 个目标共 175 项，含 7 项补审。表中的 shared 按实际使用者登记目标，其他消费者逐项核对。原版调查先于交换。各项保留初始 HEAD 和相关工作区内容摘要。独立审查正文中的 dirty.json、base/、*‑plan 等名称指启动时的本地核验副本，工作区的其他内容不随文档分发。

补查更正了两项初判。原版安装备注键同时使用模块、版本、规范化的可执行文件和安装目录。普通刷新与已确认删除可回退到首个有效版本。Homebrew 操作后的合并刷新保留选择与备注。Native 对暂时失联的明确选择只做当前视图回退，保留磁盘偏好。缺少删除授权时保留备注。见[补充核对](language-runtime/shared-supplement.md)。

| 工作包 | 复核人 | 行为数 |
| --- | --- | --- |
| [shared-1](language-runtime/shared-1-pre.md) | review_shared | 16 |
| [shared-2](language-runtime/shared-2-pre.md) | review_shared | 14 |
| [shared-3](language-runtime/shared-3-pre.md) | review_shared | 12 |
| [node](language-runtime/node-pre.md) | review_special | 26 |
| [golang](language-runtime/golang-pre.md) | review_special | 13 |
| [java](language-runtime/java-pre.md) | review_special | 12 |
| [gradle](language-runtime/gradle-pre.md) | review_special | 7 |
| [python](language-runtime/python-pre.md) | review_special | 6 |
| [rust](language-runtime/rust-pre.md) | review_special | 9 |
| [flutter](language-runtime/flutter-pre.md) | review_special | 15 |
| [zig](language-runtime/zig-pre.md) | review_special | 6 |
| [bun](language-runtime/bun-pre.md) | review_runtimes | 5 |
| [deno](language-runtime/deno-pre.md) | review_runtimes | 5 |
| [dotnet](language-runtime/dotnet-pre.md) | review_runtimes | 5 |
| [erlang](language-runtime/erlang-pre.md) | review_runtimes | 5 |
| [ruby](language-runtime/ruby-pre.md) | review_runtimes | 4 |
| [perl](language-runtime/perl-pre.md) | review_runtimes | 4 |
| [roadrunner](language-runtime/roadrunner-pre.md) | review_runtimes | 6 |
| [swoole-cli](language-runtime/swoole-cli-pre.md) | review_runtimes | 5 |

## 补充前审

首轮 175 项的起点保持不变。追加的两组分别在相关修正实施前从原版独立补查，合计 196 项。补查记录与首轮独立清单按 ID 合并。

- review_shared 查[原版选择面板](language-runtime/shared-files-original.md)与[消费者范围](language-runtime/shared-files-scope.md)，增加 20 项，见[第一组](language-runtime/shared-files-1-pre.md)、[第二组](language-runtime/shared-files-2-pre.md)、[第三组](language-runtime/shared-files-3-pre.md)、[第四组](language-runtime/shared-files-4-pre.md)。
- review_special 查[Flutter 普通项目命令](language-runtime/flutter-command-pre.md)。真实 SDK 上 dart 脚本误交 flutter，对照原版 PATH 和任务起点的别名生成，增加 flutter.bound-project-commands。授权范围只涉及绑定后两个可执行文件的解析，未改变命令或文件模式。
