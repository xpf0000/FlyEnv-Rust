# Go 新建项目的原版调查

固定原版 `c39c72d` 的 Go 第四个标签加载 `GoLang/CreateProject.vue`。目录组件按名称搜索，按首字母折叠，每张卡有原项目主页。十个真实模板是 Go (Standard)、Gin、Echo、Fiber、Iris、GoFrame、Go-Zero、Buffalo、Hugo (Static)、Cobra (CLI)，均有 `latest` 一项。`d2e7e999` 引入 Go 和 Python 的创建流程，到固定版本无 Go 模板源码的后续历史变更。`go-gvm-test.ts` 覆盖 GVM 和标签约束，模板没有专项历史测试。

Unix 和 Windows 对话框均可选择目标文件夹、系统 Go 或一个实际安装的 Go，以及模板版本。首选安装列表第一项，已有表单选择同一会话复用。原版用代理和选定二进制目录更新 PTY 环境，在用户选定目录运行生成命令。运行中可取消，关闭界面后再次进入可挂接同一个终端，完成确认打开目标目录。项目运行登记由另一入口管理。Windows 使用 PowerShell，几个 Web 模板的原生命令文本含异常标点，需以源码和实际编译复核。

用 `git show` 读取并执行固定提交的 Standard 命令，在无网络、空格路径和隔离缓存中用实际 Go 1.24.5、1.26.5 分别生成 `module my-module` 和空 `main`，编译结果保留所选工具链标记且能执行。非空目录内无关 `notes.txt` 保留。两次碰撞复跑都观察到 `go mod init` 拒绝现有 `go.mod`，后续 `echo > main.go` 仍覆盖 `main.go`，整个命令返回成功。

```sh
python3 tests/parity/verify-original-go-template.py --original FLYENV --go GO_1245 GO_1265
```

Go 1.26.5 同时复跑 Gin、Echo、Fiber、Iris 和 GoFrame 的原 Unix 命令。无网络时依赖查询失败，后续 `printf` 仍生成文件并返回 0。五份文件的导入路径和路由字符串均失去引号，真实 `gofmt` 全部拒绝。这五个模板须分开验证依赖取得、实际生成源码、构建和对应 HTTP 路由，任何必要步骤失败应保留已有目标文件。Go-Zero、Buffalo、Hugo 和 Cobra 则需分别验证原版依赖的生成器、生成根目录和运行效果。

Standard 的接入验收要求通过普通窗口选目录和真实工具链，显示生成终态，使用实际生成源文件构建并执行，重复选择同一路径时保留已有文件并显示冲突。允许原目录已有无关文件。目录取消及非零退出时不得生成半成品。系统 Go 与显式安装的选择、确认后打开目录、重返界面、Windows/Linux 及另外九个模板分别验收。独立前审待审查代理恢复，当前为主代理调查和原版可复跑测试。
