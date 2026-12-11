# Go 工具链和项目服务前审

固定原版 `c39c72d` 的 Go 入口归语言组，项目、已安装、版本库、新建项目和 Unix GVM 五个实际入口。项目运行来自共用 `LanguageProject`，由同一登记供侧栏、托盘和 MCP 使用。开始、停止和退出由真实 PID 与运行身份关联，不能用调用方 shell 的 PID 替代实际 HTTP 工作进程。

| 源码链路 | 应用行为 |
| --- | --- |
| `GoLang/index.ts`、`GoLang/gvm.ts` | Unix 以 gofmt 同目录的 `go` 执行版本查询，Windows 执行 `go.exe`。合并用户配置目录、PATH、包管理器和 GVM `gos` 下的真实安装。每个运行时保留精确版本、绝对二进制、来源和排序。GVM 探测给每个 Go 指定自身 GOROOT，避免默认版本的环境污染。 |
| `GoLang/gvm/`、`shared/Gvm.ts` | Unix 有官方版本列表、排序、默认选择、安装和卸载。将参数与名字验证后交给交互终端。默认版本也可明确卸载，上一轮缓存不得遮住已完成的安装。Windows 原版不展示 GVM。 |
| `LanguageProjects/ProjectItem.ts`、`fork/module/LanguageProject/index.ts` | 项目保存启动命令或脚本、选定解释器、工作目录、行内或文件环境、日志和配置引用。运行时独立保持这些输入。端口提示不能等同进程归属。退出及用户主动停止要回收受管实际进程。旧用户数据先用独立副本重放。 |
| `GoLang/CreateProject.vue`、`Host/CreateProject/go` | 创建入口可选择工具链、模板及目标目录，通过终端生成项目并打开目录。原有 GoLand、版本库、平台包操作和 GVM 应继续通过真实入口迁移。 |

`be278459` 修正版本探测 GOROOT，`7df2d9dd` 处理失效默认环境，`def3f4b1` 保留跨标签列表，`7cc549ea` 修复默认版本卸载，`f6bb14df` 限制官方版本。将 `885e2c2b` 删除之前的 `go-gvm-test.ts` 与固定源码放入隔离归档，用 Node 22 执行通过。测试直接断言目录归属与引号、官方版本过滤、排序、终端命令、标签可见性和刷新。

实际 Go 1.24.5 与 1.26.5 通过 `go run` 同时执行两个无外部依赖的 HTTP 项目。两个工作目录含空格，构建缓存、GOPATH、临时目录与合成环境变量各自独立。真实 Go 在指向不存在根的 GOROOT 下拒绝版本查询，显式固定每个发行的 GOROOT 后查询和 HTTP 均通过。PID 49646、49924 分别持有 50159、50160。停止第二个进程组后，第一个仍返回原版本、目录和变量，最终端口均释放。实际工具链只读取原安装的程序与标准库。

```sh
python3 tests/parity/verify-original-go.py --go GO_1245 GO_1265
```

首段产品接入项目与已安装表，共用现有语言项目监管和 A8.6 版本发现。运行的发行明确固定，不能因用户级残留设置自动切换工具链。GVM 写操作、静态发行、新建项目、实际终端、系统环境配置和其他平台另行验收。

## GVM 管理操作的原版基线

真实 GVM 1.0.22 的脚本在全新可写目录运行，禁止网络和目录外写入。仅重建安装器原本生成的绝对根定位脚本，未沿用用户的环境文件。使用校验过官方 SHA256 的 darwin-arm64 Go 1.26.2 与 1.26.5 缓存归档，两次真实 `gvm install … -B` 均成功。两次 `gvm use … --default` 各经过独立 shell 的 `gvm list` 默认标志和真实 `go version` 核对。卸载 1.26.5，按固定原版尾部动作清除该环境的默认记录，保留已安装的 1.26.2。发现 GVM 初始化脚本本身会创建目录并加载默认环境，因此正常应用的安装扫描不能靠 source 该脚本。[Go 官方归档及校验值](https://go.dev/dl/)

```sh
python3 tests/parity/verify-original-gvm.py --gvm GVM_1_0_22_ROOT
```
