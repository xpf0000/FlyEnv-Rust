# Git macOS 迁移清单

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。入口从 Git/Module.ts、Index.vue、aside.vue、General.vue 和 setup.ts 到 fork/module/Git/index.ts、清理后的 EnvSync、已有 XTerm 与包管理器。旧 Windows 归档属于原版其他平台。

| 行为 | 据原版直接迁移的条件 |
| --- | --- |
| GT1 正常导航和检查页 | Other 组排序 21，Git 侧栏与 github.svg，一个固定 Git 顶部标签。General 卡头 Git Environment + 24 点刷新，checking/fetching 加载。四列 Item 160、Status 120、Command / Path 与 Result 自适应，状态 OK/Missing。Git 版本、命令路径、SSH、Git LFS 独立报告。原版标题和技术状态在两语言保持英文，安装页提示与按钮本地化。大窗口英浅、900 点折叠中文深，独立证据使用 1200 点与折叠 900 点。 |
| GT2 真命令和缓存 | 冷检查从原版 EnvSync.clean() 再用已验证环境探测 git --version，随后四行检查独立结果。Git Path 显示 which git 的实际 argv 与真实路径，SSH 优先 stdout、为空取 stderr 的 ssh -V，git-lfs 接受存在与缺失，保留命令诊断。宿主只执行已知四种探测，保留原版登录用户 shell 读取与刷新语义，使用现有 DiscoveryEnvironment 的目录识别和包管理器策略。同一代次的 Git 和四行检查共享一次快照；用隔离 HOME/ZDOTDIR 复验仅修改 .zprofile 即影响结果。记录退出状态、超时及代次。正常机器 /usr/bin/git 为 Apple Git 2.39.5，SSH 为 9.8p1，Git LFS 不在当前 PATH。缺失处单独给真实而可审查的提示。 |
| GT3 无 Git 安装入口 | 原版单页说明 Official、Homebrew、Macports，Git 文字链接到 git-scm.com。选择在离开页面和回页间保留，进程重启回归 Official。独立检测管理器可用性决定各按钮。macOS 官方选择尝试 brew install git，再由原版 xcode-select --install 打开系统官方工具提示，Homebrew 走 brew install git，MacPorts 走 sudo port install git。复用既有包管理器环境、PTY 生命周期、应用代理和明确的终端回执。缺开发工具时谨防把 /usr/bin/git shim 直接探测当成无需用户动作的系统选择器授权。实际软件安装交给管理器或系统组件提示。 |
| GT4 终态和退出 | 安装期间仍用同一 General 卡片的终端区，运行中取消、结束确认，切页解绑终端视图而保留后端会话，回页重挂。自然完成与确认使用新一代探测。取消回收实际操作，过期终态不再改写页面或清理下一次操作。诊断失败保留上一成功快照。实际 Homebrew/MacPorts 写在用户授权边界，测试使用隔离管理器及真实命令执行。 |
| GT5 公开消费者 | 原版 Git 模块不提供版本目录、配置或日志文件，也不是 Service 或 Tray。搜索引用无其他 Git 专属 IPC 消费者，Nodejs 等已有上游独立工具依赖继续走原侧链。原版 MCP 泛型目录列出 Git，实际版本查询为空，版本安装立即报告无候选。 |

已读 4f77db96 初始 Git 功能、13136d4a、56de2d9c 相关修订和现存 Windows Git Bash 回归路径。独立盲审核实了历史、版本空接口、环境回归和视觉边界。[前审](../reviews/git-pre.md) · [原版窗口](../evidence/macos/original/git/README.md)
