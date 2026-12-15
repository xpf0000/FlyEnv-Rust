# 原版 Git 正常窗口

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。macOS arm64 的实际 Electron、Vue、Element Plus 和原版 Tailwind。英文浅色 1200×800 点，中文深色 900×800 点，窄窗折叠侧栏。诊断和目录选项使用私有可重复的 IPC 夹具，原版组件、共享样式与语言加载器未改。

| 状态 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| 初次 | [初次](original-git-en-initial.png) · [检查](original-git-en-checking.png) | [初次](original-git-zh-initial.png) · [检查](original-git-zh-checking.png) |
| 检测结果 | [四行](original-git-en-status.png) | [四行](original-git-zh-status.png) |
| 缺 Git | [管理器可用](original-git-en-missing.png) · [禁用](original-git-en-manager-unavailable.png) | [管理器可用](original-git-zh-missing.png) · [禁用](original-git-zh-manager-unavailable.png) |
| 安装终端 | [运行](original-git-en-terminal.png) · [结束](original-git-en-completed.png) | [运行](original-git-zh-terminal.png) · [结束](original-git-zh-completed.png) |

原版窗口测量、探测和命令回执已保留。系统只执行实际 Git、which 和 SSH 的只读检查以及隔离登录 shell 环境测试。终端安装命令由夹具记录。 [窗口与事件](renderer.log) · [诊断](check.log) · [登录环境](login-env.log) · [独立前审](../../../../reviews/git-pre.md)

```sh
python3 -B tests/parity/original-renderer/git-probe.py --runtime
python3 -B tests/parity/original-renderer/git-probe.py --screenshots-dir OUTPUT
```
