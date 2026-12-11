# Python 项目模板的原版调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `python.new-project-templates`，待独立前审。Python 的新建项目页复用 `Host/CreateProject/python`。`d2e7e999` 引入该流程；到固定版的模板与该提交对应。

原版目录登记 FastAPI、Django、Flask、Streamlit、Masonite、uv、Cookiecutter-Django、Wagtail、Sanic、Pynecone（Reflex）、Litestar、Mezzanine 和 PDM。每项有官网和 `latest` 一条。按关键词筛选并按字母分组。用户在对应 Unix 或 Windows 对话框选择目标目录与解释器。原版将目录或代理设进 PTY，沿用 shell 命令执行，运行中可以重新挂接终端或取消，完成后确认打开所选目录。项目列表的正式登记是另一项动作。

## 原命令实测

从固定提交读取 `version.ts` 的 Unix 命令。macOS arm64 用 Homebrew Python 3.12.12、3.14.6 分别创建新的私有 venv，在沙箱里禁止网络和目录外写入。轮子通过 PyPI 预取，测试阶段使用离线索引。两次均使用 Django 6.1.4 与 Flask 3.1.3，适配当前解释器的依赖由独立 venv 读取。复跑前分别在两版所属的临时 venv 用 `python -m pip download --only-binary=:all: --dest WHEELHOUSE 'Django==6.1.4' 'Flask==3.1.3'` 准备同一目录。

```sh
python3 tests/parity/verify-original-python-templates.py --original ../FlyEnv \
  --python /opt/homebrew/opt/python@3.12/bin/python3.12 \
           /opt/homebrew/opt/python@3.14/bin/python3.14 --wheels WHEELHOUSE
```

| 场景 | 两个实际解释器的结果 |
| --- | --- |
| Django 新建 | 带空格目录生成 `mysite/manage.py`，用实际选定解释器执行 `manage.py check` 通过。重复创建被 Django 拒绝，原设置文件逐字保留。 |
| Flask 同名目录 | 原版 `mkdir` 报目录已存在，后续 `cd` 与安装继续，最终返回 0。该命令仅安装 Flask，已存在的文件保持原字节，目录没有新增应用源文件。 |
| Streamlit 缺包 | 空离线目录使 pip 和启动失败。`echo` 仍生成含有两行原版内容的 `app.py`，命令返回非零。 |
| Django 缺包和原版终端结尾 | 直接执行原命令返回非零，目标无 `mysite`。从原版 `XTerm.ts` 提取默认结尾，用同一 Bash 复跑原命令分行和 `wait`，程序打印任务结束标记并返回 0，目标依旧无项目。Python 原版界面以默认 `reportExitCode=false` 调用此路径。 |

两版回归退出 0。Django 与 Flask 的官方轮子 SHA-256 分别为 `941282c664a01ab88c5d895c53ddcd30bb171df880a8f21cae526823ee6ce57b` 和 `f4bcbefc124291925f1a26446da31a5178f9483862233b23c0c96a20701f670c`。生成目录、环境和临时轮子在测试后清理。

正式迁移需按模板确认真实产物、依赖目标、部分生成、非零退出、碰撞和取消语义，确保界面以实际结果结束。FastAPI 等其他生成器、Streamlit 正常运行、Windows/Linux 对话框和正式 NSH 页面仍待实测。
