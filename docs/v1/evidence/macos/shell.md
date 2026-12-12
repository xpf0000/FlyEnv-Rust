# 壳层与模块切换（macOS arm64）

生产入口为 App.tsx，NSH 0.8.1 的 AppKit 驱动。原版对照固定于 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。原版源码、窗口历史回归与用户参考图的独立调查见 [shell-pre](../../reviews/shell-pre.md)，实施后独立审查见 [shell-post](../../reviews/shell-post.md)。

| 实际命令 | 结果 |
| --- | --- |
| `FLYENV_POC_HOME="$(mktemp -d)" nsh test tests/ui/ShellNavigation.test.tsx --target macos` | 2/2。无当前版本的 Nginx 首次打开 Version，切至 Error Log、打开 Settings 再返回时重查版本。退出取消保留窗口。侧栏手动展开/收起、959 强制收起、960/961 允许手动展开，Settings 和活动历史均可达。另在真实侧栏控件中独立启停另一行的测试 provider，原路由与其选中状态保持一致。 |
| `FLYENV_POC_HOME="$(mktemp -d)" nsh test tests/architecture/Registry.test.tsx --target macos` | 1/1。可见项排序、隐藏或移除当前项后的有效回退、隐藏但活跃的资源 owner、独立 Settings。 |
| `python3 tests/ui/verify-shell.py --screenshots-dir docs/v1/evidence/macos` | 1/1。临时数据目录的模块偏好选中本机 Nginx 1.27.5，以 nginx -v 核实真实二进制。首次为 Service；手动选 Error Log，再次进入模块、切换主题、语言和窗口尺寸后仍在 Error Log。无错误日志文件，服务停止。 |
| `nsh test tests/ui/Lifecycle.test.tsx --target macos` | 2/2。并发退出、取消保留服务、关闭失败重试。 |
| `nsh check`、`tsc --noEmit -p tsconfig.json`、`python3 scripts/check-architecture.py --runtime`、`python3 scripts/check-architecture.py --self-test` | 通过。 |

截图保留相同的 Error Log 状态。宽图为 1200×800 逻辑点、2400×1600 像素、英文浅色；窄图为 959×640 逻辑点、1918×1280 像素、简体中文深色。两图采用系统默认字体和内置导航，列表可见位置随当前选中的 Nginx 定位。顶部第 2、3 个按钮分别因缺 AppLog 和启动组而禁用。NSH 驱动报告 window-server capture blank，采用进程内 AppKit 绘制，未捕获系统窗口装饰。

- [宽窗截图](shell-wide.png)
- [窄窗截图](shell-narrow.png)
- [命令输出](shell.log)

完整 showItem 设置及其持久化、启动组、应用日志、Redis Version 页、系统关闭隐藏/重新显示、托盘、跨屏及 Windows/Linux 真机窗口仍由各自 owner 验证。原版同状态实际运行截图独立追踪。

补充 AppKit 探针在收起时 hover Nginx，看到条目提示。移至折叠按钮再缩窄到 959 后，旧条目提示与不可用展开提示都消失。测试驱动向拖动区发送 drag 前后宿主窗口原点相同；实际移动待桌面实测。以选择器模拟点击 Error Log 再发送 Right，未观察到当前项变为 Log；仍需使用有真实硬件键盘焦点的桌面补验。

2026-12-12，从签名 `eae1a62` 包经 LaunchServices 启动专属验证窗口。先确认该进程处于前台，且窗口顶部 24 点拖动区的实际命中归属该进程，再发送系统鼠标拖动。窗口服务返回的实际原点横移 40.0 点、纵移 28.0 点。第一次定向实测通过，随后与目录、Finder 和原生配置面板合跑再次退出 0。原版 `Native/TitleBar.vue` 用其标题区接收系统拖动。[包内复跑命令](release-preflight-eae1a62.md)

同一签名包实际用系统键盘 Right 从 Error Log 切到 Log，再用 Left 返回。发送前验证当前焦点位于前台私有窗口的错误日志标签，发送后独立核对对应标签的选择状态和焦点均转移。该项先定向运行，再与系统拖动和六项文件相关检查合跑，两次退出 0。[包内复跑命令](release-preflight-eae1a62.md)
