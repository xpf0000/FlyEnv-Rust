# SDKMAN 首次安装

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS。38783b11 首次接入，e3b76b06 加入 Gradle，4d6bb6e0 统一文案。sdkman.manager-bootstrap 的原版映射如下。

- Java、Maven、Gradle 进入 SDKMAN 时，main/utils/CheckBrew.ts 检查 ~/.sdkman/bin/sdkman-init.sh，渲染端依赖 envIndex 与 SdkmanHome。缺失时 VersionManager/sdkman/index.vue 的 p-5 容器保留模块头部，预格式两行，SDKMAN 链接 https://sdkman.io/，mt-5 主按钮。尊重新版 SDKMAN_DIR。浏览和刷新不安装软件。
- setup.ts 的 installSDKMAN 独立于候选变更。macOS 使用 brew install bash，成功后才按 brew --prefix 选择 bin/bash 运行 get.sdkman.io 发布的安装器。不自行编译或追加备选来源。复用现有用户确认、Homebrew 互斥和受管 PTY，确认前明示第三方脚本、安装 Bash 与个人 profile 可能被修改。检查空路径与失败退出，下载失败不报成功。真实系统安装不在本机执行。
- 任务存活期间禁刷新，所有使用页共享一个安装任务。离开页面仅解绑显示，回页恢复终端。取消停止并回收，原版不自动回滚前一步已完成的修改。退出后显示确认，确认销毁再重探管理器与目录。只有看到真实初始化文件并成功获取候选才能展示版本。失败保留诊断和重试。以受控 PATH、私有 HOME、临时命令文件实测成功、依赖失败、取消、无重复安装、跨页和重开。不得访问真实用户配置或跑真实脚本。

Application.ts:1019、IPCHandler.ts:1062 启动和确认触发真实探测。原版缺失页刷新不自行重新探测，保留新版显式刷新能识别外部安装的能力。初始化文件存在但 sdk list 失败时仍属已安装，不能重新邀请安装。启动完成只在用户确认后重查管理器和候选，普通安装或卸载版本才刷新软件安装表。318f9565 将命令串联，e3b76b06 使用 send(..., false)。首次安装与各版本任务共享写入互斥，确认前保留输出，关闭或取消后的旧响应不能覆盖新会话。

[隔离原版双语窗口、终端与确认后重探](../evidence/macos/original/sdkman-missing/README.md)
