# Python 项目运行独立后审

核对基线 aa57b46 后主线 PythonModule、公共 LanguageProjects、OwnedService 和实际 AppContext 路由。macOS arm64 独立验证通过。覆盖有明确绑定的普通前台项目、双解释器选择、进程所有权和退出；Windows、系统终端、升权、外部 PID 文件、全局 PATH 和项目级 shell 初始化仍待各自验收。[原版调查](python-pre.md)

首轮真实缺陷出现在两个相同版本、独立 site-packages 的 CPython venv 中。临时项目各自选择自己的解释器，分别通过命令 python 和可执行文件的 env python3 shebang 启动。旧实现从模块数据目录中的符号链接启动解释器。两项目及其子 Python 均将 sys.prefix 解析到系统 MacPorts 3.13，两份 venv 私有模块都无法导入。进程 PID、cwd 和环境当时已正确。另核实原 PythonShim.ts 特别区分 Python 2。首轮产品则总是创建 python3 别名。

复测时，私有启动器通过 exec 将原参数交给经确认的绝对解释器，按项目绑定版本区分 Python 2/3 的别名。使用两份同版本的真实 MacPorts 3.13.3 环境，路径含单引号和空格，按原进程及其子进程的 sys.prefix、私有包回执、实际 PID、工作目录和项目环境逐项核对。两服务同时监听独立回环端口。停止 A 后，A 的端口关闭，B 保持相同 PID 并还能启动自己的子 Python。移去 A 的临时私有解释器，再次启动 A 返回失败；B 继续运行。应用 shutdown 后 B 的端口关闭，私有启动器目录从两项到一项再到零项。

随后独立重跑仓库的 python 集成用例，实际输入 MacPorts 3.13.3 和 Homebrew 3.14.6。普通扫描、两个真实安装的版本核对、两份 venv 的命令与无执行位 Python shebang 文件共 3/3；无执行位脚本在关停前仍保持原模式。独立双同版回环服务用例 1/1。运行入口均为 application.installed 或 python.scan，以及 python.ext.saveProject、projectStart、projectStop 和 application.shutdown。Python 2 别名按代码及原规则核对，本机未运行 Python 2。没有写系统解释器目录或 shell 配置。

共享 Node 回归使用 22.23.3 和 22.14.0。首轮与编译并行时，删除 app.js 后的启动短暂通过 100 ms 存活检查，未满足旧测试要求的同步返回错误。相同版本和参数复跑后 1/1，通过两个真实 HTTP 端口、身份和独立停止。通用运行层当前以进程组短时存活判断 Running；这里记录该时序限制。
