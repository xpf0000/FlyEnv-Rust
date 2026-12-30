# Python 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## python.foreground-projects

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/Project.ts)

PARITY module.python python.foreground-projects python.foreground-projects.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 从项目添加进入，绑定带空格路径的 Python 3.12 和 3.14 私有 venv。首次启动、改环境重启及重开均返回所选解释器与仅该环境包含的模块。

PARITY module.python python.foreground-projects python.foreground-projects.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两个真实虚拟环境另在同一实例内并行检查，退出后项目启动器被回收。测试禁用用户 site 和外部 Python 路径，未依赖全局包。

## python.runtime-entry

[独立前审](../../../../reviews/language-runtime/python-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Python/Index.vue)

PARITY module.python python.runtime-entry python.runtime-entry.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Python 从项目进入服务、版本和新建。语言列表中英实窗检查 PyCharm 位于公共 IDE 项之后，托盘可启停该模块项目。

PARITY module.python python.runtime-entry python.runtime-entry.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 各语言返回后保持各自的搜索版本，清空 Python 不清另一页。Python 没有 Node 的 package 或 GVM 页签。

## python.runtime-installations

[独立前审](../../../../reviews/language-runtime/python-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.python python.runtime-installations python.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在 3.12 与 3.14 真实解释器上核对安装根和 --version。服务表版本文本、备注、环境与别名菜单随当前行，项目可以绑定独立 venv。

PARITY module.python python.runtime-installations python.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 跨进程重新扫描时未变更的候选没有再次执行。Python 专用 shim 仅暴露同一解释器的兄弟命令，换版本后不会残留旧目录命令。

## LCR6

[独立前审](../../../../reviews/language-runtime/python-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/python/version.ts)

PARITY module.python LCR6 LCR6.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 逐项比较 13 个模板，隔离终端验证 FastAPI、Flask、Streamlit、uv 等模板对应的程序与执行次序。指定解释器时前置该目录。

PARITY module.python LCR6 LCR6.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 系统选项保留原 PATH，工具不在路径上时返回可识别的失败。创建命令的代理不替换其他独立进程环境。

## python.installed-paths

[独立前审](../../../../reviews/language-runtime/python-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Python/index.ts)

PARITY module.python python.installed-paths python.installed-paths.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d python_layout 与实际安装根测试覆盖 framework、libexec/bin/python、bin/python3，多个别名时保留首个成功解释器并按实际版本排序。

PARITY module.python python.installed-paths python.installed-paths.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 前一个失败可选后续成功项。全部不可用时保留一项诊断，不将错误行设为可用安装。仅改一份解释器后另一份仍命中缓存。

## python.package-sources

[独立前审](../../../../reviews/language-runtime/python-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Python/index.ts)

PARITY module.python python.package-sources python.package-sources.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗展示真实 Homebrew 和 MacPorts 的 Python 行。仅 Port 可用的受控状态按选中版本记录 python数字与对应 py数字-pip 的安装和卸载参数。

PARITY module.python python.package-sources python.package-sources.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未匹配的伴随 pip 不单列为解释器。没有 Static 来源或对其他包的通用安装请求，受控装卸没有改变宿主包。

## python.new-project-templates

[独立前审](../../../../reviews/language-runtime/python-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/python/create.vue)

PARITY module.python python.new-project-templates python.new-project-templates.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 从新建页选择框架、目录和解释器，与站点入口共用运行时列表。language_create 验证模板命令使用本次绑定并由语言所有者管理终端。

PARITY module.python python.new-project-templates python.new-project-templates.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 切换语言保留各自搜索，取消无登记。测试通过受控命令逐项核对，真实 venv 的依赖解析另以服务运行验证。

## python.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Python/Index.vue)

PARITY module.python python.project-file-bindings python.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Python 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.python python.project-file-bindings python.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Python 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
