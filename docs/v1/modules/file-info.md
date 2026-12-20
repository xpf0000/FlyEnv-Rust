# 文件信息 · tool.FileInfo

**COMPLETE — 文件信息工具 macOS V1**。FI01–05 全部 VERIFIED，17/17 PASSED。独立前后审通过，无开放项。冻结宿主 f2bc66e44f8e，目标已关闭，停止。

macOS 15.0.1 arm64。原版干净的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，新版从 6beb34b62580daaabc7f3f4196b1e746e5edd054 到 ab818ab71fff1d1dbe00f8c78a6a29ae1e9a4ccf。工作树原有 Tools 目录、主题、词典及其他未提交改动保留，提交只含本工具增量。全局入口与收藏继续走现有 Tools，不重建浮动抽屉。

[清单](../migration/file-info.json) · [前审](../reviews/tools-file-info-pre.md) · [后审](../reviews/tools-file-info-post.md) · [macOS 复现及证据](../evidence/macos/file-info/README.md)

原版 /tools#FileInfo 的专属行为全部 NEW。CLOSED 沿用 Tools 已有目录、搜索、收藏偏好及冲突控制，依据 [Tools](tools.md) 和 [SSLMake](sslmake.md) 共享入口结果，本次对新 ID 单独走实机。没有待补的已有文件信息实现或 DELTA。版本安装、服务、项目、配置、日志、托盘、特权、写文件与跨启动恢复文件选择均无原版调用链。无自有文本编辑、IME、缓存或导入流程。Windows、Linux 未验。

- FI01–02 由 Tools 按注册提供 Development 菜单、卡片、标题和收藏。页面持有文件路径和系统面板状态。复用无过滤的 chooseProjectLaunchFile 和 droppedPath，取消不改结果。按钮沿用 hover、按下与焦点反馈，拖入高亮。选择首个文件，成功后同路径不刷新。失败允许同路径重试。
- FI03–04 从 Index.vue 的 watch → NodeFn → AppNodeFn.fs_stat / fs_getFileHash 到 tools.ext.fileStat、fileHashes。先取属性跟随符号链接，按原版 formatBytes 及系统时区转换。15da3b12 引入 IPC 流，608cd61a 增补两项 SHA-512。Rust 在宿主工作线程用 128 KiB 读块一次更新四种摘要，最终一次交付五值。共用同一读取失败则摘要全空，stat 独立保留。检查文件身份、大小与变更时间，非普通文件不启动流；缺失时清旧值并提示。原版失败可能抛错或混入上一文件值。只读可能更新访问时间。
- FI05 每个页面用代次隔离结果。每次 stat 成功由 Tools Inspector 分配 id，不持有等待 UI 的文件句柄；fileHashes 只认该 id。取消、离开、迟到属性走 cancelFileInfo，结束或 shutdown 清表，读者在块间检查取消。无锁跨文件 I/O。系统读取本身不能保证立即中断。结果展示保留选择区，实例滚底遵循减少动态效果，卸载清定时器。原版各自更新五项、每帧 60 px 滚动与全局选择器改为原生滚动。
