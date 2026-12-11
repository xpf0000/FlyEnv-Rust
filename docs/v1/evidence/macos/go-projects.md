# Go 项目真实运行

macOS arm64。原版 4.21.2 的历史 GVM 回归重新挂到固定源码并通过，两版真实 Go 的原版命令也各运行一个 HTTP 项目。新版从普通 App.tsx 的 Go 页操作。首次开窗发现遗留导航和新模块重复，移除旧占位后用同一脚本完整复跑。

1. 普通窗口从隔离 GVM 根发现两份发行，并显示 PATH 中 Homebrew 1.23.3 的首选标记。Go 1.24.5、1.26.5 均可在项目编辑器选择。夹具只读取实际安装的程序和标准库。
2. 两个项目从界面建档，分别保存各自版本、命令、端口和环境文件。应用环境与文件均含已失效的 GOROOT 和指向不存在版本的 GOTOOLCHAIN。两个真实的 `go run` 同时响应 HTTP，分别返回 1.24.5、1.26.5 及各自目录、环境。
3. `lsof` 核实两个真实监听分别是 PID 52885 和 53188，对应 51305 和 51306。两个工作进程均在其界面显示的受管启动命令进程组中。读取第一项目实际启动日志、停止第二项目后，第一项目仍由原 PID 响应。
4. 停止并重开，原登记与绑定完全一致。再次启动后第一项目仍返回 1.24.5。两端口均回收。

```sh
python3 tests/parity/verify-original-go.py --go GO_1245 GO_1265
cargo test --locked --offline -p flyenv-application --test golang
python3 tests/ui/verify-go-projects.py --go GO_1245 GO_1265 --screenshots-dir OUTPUT
python3 scripts/check-wire.py --write --self-test
python3 scripts/check-architecture.py --runtime
```

注册前，发现回归因 Go 无已安装 provider 返回失败。注册后通过有效预发行、缺 gofmt、无效版本输出、选择拒绝与重开。wire 通过 39 个 DTO/枚举和 88 个方法。AppKit 实测 13 段通过。软件源写入、独立后审、原版同数据截图、原版项目导入和非 macOS 平台待验。

[已安装](go-installed.png) · [两个同时运行的项目](go-projects-running.png) · [项目日志](go-project-log.png)
