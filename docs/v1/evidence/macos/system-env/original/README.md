# SystemEnv 原版参照

在仓库根执行 `python3 tests/parity/original-renderer/tools-system-env-probe.py`。macOS arm64，FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Electron 隔离渲染，退出 0。800×800 中文深色收起、1200×800 英文浅色展开。两组各覆盖列表、点击首行笔形按钮、点击抽屉确认进入警告、另起页面点击 /etc/paths。DOM 度量见 [renderer.log](renderer.log)，依次为 class、x、y、宽、高和背景色。

真实 Tools/Index、SystenEnv/main、Index、edit、AsyncComponent 和 Monaco。保留 Tools renderer 的外层占位、ElConfigProvider 和语言装载，仅注册目标工具。适配 VueExtend 挂载、Base.ConfirmWarning 和 IPC 文件响应。路径和内容由脚本固定，无系统读写，不证明 Finder、完整侧栏、保存或生产 IPC。main 未转发 like 插槽，标题旁无星标。原版只读说明挤占空间，Monaco 自动布局产生 ResizeObserver 警告和纵向溢出。

首次构建依次因 VueExtend 引入语言服务、Windows 页引入 ArrayMoveItem 失败，隔离这两处后取得八图。为与实机标准路径一致，将四行样本换成六行，仅复拍 readonly 两图，合并保留其余六组度量。
