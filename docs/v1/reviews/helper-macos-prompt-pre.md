# macOS 帮助程序图形授权提示独立补充前审

2026-12-28，审查人 `/root/pre`。范围为 `surface.helper` 的 HLP03.forward、HLP03.reverse 及和 HLP02、HLP04 交接的必要条件。参见 [原前审](helper-pre.md) 和 [安装资源前审](helper-macos-enrollment-pre.md)。状态开放，系统授权弹窗待实测。

先从无修改的 `../FlyEnv` master 固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 追踪正式调用，独立发送提示身份与结果清单，再比对 Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 及并行工作区。起点 `/tmp/flyhelper.start` 未列出本次抽查的 `crates/platform/src/elevation.rs`、`nsh.json` 和安装脚本。相关已有修改沿用原前审冻结记录。取证使用两仓库状态、HEAD、`git show`、`git log --all -S`、路径历史及只读对象摘要。原版内嵌包仅在内存中读取目录、元数据与脚本文本，未解包到磁盘或运行其中任何程序。

## 原版独立清单

### P1 用户进入和授权时机

`src/render/store/helper.ts` 第 31 至 99、134 至 196 行。业务不可用先显示安装确认，确认后开始常驻可关闭的安装中提示并发送 `APP-FlyEnv-Helper-Install`。关闭提示不会取消请求。`src/main/core/IPCHandler.ts` 第 579、850 至 870 行进入 `AppHelper.initHelper()`。`src/main/core/AppHelper.ts` 第 379 至 458、482 至 542 行由 main 持有同一图形安装，重复调用合并，和手动 PTY 互斥。每次安装先查已有实例，健康则无需授权，仍执行就绪回调并报告成功。确需安装才依次发 needInstall、installing，进入图形授权。`src/render/components/Setup/FlyEnvHelper/setup.ts` 中 macOS 设置行先健康检查、失败再开手动终端，不能让它多弹一次图形授权。

### P2 系统提示身份和资源

`AppHelper.ts` 第 130 至 142、225 至 236、350 至 375 和 505 至 510 行调用 `src/shared/Sudo.ts` 导出的 exec，固定 name 为 `FlyEnv`。开发资源为 `build/Icon.icns`，生产为应用 `Contents/Resources/icon.icns`，对应 `configs/electron-builder.ts` 第 81、91 行。`Sudo-Raw.js` 不是这条正式链。

`Sudo.ts` 第 102 至 177、325 至 351、394 至 474 行。先核临时目录和 USER，每次使用独立 UUID，临时应用目录为 `FlyEnv.app`。先准备 applet，替换图标，再设置 Info.plist，准备命令，从应用自身的 MacOS 目录启动 applet，等它退出后取结果并清理。

| 项目 | 实际值 |
| --- | --- |
| CFBundleName | 模板 `Password Prompt`，启动前改为 `FlyEnv Password Prompt` |
| 应用标识与展示 | `com.sudo-prompt`，LSUIElement 为真，模板未另设 CFBundleDisplayName |
| 可执行文件 | `applet`，Mach-O 含 x86_64、arm64 两个架构 |
| 图标 | CFBundleIconFile 为 `applet.icns`，由上述 FlyEnv 图标覆盖 |
| 来源 | `Sudo.ts` 第 25 至 26 行常量，ZIP 13 项，7818 字节，SHA-256 `728a0cbadd939d3cc1f5270153d271daa24120625b2caf950d35b2b45f5589de` |

模板属性和调用参数可以从仓库证实。系统在何处显示文件名、包名、图标、说明或按钮由实际系统渲染决定，不能由 plist 推定完整授权文案。应用只请求系统授权，不自绘密码输入框，不收集或持久化管理员口令。宿主、授权应用、系统常驻 Helper 是三种身份。

### P3 真实退出与错误回执

- 原版命令为固定安装引导，桌面 UID、GID、规范化数据根、资源路径按字面量传递，清空环境后设置固定 PATH。模板中的 `Contents/MacOS/sudo-prompt-script` 单独记录命令的 stdout、stderr、code，以免 AppleScript 改写换行、混淆错误流或重复弹出失败对话框。包装脚本自身总是返回 0。外层应用退出不代表安装成功。
- `macResult` 先读 code，仅此文件 ENOENT 走 `src/shared/SudoError.ts` 的 SudoCancelledError，默认文案为 `User did not grant permission.`，代码 `elevation_cancelled`。其他读取失败、图标错误或启动错误不能按取消吞掉。真实命令码 0 才返回两路输出，非零抛出带退出码和 stderr 的错误。成功路径等待临时目录清理，失败路径亦清理且保留原异常。原版成功后清理失败可能令本次调用失败，不能因此擅自重放安装。
- `AppHelper.ts` 第 94 至 142 行从错误文本剥离精确匹配的整条命令前缀，优先从真实 stderr 解析 `FLYENV_HELPER_INSTALL_ERROR` 的受支持标记，保留原始诊断。引导脚本字符串本身含多类标记，不能据此判断实际失败类型。`src/shared/WindowsHelperState.ts` 第 185 至 198 行也供 macOS 使用，失败回传 reason、msg 和可选 stderr，消息和诊断分别最多 4096 字符。
- 发布后继续核对版本、签名健康和授权账户，只有不可达才按 250 ms 至 2 s 退避等至 30 s。健康失败仍发 `installFaild`，拒绝发送 `checkSuccess`，不补写 Hosts。成功后原就绪回调和一次独立补写保持原归属。前端等待上限 300 s 不等于杀掉授权操作。`src/main/Application.ts` 第 787 至 825 行与 `src/render/util/GlobalIPCOn.ts` 第 90 至 125 行负责全局通知、去重及迟到结果。取消静默。签名、版本、ACL 拒绝和等待超时只给信息框，错误详情格式化后限 1024 字符。其他安装失败保留手动终端路径。

## 历史与回归边界

- `f1d882ea` 可追溯到早期授权名称。`96a8f0bf` 曾让 AppHelper 直接使用 osascript 并测试字面转义。`02efa6f5:docs/task/macos-helper-hardening-review.md` 第 11、12 节明确撤回第 8 节的改写，恢复原 Sudo applet、名称和图标，仅统一取消类型。`5d164f9b:docs/task/unix-helper-hardening-changes.md` 第 323 行再次确认。按固定版本的正式调用和断言核对，不以中间方案为验收基准。
- `885e2c2b` 删除旧测试，最后含图形场景的提交为 `043533fa41973ca81e9bb3863a99314fb637bbe3`。当时的 `scripts/macos-helper-installer-test.ts` 第 73 至 96、495 至 576 行在启动 applet 边界替换执行，检验实际 plist 名称、FlyEnv 名称和图标参数、双引号、反斜线、单引号、美元文本和换行，缺 code 取消，临时命令中伪 ACL 标记不应覆盖真实签名错误，发布后读取密钥 EACCES 不得报成功。它没有验证系统授权界面。
- 同一历史提交的 `scripts/helper-install-failure-test.ts` 第 27 至 30、85 至 99 行要求签名工具前置诊断和官方签名包指引可以分别取得，IPC 及状态通知保留 stderr，确定性拒绝不转终端，取消静默，普通失败只开一次终端。固定 HEAD 的同名 `scripts/macos-helper-installer-test.ts` 是后续安装脚本夹具，不能替代图形路径。

## Rust 差异与建议

1. **身份待补**。起点与 08:44 至 08:47 UTC 抽查时的 `crates/platform/src/elevation.rs` Git blob 前 12 位分别为 `93839cbb3669`、`80894310f238`，都由 `/usr/bin/osascript` 直接发起管理员请求，未见独立 FlyEnv 授权应用或注入原版图标。`nsh.json` 使用宿主 `com.flyenv.native.poc`，其图标为 `assets/flyenv.png`。只读解码比对，原 `build/Icon.icns` 的 ic09、ic14 两个 512×512 图片与新版 PNG 均有 192828 个 RGBA 像素不同，排除双方全透明像素后仍不相同。原图标 SHA-256 为 `6e21c1759177f5515e6dfe44f8a7a7de06aeb5126983b27ab8102897fa14a66a`。建议仅为授权提示复用原图标、应用名与 agent 展示方式。仅追加提示文字不足以证明系统请求方身份一致。
2. **保护保留**。原模板含从桌面可写的临时命令文件读取指令、尝试更新 sudo 时间戳及调整结果文件归属的实现。本仓库起点已采用固定、按参数传递的授权命令。应在固定可信的原生授权组件内保持提示身份，继续禁止前端提交任意命令、路径或可替换的提权脚本。保留 `crates/platform/src/install-helper.sh` 的正式应用与 Helper 独立验签、协议、调试摘要和 root 私有副本，保留 `command.rs` 的进程归属、输出边界及关闭回收。不额外引入共享 sudo 缓存写入。与原版临时中转方式不同的部分需明确记录。
3. **结果部分可复用**。工作区 `elevation.rs` 已分离 AppleScript 诊断包装，按 -128 识别取消，识别三类安装拒绝。`src/components/FlyEnvHelper/Controller.ts` 第 82 至 148 行已有取消静默、信息框、等待超时与迟到结果分流。`crates/platform/src/helper/maintenance.rs` 继续持有安装直至健康和回调。`crates/application/src/helper.rs` 的公共修复与原站点显式注册共享安装器，后者保留单独的 120 s 截止。不要把该截止加到公共授权，或把站点授权变更扩到手动 PTY。现有 AppleScript 替身测试及 `tests/ui/Helper.test.tsx` 只验证错误映射和视图分支。`tests/parity/verify-helper-macos-installer.py` 限制实际授权命令，不能据此认定名称和图标已实测。

后审先用隔离替身核图标、包属性、参数字面量、真实退出与信号、取消、诊断、互斥、超时迟到和清理。再在专用 macOS 环境按相同系统语言、主题和入口对照原版与新版系统提示，分开记录开发与签名包、Intel 与 Apple Silicon，检查请求方身份、图标、聚焦、取消后无终端、授权失败无第二次系统错误框及关闭后回收。不得留存用户名、口令或私密路径。

本次只读审查和编写文档，未运行构建、测试、ZIP 内任何程序、系统授权或安装，未读取系统配置或采集截图。
