# Python 私有项目在 macOS arm64 的实测

原版来源和实际扫描见 [Python 前审](../../reviews/python-pre.md)。Python 与 Node 共用项目登记、冲突检测、配置和日志抽屉、前台进程组、启动组候选。项目解释器按完整路径绑定，安装表选择单独保存。Python 2 的项目入口提供 python 与 python2，Python 3 提供 python 与 python3。

| 操作 | 实机结果 |
| --- | --- |
| 扫描 | Homebrew 3.14.6 与 MacPorts 3.13.3 均与其可执行程序的版本一致。额外扫描自定义目录折叠文件别名，拒绝坏程序，重开恢复显式选择。 |
| 正常窗口 | Python 默认打开项目列表，Service 页显示真实解释器。从两个项目行启动后各自通过回环 HTTP 返回选定版本、实际 PID、目录和环境值。单独停止一个，另一个 PID 保留。退出码 17 可见，组启停重新启动两项，跨页仍响应 HTTP，退出后两个实际进程及监听均回收。[运行窗口](python-running.png) |
| 虚拟环境 | 两套真实解释器创建复制型 venv，各自的专属模块只在对应环境中可导入。项目路径含空格和单引号。命令与普通权限的 Python shebang 文件分别验证，父子 Python 返回相同的项目私有前缀。权限保持原值，单独停止与退出分别释放自己的启动材料。 |

与原版登录 shell 相比，应用内运行使用已经验证的绝对解释器并在私有运行目录提供别名。这保留所选虚拟环境，避免登录脚本改写 PATH 后选中其他解释器。当前复制型 venv 实测通过。由符号链接建立的 venv、更多 shebang 解析、项目终端、外部 PID、提权、用户 shell 的项目环境写入及 Windows/Linux 需另验。

- `FLYENV_TEST_PYTHONS=/opt/homebrew/bin/python3:/opt/local/bin/python3.13 cargo test --locked -p flyenv-application --test python -- --ignored --nocapture`。两个真实用例通过。
- `python3 tests/ui/verify-node-running.py --python /opt/homebrew/bin/python3 /opt/local/bin/python3.13 --screenshots-dir OUTPUT`。9 批原生窗口断言通过，HTTP 54389/54390，先后两个进程组实际退出。
- `python3 scripts/check-wire.py --self-test`。30 个公共 DTO/枚举、33 个模块方法及负例通过。运行时架构检查及 workspace Clippy 通过。
