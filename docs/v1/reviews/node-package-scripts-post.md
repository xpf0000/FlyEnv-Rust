# Node 项目 package.json 脚本独立后审

Reviewer visual。macOS arm64 的 `node.package-scripts` 正常入口、实际管理器与 PTY 已通过。工作包在独立的 native/node-package-scripts 树验证，基于已审查的登记项目与模块注册。对照固定原版脚本名顺序、点击命令复制、三种包管理器入口及显式命令的项目目录。[原版源码与实际分发](node-project-files-scripts-pre.md)

- 独立运行 `python3 tests/ui/verify-node-scripts.py --manager-bin <私有 pnpm 目录> --screenshots-dir /tmp/flyenv-independent-node-scripts`。通过真实正常窗口，从两个绑定不同 Node 的项目执行 npm、Yarn、pnpm；服务端实际读取 cwd、manager、runtime 与输出。一个脚本运行时离页，另一项目可以独立执行；重开原项目复用相同 PID，结束后再运行获得新 PID。非零退出保留退出码 7。改变 package.json 后旧命令被拒，恢复后能再运行。应用正常关闭后仍隐藏的脚本 PID 已退出。两个临时项目均未新建 node_modules。
- 独立复核 `cargo test --locked -p flyenv-application --test wire`，1/1 通过，实际路由返回已创建和已恢复的终端身份，并读取真实退出码。原生请求只包含项目 ID、管理器枚举、脚本名、来自当前清单的预期命令、终端大小和恢复模式；创建时依项目 ID 重读登记与清单，以独立 argv 传递脚本名。恢复现有会话继续读取已经启动的命令；新建命令须重新检查。
- 在另一个空白的私有项目与隔离用户/系统 npm 配置中，逐一运行三种实际管理器对普通名字、以连字符开头的名字及带空格的名字共九种组合，全部退出 0，脚本内观察到的 npm_lifecycle_event 与完整登记名一致。
- 新版使用 FlyEnv 自有 PTY 和明确项目绑定的运行时。系统外部终端、Windows/Linux、依赖安装/更新和全局包管理不属于这次通过范围。桌面真实剪贴板未在本次操作；已有命令文本复制入口和受控测试需分别计数。

追踪条目 `node.package-scripts`。本次独立审查人 visual。
