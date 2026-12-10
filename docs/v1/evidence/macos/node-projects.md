# Node 项目登记的正常窗口

macOS arm64，正常 App.tsx。原版依托 Project.ts、ProjectEdit.vue、ProjectItem.ts 及 Nodejs/projects；适用边界见 [独立前审](../../reviews/node-projects-pre.md)。本段登记使用独立 id 和磁盘 revision。项目目录选择、启动服务、脚本、依赖与授权状态分别核实。

- 在私有根从空列表正常添加一个服务项目，默认命令模式及端口 3000。缺目录、缺命令、附加端口与主端口重复时均保留草稿。修正为 3001、3100、3200 后，直接检查磁盘上的三个整数。
- 用真实项目运行时选择器绑定 MacPorts 22.14.0，检查 binBin、binVersion、binPath 的实际值。通用 Node 偏好仍未选择。再添加两个非服务目录，新项目在前，第四个显示限额。按第二项备注搜索，编辑后取消，文件逐项保持。[1519×934 宽窗](node-projects-wide.png)
- 关闭后重开，将原服务项目编辑到一半，用独立写入者改同一登记。过期保存返回冲突，草稿保留，磁盘仍为外部修改。确认重新读取后看到外部值，再次修改保存只改变该项的备注。按搜索结果取消一次删除，再确认，稳定 id 指向的第二项移除，另外两项留下。逐字节核对四个私人目录中的 .flyenv、package.json、配置与日志。[860×640 窄窗](node-projects-narrow.png)
- 私有 projects.json 损坏时打开新窗口，列表操作不可用，应用保留原始坏文件；恢复原文件后点刷新，空列表与添加入口恢复。Native 系统目录面板、真实浏览器跳转和账号授权未作此处的实机断言。

初验命令 `python3 tests/ui/verify-node-projects.py --screenshots-dir /tmp/flyenv-node-projects-proof` 退出 0，完成两个正常进程的增删改、绑定、端口、保护文件及截图。随后补上合法端口的显式回环链接并实际点击展开，确认主/附加按钮均有正确地址；为避免干扰桌面，未打开系统浏览器。两轮增量运行均在链接验证之后遇同仓 Rust 热重建导致测试宿主离开。损坏/修复分支以两个独立正常进程复跑退出 0。安装表改经“Service”页签后，`python3 tests/ui/verify-node-installed.py --screenshots-dir /tmp/flyenv-node-installed-after-projects` 退出 0。TS 类型、架构和调度回归均通过。
