# macOS 帮助程序的系统授权提示

见[独立后审](../reviews/helper-macos-prompt-post.md)和[实测与限制](../evidence/macos/helper.md#macos-授权小程序)。当前仅验证嵌套小程序、普通权限执行和取消及错误分类。正式签名下的系统弹窗、真实服务替换及回滚都待隔离机核验。

原版 c39c72df，新版 a8715b64 及本轮开始时工作区。固定提交、独立前审和早期回归见[提示身份与结果](../reviews/helper-macos-prompt-pre.md)。此处补 HLP02 和 HLP03 的图形授权，手动终端和单独的证书操作不变。

## 实现前核对

| 原版观察 | 新版对应要求 |
| --- | --- |
| P1，AppHelper 负责检查、安装和就绪，设置入口健康时跳过授权 | 继续由 Rust 维护任务持有进程。用户同意后才调用系统提示，窗口关闭进度条不等于取消。应用退出回收进程组。站点显式登记单独保留起点的 120 秒上限 |
| P2，Sudo 的 FlyEnv.app 使用 FlyEnv Password Prompt、LSUIElement 和 FlyEnv 的 applet.icns，02efa6f5 专门恢复过此行为 | 用系统 AppleScript 小程序显示原名称和原版 build/Icon.icns。只替换这个提示所用图标。应用主图标不变 |
| P3，用户取消没有退出码，真正的安装错误显示安装器诊断，健康失败不报告成功 | 仅在小程序正常结束且未给出结果时按取消处理。无效参数返回错误。安装器先匹配首个格式有效的错误标记，再按原版七种代码区分原因。保留原始诊断，只有实际成功才继续验活和后续补写 |

## 技术与保护边界

起点的 osascript 保留了固定参数和管理员私有暂存，却丢失了提示程序的身份。原版会在用户临时目录中展开通用小程序，另写一个可被当前用户替换的命令文件，并尝试更新 sudo 时间戳。迁移保持现有固定操作和验签，避免通用命令文件、共享缓存和口令输入。授权由系统的 [AppleScript 标准命令](https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_cmds.html)负责，FlyEnv 不接收密码。

按 Apple 的[嵌套签名位置与顺序](https://developer.apple.com/library/archive/technotes/tn2206/_index.html)在构建时封装小程序，发行时先签嵌套代码再签宿主。名称和图标沿用原版，包标识绑定本项目。调试与生产分开，生产不得降级。小程序仅接受本地安装资源和数据根，固定引导脚本、作业定义和安装策略在构建时嵌入。图形授权结果沿用受监管进程的私有输出，避免在用户目录交换可改写命令、状态文件和原始诊断。
