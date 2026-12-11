# Python 版本库后审

`python.package-sources` · reviewer `visual` · macOS arm64 首段 APPROVED。独立核查 8bc37ba，随后在独立检出运行正式 App.tsx。原版 c39c72d 的 VersionManager/port/setup.ts 在复制及执行两处将 python313 与 py313-pip 一同传入。Rust Python provider 选择解释器包族，在受信来源行派生数字后缀对应的 pip 包，复用公共包管理器目录、确认与 PTY。[生产证据与两幅系统来源图](../evidence/macos/python-package-sources.md)

- 独立执行 `python3 tests/ui/verify-python-sources.py --screenshots-dir OUTPUT` 退出 0。真实系统 Homebrew 和 MacPorts 以临时应用数据根只读展示。两张独立截图都能从 Python 版本页识别来源、包名、可用/已装版本与行操作，MacPorts 的本机索引时效警告同时可见。
- 在另一个私有前缀，从正常窗口取消一次安装后没有落地安装标记，随后确认安装与卸载。程序实收两次 clean、一次 install、一次 uninstall --follow-dependents，参数均包含 python313 和 py313-pip。每次 PTY 退出后的行操作与文件标记一致。
- 本次系统目录仅做只读查询。系统包真实写入、Linux Homebrew 与 Windows 静态安装仍待各自的平台验收。
