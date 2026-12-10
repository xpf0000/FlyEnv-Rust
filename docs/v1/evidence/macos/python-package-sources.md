# Python 软件源在 macOS arm64 的实测

正式 Python 页面保留项目和已安装解释器入口，版本库通过公共 Homebrew、MacPorts 表加载。MacPorts 的每个解释器行附带原版同系列 pip 包。展示的绝对命令与后端提供的程序身份、提权模式及参数一致。

- 系统 Homebrew 和 MacPorts 均为真实只读查询，主窗口实际加载两个目录，MacPorts 含 python313。系统目录内容及安装标记保留，运行没有更新 ports 定义。[Homebrew](python-brew-versions.png) · [MacPorts](python-port-versions.png)
- 私有 fixture 通过正式版本库和真实 PTY 测试安装取消、确认安装、确认卸载、退出后刷新与前缀转义。实际收到 clean、install、uninstall --follow-dependents 的参数均同时包含 python313 与 py313-pip，每次成功后行按钮与隔离工具记录相符。另一条描述无关的包不会显示。
- `python3 tests/ui/verify-python-sources.py --screenshots-dir OUTPUT` 双模式退出 0。首轮开发应用在同步修改 Rust 后热重建，连接结束，复跑通过。包目录单元 9/9、MongoDB 旧客户端及 PTY 兼容回归、31 个公共 DTO 与 33 个模块方法的 wire 检查均退出 0。

系统写入、Linux 和 Windows 静态安装需另验。
