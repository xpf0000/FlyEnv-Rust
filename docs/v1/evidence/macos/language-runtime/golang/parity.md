# Go 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## golang.bound-foreground-projects

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/LanguageProject/index.ts)

PARITY module.golang golang.bound-foreground-projects golang.bound-foreground-projects.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Go 实窗两个服务的响应分别报告 go1.26.2、go1.26.5，使用各自工作目录、环境文件和项目日志。

PARITY module.golang golang.bound-foreground-projects golang.bound-foreground-projects.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 停止后两个端口均释放，编译子进程随各自服务回收。GVM 的私有根不能替代另一份项目绑定。

## golang.runtime-entry

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/GoLang/Index.vue)

PARITY module.golang golang.runtime-entry golang.runtime-entry.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 从 Go 侧栏进入项目、服务、版本、新建和 GVM。项目菜单在公共编辑器后列出 GoLand，版本管理器的主页和静态包入口均指向 go.dev/dl/。

PARITY module.golang golang.runtime-entry golang.runtime-entry.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 切换 GVM 和新建不新增项目，托盘隐藏主窗口时只启停 Go 的登记，Gradle 未获得项目开关。

## golang.runtime-installations

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.golang golang.runtime-installations golang.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两份真实 Go 在项目窗口报告 go1.26.2 和 go1.26.5。服务页能设置环境，也能在底部横滚后访问备注与别名。

PARITY module.golang golang.runtime-installations golang.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺 gofmt 的目录不当作完整工具链。重复扫描两份安装时只重新执行已改动的 go，受管选择未因另一份安装而改变。

## LCR7

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/go/version.ts)

PARITY module.golang LCR7 LCR7.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d language_create 逐项验证 10 个模板，工具链目录仅在显式绑定时前置，脚手架的生成器路径取自 go env GOPATH。

PARITY module.golang LCR7 LCR7.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 系统分支不强塞工具链，受控命令中父进程代理与应用代理不同。GOPATH 查询失败不能将下一步误算作成功。

## golang.new-standard-project

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/go/version.ts)

PARITY module.golang golang.new-standard-project golang.new-standard-project.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 离线启动真实 go1.26.5 的 Standard 模板，在所选目录读回 go.mod 与原模板 main.go，模块和 go 版本字段可读。

PARITY module.golang golang.new-standard-project golang.new-standard-project.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有生成 go.sum、编译产物或额外的 my-module 子目录，项目管理记录保持空。终态之前不授予目录打开权限。

## golang.new-web-framework-projects

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/go/version.ts)

PARITY module.golang golang.new-web-framework-projects golang.new-web-framework-projects.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 比较原版模板步骤和受控终端实际调用，Gin、Echo、Fiber、Iris、GoFrame 的初始化及各自包名分别验证，Gin 的 /ping 内容有断言。

PARITY module.golang golang.new-web-framework-projects golang.new-web-framework-projects.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 命令与输出文件按模板分开，前置命令失败不会继续写入后续文件。框架依赖调用以隔离替身取证，未安装到用户项目。

## golang.new-generator-projects

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/go/version.ts)

PARITY module.golang golang.new-generator-projects golang.new-generator-projects.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Go-Zero、Buffalo、Hugo 与 Cobra 按对应安装命令和生成器执行，工具路径从隔离的 GOPATH 读取，命令参数保留目录边界。

PARITY module.golang golang.new-generator-projects golang.new-generator-projects.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 受控终端记录没有误用系统全局生成器。启动参数不合法和已有进行中的任务分别检查，不重放成功步骤。

## golang.scan-gvm-runtime

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/GoLang/gvm.ts)

PARITY module.golang golang.scan-gvm-runtime golang.scan-gvm-runtime.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d go_discovery_requires_companion_and_probes_with_the_runtime_environment 用含空格的私有 GVM 根核对 GOROOT，gos 下工具链能回报正确版本。

PARITY module.golang golang.scan-gvm-runtime golang.scan-gvm-runtime.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 同一轮普通目录不继承 GVM 专用 GOROOT，缺少伴随文件的候选不出现在有效表。重开后同一可执行文件不重复探测。

## golang.official-static-archives

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/GoLang/index.ts)

PARITY module.golang golang.official-static-archives golang.official-static-archives.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗安装 go1.26.2，复核 SHA256、go 与 gofmt，重开命中同一程序并完成移除。真实版本接口还经过官方包下载、重开及卸载。

PARITY module.golang golang.official-static-archives golang.official-static-archives.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未从目录选择有效版本时不发下载。旧受管凭据仅在身份匹配时可用，保留 Native 受管目录布局和来源校验。

## golang.package-sources

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/GoLang/index.ts)

PARITY module.golang golang.package-sources golang.package-sources.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 三尺寸版本页依次显示 Static、Homebrew、MacPorts，默认 Static。受控包查询另验。官网指向 go.dev/dl/，系统包与 GVM 自有来源各自请求。

PARITY module.golang golang.package-sources golang.package-sources.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 包过滤与系统管理器命令只请求目标范围。空 Port 列表不触发无关已装查询，Homebrew 失败不清空另一来源。

## golang.gvm-manager-bootstrap

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/GoLang/gvm/command.ts)

PARITY module.golang golang.gvm-manager-bootstrap golang.gvm-manager-bootstrap.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺 scripts/gvm 时进入安装页，取消、失败后重试、脚本就绪和重开均在含引号的临时根验证。

PARITY module.golang golang.gvm-manager-bootstrap golang.gvm-manager-bootstrap.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消不产生安装结果，失败留在当前入口。成功后重新探测版本，未在个人家目录创建或覆盖 GVM。

## golang.gvm-catalog

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/GoLang/gvm/setup.ts)

PARITY module.golang golang.gvm-catalog golang.gvm-catalog.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 原版 go-gvm 回归与 Rust 并行查询通过。每次 listall 和 list 各自加载一次脚本，合并远程稳定三段版本及当前项，实测官方平台清单。

PARITY module.golang golang.gvm-catalog golang.gvm-catalog.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 预发布标记和重复项按规则过滤，无效版本请求在打开终端前被拒绝。默认标记取自 GVM 的实际选择。

## golang.gvm-table

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/GoLang/gvm/index.vue)

PARITY module.golang golang.gvm-table golang.gvm-table.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗按名字查找两份稳定版本，在版本、安装、默认与操作列分别执行，重新查询后新的默认项可见。

PARITY module.golang golang.gvm-table golang.gvm-table.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 切换搜索不改变另一项的已装状态。相似名称未成为操作对象，重开页面选中 go1.26.2。

## golang.gvm-release-operations

[独立前审](../../../../reviews/language-runtime/golang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/GoLang/gvm/command.ts)

PARITY module.golang golang.gvm-release-operations golang.gvm-release-operations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在私有 GVM 根安装 go1.26.2 和 go1.26.5，依次设为默认。破坏默认 GOROOT 后可修复，选择并执行真实 go version 结果一致。

PARITY module.golang golang.gvm-release-operations golang.gvm-release-operations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 卸载默认的 go1.26.5 后只清除该项和对应默认文件，另一版本和相似目录里的独立标记仍在。

## golang.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/GoLang/Index.vue)

PARITY module.golang golang.project-file-bindings golang.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Go 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.golang golang.project-file-bindings golang.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Go 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
