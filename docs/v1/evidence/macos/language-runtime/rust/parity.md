# Rust 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## RST1

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Rust/Index.vue)

PARITY module.rust RST1 RST1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Rust 从侧栏进入项目、服务、版本和 Rustup。三种尺寸的中英文窗口和双工具链项目均从正式入口操作。

PARITY module.rust RST1 RST1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Rustup 独立于普通版本来源，进入 Rustup 不启动工具链操作。切回项目时保留原两个项目的身份与绑定。

## rust.runtime-installations

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.rust rust.runtime-installations rust.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在服务表选择两个不同目录的 rustc，实窗确认 PATH 指向第一个工具链根，运行 rustctest 别名读回同一版本。

PARITY module.rust rust.runtime-installations rust.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未识别的候选只显示为诊断行。修改其中一份后重新打开，仅这一份重新探测。相邻目录没有随同别名改变。

## RST2

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Rust/index.ts)

PARITY module.rust RST2 RST2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 受管目录、自定义目录与私有 RUSTUP_HOME 下的 toolchains 都进入探测。版本识别读取 rustc --version，检测工具链的默认标志另走 Rustup。

PARITY module.rust RST2 RST2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 空环境值不解析为当前目录。相同 release 的两个架构目录仍然独立，错误的二进制没有可绑定版本。

## RST3

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Rust/Index.vue)

PARITY module.rust RST3 RST3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗验证 RustRover 菜单及双编译器项目。各自目录执行 rustc --version，项目日志写入绑定版本。随后由 sleep 保持前台，两份 PID 分离。托盘与具名组另用受控监听项目。

PARITY module.rust RST3 RST3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 重启第一个不更换第二个 PID。服务退出后释放两个项目，没有将菜单执行目录改为程序所在目录。

## RST4

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Rust/index.ts)

PARITY module.rust RST4 RST4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实际 one-env 目录的 1.100.1 归档为 141285572 字节。安装后 rustc -vV 返回 x86_64-apple-darwin，与原行地址一致，验证 cargo 后卸载。

PARITY module.rust RST4 RST4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d arm64 宿主不擅自改写源地址的架构。没有 install.sh 的完整预编译包可直接发布。缺任一程序、cargo 不可执行、脚本为目录、链接或失败均不发布。未增加第二条来源探测。

## rust.brew-package-source

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Rust/index.ts)

PARITY module.rust rust.brew-package-source rust.brew-package-source.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 正式窗口从 Static 进入 Homebrew。受控 brew 调用日志包含 info rust，版本页提供原版独立安装包链接，Rustup 另页处理。

PARITY module.rust rust.brew-package-source rust.brew-package-source.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有为该页调用 search、install、uninstall 或 upgrade，未渲染 MacPorts 和 SDKMAN 的额外选项。

## RST5

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Rust/rustup.vue)

PARITY module.rust RST5 RST5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 私有 CARGO_HOME 确定 rustup，读取工具链、逐行 cargo 版本及默认值。实窗核对 stable、带架构的完整编号、过滤目标和已安装标志。

PARITY module.rust RST5 RST5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 静态列表与本地探测分别保留有效结果。主机架构 1.85.0 不存在时同编号 x86_64 和 stable 目录都保留，不能删错候选。

## rust.rustup-bootstrap

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Rust/setup.ts)

PARITY module.rust rust.rustup-bootstrap rust.rustup-bootstrap.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 空工具根中用受控命令记录脚本安装，代理为 127.0.0.1:3999。终端结束并确认后再次读取 Rustup，日志只有一次 bootstrap。

PARITY module.rust rust.rustup-bootstrap rust.rustup-bootstrap.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有主动操作时不创建管理器。取消不登记成功，确认时检查实际文件，非空工具根重开未再次执行引导。未运行会改动用户目录的安装器。

## RST6

[独立前审](../../../../reviews/language-runtime/rust-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Rust/setup.ts)

PARITY module.rust RST6 RST6.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 受控 Rustup 实窗按完整工具链名设置 1.84.0 默认，核对安装、卸载、目标增删与实际参数、代理、命令结束及确认后的状态。

PARITY module.rust RST6 RST6.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消和失败不会生成目标目录。default 不强加安装代理，其他命令按配置继承，非目标工具链保持原状，中英文重开后可再操作。

## rust.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Rust/Index.vue)

PARITY module.rust rust.project-file-bindings rust.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Rust 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.rust rust.project-file-bindings rust.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Rust 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
