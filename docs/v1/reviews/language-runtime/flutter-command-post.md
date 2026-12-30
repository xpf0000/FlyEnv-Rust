# Flutter 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/flutter/parity.md)、[场景](../../evidence/macos/language-runtime/flutter/checks.md)及[前审](flutter-command-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## flutter.bound-project-commands

前审处置核可。核前审补项与 interpreters/src/lib.rs 的精确改动，仅去掉 dart 指向 flutter 的别名。受控 API 从错误的 flutter 回执变为两个独立命令按原参数回执。真实普通项目行使用 SDK 3.50.4，exec dart service.dart 回报 SDK 内 Dart、带空格 cwd、局部依赖和环境，重启及重开后释放原 PID 与端口。Python 3.14.6 单独通过。

[双命令实窗复测](../../evidence/macos/language-runtime/flutter/doctor.md)在同一绑定项目内先执行 `flutter --version --machine > flutter.json`，成功后再执行 `exec dart service.dart`。每轮先删除旧报告。首次、更新环境后重启、重开应用三次均核对 3.50.4 版号和框架修订，回环响应分别带 initial、updated、reopen 及所选 SDK 内的 Dart 路径、项目目录和私有依赖。切页未更换 PID，重启回收原进程，停止后端口释放。

service.direct flutter.mac.service.direct 从项目行启动，回读对应运行标记与进程。停机后再次进入并核实先前的 PID 不被复用作现行状态。

service.transition flutter.mac.service.transition 按公共 ProjectRuns 实测拒绝并发重复派发，停止失败不会开始新一轮，迟到状态不覆盖新状态，独立项目可继续。

service.consumers flutter.mac.service.consumers 隐藏主窗后选择对应托盘项，通过独立 Python 监听夹具查 cwd、环境、PID 和端口。命名组另查正常启动及失效成员，退出后无占用。

project.runtime flutter.mac.project.runtime 核绑定程序和项目目录的真实报告，另以分离的监听夹具验证启动组和托盘。二者没有合并为同一程序运行结果。

tasks.owner flutter.mac.tasks.owner 核所属模块的任务保留与会话回收，重入读取原任务。受控交错测试核同资源互斥，其他资源可单独完成。

terminal.session flutter.mac.terminal.session 复核 TerminalProviders 的双所有者、一个退出和另一个继续、同键复挂。项目的一次性系统终端另按 project_terminal 审查，未视作可复挂后台服务。

PARITY module.flutter flutter.bound-project-commands runtime_scan_review APPROVED e90e73ff4c74d2f34cbe38cad24aed89693d9efee17ba35de78d627ce5747abb

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `flutter.bound-project-commands`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

对照 `ServiceStart.ts` 的项目工作目录及命令环境，沿正式项目启动调用核对选中 SDK 父目录前置 PATH。`bound_flutter_projects_resolve_dart_separately_from_flutter` 通过，显式 dart 与 flutter 各自解析。旧环境标记及新增静态目录不能覆盖项目已绑定的命令。窗口核对共用 Flutter 组，采用既有命令证据核查运行结果，未另计一次 Flutter 实机运行。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`flutter.bound-project-commands` 仅因公共探针回执变化而重算摘要。复核 Flutter 和 Dart 的命令分派与项目环境。所选 SDK 的 bin 目录仍前置到项目 PATH，显式 dart 不改写为 flutter。沿用原 3.50.4 项目的工作目录和进程回读。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。保留原审查登记键和历史结论。

绑定的 Flutter 命令仍取当前登记和所选 SDK。查找或重读不会派发终端命令、改变工作目录或接管命令完成后的处理。

仅因共享文件探针回执变化而复核的记录为 `flutter.bound-project-commands`。原实现和双向观察均未变。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。
