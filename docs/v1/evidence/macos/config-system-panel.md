# macOS 配置系统面板交互复测

2026-12-12，从已解包的 macOS arm64 `1044e6e` 通过 LaunchServices 启动独立测试实例。点击配置工具栏并操作真实 AppKit Open 和 Save 面板的 Cancel。Open 取消后仍是干净草稿，Save 取消后仍有未保存的修改，受管文件两次均逐字一致。定位操作打开 Finder，在含唯一夹具标记的窗口中确认选中的 `nginx.conf`，随后只关闭该新窗口。完整流程退出 0。[包内复跑命令与结果](release-preflight-1044e6e.md)

首次正向另存使用原生 Go to Folder 打开夹具目标，保存并等应用完成操作后，磁盘实际生成 `nginx-custom.conf.conf`，预期文件名断言失败。固定原版的 `Conf/setup.ts` 把建议路径和模块扩展过滤交给系统，原版共享建议名为 `apache-custom.conf`。当前实现按模块文档名派生建议名。`eae1a62` 把此 macOS AppKit 字段改为只传 stem，让同一系统过滤器补扩展。Linux 和 Windows 继续提交完整建议名。正向导入、覆盖与隐藏文件继续验收。[固定原版前审](../../reviews/conf-tools-pre.md)

在同日签名的 `eae1a62` 应用复跑实际 Save 面板，通过建议名写出 `nginx-custom.conf` 并逐字节核对草稿、受管文件及显式保存结果。完整包内测试退出 0。[修复包和复跑命令](release-preflight-eae1a62.md)

随后在同一包中以另一份隔离目录执行两次原生覆盖提示。点 Cancel 后回到保存面板，再取消该面板，既有目标字节保持一致。重试并点 Replace 后既有目标变为草稿字节，受管配置及其修改状态保持到显式保存。两次实际测试退出 0，完整 Nginx 流程的回环端口为 52044。正向导入、隐藏文件及新建目录继续验收。[完整包内流程](release-preflight-eae1a62.md)

追加复跑在同一签名应用中从真实 Open 面板输入夹具配置的绝对路径。核对面板目录、精确文件名和可用的 Open，再确认打开。应用标记草稿已修改，原受管文件字节保持。点应用 Save 后磁盘与导入文件逐字一致，导入源内容保持。独立运行退出 0。隐藏文件和新建目录继续验收。[完整包内流程](release-preflight-eae1a62.md)

再从同一应用展开系统 Save 面板，点击 New Folder，输入专用的新目录名并确认 Create。先从文件系统确认该目录由面板创建，再选中它写出 `nginx-custom.conf` 并核对字节。受管配置在显式保存前仍逐字一致。独立运行退出 0，实际 Nginx 使用回环端口 52644。默认显示隐藏文件继续验收。[完整包内流程](release-preflight-eae1a62.md)

隐藏文件探针在同一包先成功导入普通的 `FlyEnv-Input.conf`，再向同一个原生 Open 面板提交同目录的 `.FlyEnv-Input.conf` 绝对路径。面板无法确认该隐藏条目，探针退出 1。固定原版 `Conf/setup.ts::loadCustom` 显式请求 `showHiddenFiles`，当前 NSH 0.8.1 的 `OpenDialog` 缺少该设置。保留失败记录及普通导入回归，默认显示隐藏文件仍待解决。

核对 NSH 稳定版 v0.9.0，`OpenDialog` 仍没有隐藏文件选项，macOS 面板实现也没有传递该属性。此项继续跟踪，当前运行时锁文件保持 0.8.1。[v0.9.0 对话框契约](https://raw.githubusercontent.com/longbridge/nsh/v0.9.0/crates/nsh-core/src/file_dialog.rs) · [v0.9.0 AppKit 实现](https://raw.githubusercontent.com/longbridge/nsh/v0.9.0/crates/nsh-platform-macos/src/file_requests.rs)

2026-12-11，macOS arm64，Darwin 24.0.0。系统桌面当时处于锁定状态，有辅助功能授权的测试进程只能观察到面板等待状态。

## 权限和窗口观测

以下只读预检退出 0，`AXIsProcessTrusted()`、`CGPreflightPostEventAccess()` 和 `CGPreflightListenEventAccess()` 均为 `true`。控制台登录状态为 1，`CGSSessionScreenIsLocked` 为 1。

```sh
swift -e 'import ApplicationServices; import CoreGraphics; print(AXIsProcessTrusted(), CGPreflightPostEventAccess(), CGPreflightListenEventAccess()); let s = CGSessionCopyCurrentDictionary() as? [String:Any]; print(s?["CGSSessionScreenIsLocked"] ?? false)'
```

在仓库根两次临时创建 `nsh/test` 测试，各以新的 `FLYENV_POC_HOME` 运行 `nsh test <临时测试入口> --target macos`。每次打开真实 `./App.tsx`，点 `tab-config`，待 `config-import` 或 `config-export` 可用后点击。仅以 `ps` 取得本次 `nsh test` 的子进程，按测试宿主 PID 用 `AXUIElementCreateApplication` 查询 `AXWindows`、`AXSheets` 并统计子节点角色。仅识别系统操作按钮的固定标题；没有读取个人目录、其他应用窗口标题或屏幕截图。

| 本次动作 | AppKit 入口结果 | 本次宿主的 AX 观测 |
| --- | --- | --- |
| `config-import` | 测试期间进入等待，文件工具被禁用。入口探测 1/1，退出 0 | `nsh-app-flyenv-native-macos-host` PID 25756。`AXSheets=0`；仅返回应用和菜单角色，未发现 Open、Cancel 或对应中文按钮。 |
| `config-export` | 测试期间进入等待，文件工具被禁用。入口探测 1/1，退出 0 | 同一宿主程序的新进程 PID 25801。`AXSheets=0`；同样仅能访问应用和菜单角色，未发现 Save、Cancel 或对应中文按钮。 |

两次测试使用独立临时文件和数据根，进程结束后清理。未发送全局键盘或鼠标事件，未改变锁屏状态、隐私授权或系统设置。锁屏状态下无法确认 Finder 的独立测试窗口，因此未激活 Finder。以上两个退出 0 仅覆盖进入等待，关闭测试宿主也不能计作系统取消。

## 可交互桌面复测步骤

1. 在已解锁、可单独使用的 macOS 测试桌面建立临时目录，其中 `app/` 作 `FLYENV_POC_HOME`，`input.conf` 和已有 `output.conf` 在该受管根外。通过 `nsh run --target macos` 打开 Nginx 配置，记录受管 `app/nginx/common/conf/nginx.conf` 的内容。
2. 从“载入自定义”打开系统面板后点取消，核对草稿与磁盘。再次打开，选临时 `input.conf` 并确认，核对仅草稿改变；显式保存后独立读取受管文件。
3. 制造新的未保存草稿。点“另存自定义”后确认建议名 `nginx-custom.conf`，取消一次，再选临时根下尚不存在的目标，核对目标字节、原文件与脏状态。选择已有 `output.conf` 后分别拒绝和确认覆盖，核对两次字节变化。受管目标需由后端拒绝。
4. 从配置工具栏执行定位，在 Finder 核对所选 URL 的绝对路径为本次临时根内的 `nginx/common/conf/nginx.conf`，然后只关闭该临时目录所属窗口。
