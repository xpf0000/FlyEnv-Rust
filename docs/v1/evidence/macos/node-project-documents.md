# 项目登记文件的原生抽屉

macOS arm64，正常 App.tsx，后端 0267b0f。Project 列表中的日志按钮对每行开放，配置按钮只在有登记配置的行显示。宽窗与窄窗右侧抽屉均占窗口宽度的 75%。同一个 Node 模块持有活动项目、文件 key 和编辑草稿；共用 Configuration、LogView 分别渲染选定资源。[原版入口、历史与验收边界](../../reviews/node-project-files-scripts-pre.md)

| 实际操作 | 结果 |
| --- | --- |
| 1200×800 打开项目 A 配置，从 First 切到 Second，录入 active=1；取消放弃修改，再保存。 | 未保存切换确认被取消后仍编辑 Second，Rust 落盘只修改 A 的 second.ini，另一个项目中同名文件与 A 的 first.ini 保留原文。[配置抽屉](node-project-config.png) |
| 在存留的草稿之外改动文件，随后保存；打开项目外登记路径。 | 冲突在抽屉内显示，编辑器保留草稿。确认重新加载后出现真实磁盘的新内容。手填项目外路径没有原生选择授权时，抽屉显示拒绝原因，外部文件保留原字节。 |
| 打开项目日志并从 1200×800 切换到 860×640。 | 缺少 stdout 时呈 No Logs，清空按钮禁用。stderr 显示自己文件的内容。选择登记的 Audit 后，取消清空保留原文；确认后文件变为空，写入新行再刷新即可读到。项目 B 的同名日志与项目 A 的 stderr 保留原字节。[日志抽屉](node-project-log.png) |

复跑 `python3 tests/ui/verify-node-project-files.py --screenshots-dir /tmp/flyenv-project-file-proof`。测试先通过正常应用创建空的模块私有目录，再注入两条受管项目记录，实际读写使用模块标准配置和日志接口。额外运行 `node --experimental-transform-types tests/architecture/node-project-documents.mjs` 验证迟到列表、未保存取消、明确 revision 及关闭后重新选择。原生系统文件选择器的手动授权、非 macOS 平台和系统文件被拒的 OS 体验另验；Rust 层的路径与授权边界由项目文件后端回归覆盖。
