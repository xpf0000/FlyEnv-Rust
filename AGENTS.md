# FlyEnv-Rust 开发入口

本仓库验证 Native Shell TSX + Rust 能否承载 FlyEnv 的桌面业务。Nginx 有实际的扫描、下载安装、服务控制、配置编辑和日志流程。侧栏还列出其他内置模块，点击它们会显示迁移状态。已实测的平台是 macOS arm64。首次接手从[开发手册](docs/DEVELOPMENT.md)按任务定位源码和测试；查历史决策、原版行为或运行证据时使用[文档索引](docs/README.md)。

## 开始改动

- 在仓库根运行 `git status --short --branch`，确认当前修改。工具安装、运行和打包命令见[项目 README](README.md)。使用新数据目录调试，例如在当前 shell 执行 `export FLYENV_POC_HOME="$(mktemp -d)"`，再启动应用。复测偏好持久化时，两次启动使用同一目录。
- 原版 FlyEnv 是业务和视觉参考。开发在本仓库进行；需要对照原实现时，从[功能映射](docs/FEATURE-MAPPING.md)定位相邻的 `../FlyEnv`。它是独立仓库，新检出可能没有这个目录。
- UI 使用 NSH 原生控件、signals、公共主题和中英文词典。文件、网络、进程、PTY 和持久化由 Rust 处理。修改 NSH API 或页面前可查仓库内的 [NSH 编程指南](.agents/skills/nsh/SKILL.md)和[设计指南](.agents/skills/nsh-design-guides/SKILL.md)。Rust 质量工具说明见 [ohmyrust](.agents/skills/ohmyrust/SKILL.md)。
- 修改可维护的源码。NSH 生成类型和 runner 工作区位于 `.nsh/`；依赖变更时检查根 `Cargo.lock` 和单独跟踪的 `.nsh/rust/Cargo.lock`。发行产物位于本地 `dist/`，新检出可按 README 重建。

## 交付改动

按[开发手册的验证表](docs/DEVELOPMENT.md#按改动选择验证)选择覆盖用户操作的检查。记录实际执行的命令、平台、结果和待验项。改变业务行为时更新对应 Gate 或功能映射；改变入口、测试前提或数据边界时同步更新开发手册。原始任务和历次验收可用来追溯决策，下一轮以用户当次要求为准。
