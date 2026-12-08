# A0 原生界面基线

采集源码为 `679d43e76334b5a41e18682ae73b8e6fc83e3aa7` 的独立 Git 归档。AppKit 运行于 Apple Silicon、macOS 15.0.1。Native Shell 版本为 0.8.1，Rust stable 为 1.100.1。工具版本、三个锁文件的摘要和原版 FlyEnv 参考提交见[环境记录](evidence/A0/ui/environment.txt)。

## 可复跑的检查

从该提交运行 `git archive HEAD` 并解开到临时目录。在副本中设置全新 `FLYENV_POC_HOME`、独立 `CARGO_TARGET_DIR`、`RUSTUP_TOOLCHAIN=stable`、`CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_INCREMENTAL=0`、`CARGO_BUILD_JOBS=2`，按以下顺序执行。最后两项需要访问真实 FlyEnv 版本目录及 GitHub 的发布资产。Homebrew 测试仅读取版本。

| 执行命令 | 验证的行为 |
|---|---|
| `nsh check` | mixed 工程 Rust 扩展与 TSX 生成类型兼容 |
| `nsh test --target macos tests/Gate0.test.tsx` | AppKit 控件、原生桥回调、编辑器输入、动态主题 |
| `nsh test --target macos tests/ui/Appearance.test.tsx` | 共享开关、分段标签、语言、主题和颜色值 |
| `nsh test --target macos tests/ui/EditorCommands.test.tsx` | Tab 缩进、撤销/重做、搜索、全量替换及匹配数 |
| `nsh test --target macos crates/terminal/tests/terminal.test.tsx` | 真正的 PTY 键盘、Ctrl+C、隐藏/恢复、退出码和结束 |
| `python3 scripts/verify-workflow.py` | 空数据目录真实下载并安装 Nginx 1.28.0，修改及保存配置，语法检查，启动、监听随机回环端口、HTTP 200 和正文，访问日志、停止、Homebrew 版本、暗色/中文/强调色以及第二次进程启动 |
| `nsh test --target macos App.tsx < shell-baseline.steps` | 服务页、静态版本页、错误日志文件状态、未迁移的 Apache 入口、窄窗设置页。输入文件见[截图脚本](evidence/A0/ui/shell-baseline.steps) |

工作流在独立副本内生成截图。只保留由本次进程写出的图像和测试自建数据根中的小文件。服务状态和 PID 来自 PoC 的归属记录；真实 FlyEnv 在同一机器上的已有版本可以出现在扫描结果中。

## UI 兼容契约

[生产 testID 清单](evidence/A0/ui/test-ids.tsv)按源码行列出全部固定标识和动态构造式。[原导航条目清单](evidence/A0/ui/navigation.tsv)保存原始顺序、分类、两种语言标签、服务标志和支持平台。以下业务键必须在移动或提取组件后保持稳定。

| 交互 | 标识或可观察结果 |
|---|---|
| 路由与折叠 | `nav-<module id>`、`nav-settings`、`switch-<module id>`。导航注册表有 71 个内置模块、17 个分类，渲染时按平台筛选。窗口宽度小于 960 pt 时侧栏折叠到 45 pt，宽模式为 280 pt。 |
| Nginx 顶部标签 | `nginx-tabs`，依次为 `tab-service`、`tab-versions`、`tab-config`、`tab-errorLog`、`tab-accessLog`。配置子标签为 `tab-code`、`tab-common`。 |
| 选中二进制与启动 | `select-<suffix>`、`service-start-<suffix>`、`service-stop-<suffix>`。PoC 包的 suffix 是 `poc-<版本>`，其他来源是 URL 编码的二进制绝对路径。不可仅按版本号区分多个来源。 |
| 版本和终端 | `tab-static`、`tab-brew`、`package-<版本>`、`brew-version`、`brew-install`、`brew-uninstall`、`brew-shell`、`terminal-open`、`terminal-hide`、`terminal-end`、`terminal-surface`。打开已隐藏会话只恢复原会话；新建安装/卸载操作先取得确认。 |
| 配置、日志 | `nginx-config-editor`、`config-reload`、`config-find`、`config-save`、`config-check`、`nginx-access-log`、`nginx-error-log`。文件尚未生成时显示状态说明，有正文后出现原生 Editor。 |
| 主题、通知和窗口 | `settings-language`、`settings-theme`、`accent-<颜色键>`、`notice-close`、`window-drag-region`。macOS 查找替换使用 Cmd+Option+F；Cmd+H 由系统隐藏应用。 |

A1 中的模块定义可承接原版 `AppModules` 的 `typeFlag`、`moduleType`、`asideIndex`、`index`、`isService` 和平台过滤语义。Nginx 和 Redis 都具备侧栏服务开关，Tools 没有服务能力，仅提供导航入口。Shell 应读模块描述，Nginx 标签与配置草稿归 Nginx，窗口、路由、会话展示和外观归应用。显式组合根负责把模块钩子连接到启动和退出，避免为新模块编辑通用布局。AppKit 视觉复核沿用本基线的同一主题、窗口尺寸、页面、数据根阶段和 testID。

## 性能比较口径

重构前的 Release 原始样本按相同 Nginx 页面和操作分别记录在[同机服务页](../evidence/poc-service.csv)、[配置页](../evidence/poc-editor.csv)、[日志页](../evidence/poc-log-idle.csv)及[五轮页面切换](../evidence/poc-navigation.csv)。该版本切换至编辑器/服务页的中位数为 170.4/96.7 ms，计时包括系统辅助功能控件遍历。AppKit 测试耗时含编译或测试驱动开销，不能作为 Release 响应时间。本轮 A0 未重测 Windows/Linux、全平台无障碍、系统级剪贴板和真实 Homebrew 安装或卸载。

## 本次实测结果

七个命令均以 0 退出。第一次 AppKit 测试冷编译宿主耗时 11 分 15 秒；该时间独立于用例本身。四个原生套件、从空前缀启动的真实业务流程和随后复用同一前缀的新进程均通过。字体规则跳过和 macOS Tokens 通知警告仍可在日志中定位。[命令退出码](evidence/A0/ui/results.tsv) · [AppKit 探针](evidence/A0/ui/gate0.log) · [控件](evidence/A0/ui/appearance.log) · [编辑器](evidence/A0/ui/editor.log) · [PTY](evidence/A0/ui/terminal.log) · [完整 HTTP/磁盘/重启检查](evidence/A0/ui/workflow.log)

本次 AppKit 生产入口实拍包含[服务页](evidence/A0/ui/screens/a0-service.png)、[版本页](evidence/A0/ui/screens/a0-versions.png)、[错误日志](evidence/A0/ui/screens/a0-error-log.png)、[配置编辑器](evidence/A0/ui/screens/poc-config.png)、[有实际 HTTP 请求的访问日志](evidence/A0/ui/screens/poc-access-log.png)、[Homebrew 终端](evidence/A0/ui/screens/poc-homebrew.png)、[初次切换偏好](evidence/A0/ui/screens/poc-settings-zh.png)、[重启后偏好](evidence/A0/ui/screens/poc-relaunch-zh.png)、[未迁移的 Apache](evidence/A0/ui/screens/a0-placeholder.png)及[窄屏设置](evidence/A0/ui/screens/a0-narrow.png)。这些图来自独立临时副本中的新进程。

真实业务在本次临时前缀内生成了[已保存配置](evidence/A0/ui/sample/nginx.conf)、[访问日志](evidence/A0/ui/sample/access.log)、[安装收据](evidence/A0/ui/sample/installation.json)、[当前版本偏好](evidence/A0/ui/sample/nginx-preferences.json)和[外观偏好](evidence/A0/ui/sample/settings.json)。路径和临时端口是该次运行的具体观测值。AppKit 生产入口在预热后连续五次切换，驱动点击至目标控件可见/稳定的中位数为服务页 240 ms、配置页 226 ms。该方法可在 A6 重跑同一脚本比较。[五轮原始读数](evidence/A0/ui/shell.log)
