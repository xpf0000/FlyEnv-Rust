# module.rust独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### RST1

- RST1.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- RST1.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，Rustup 与普通版本页分别保留状态。

PARITY {"target":"module.rust","behavior":"RST1","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Rust/Index.vue","expected":"Rust 语言组 19，按项目、服务、版本、Rustup 排列。","scope":"Rust 正式入口的侧栏、初次页签及操作入口","forward":"RST1.mac.forward","reverse":"RST1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Rust/Module.tsx":"5b4a7700d44dd17494b1474e0ded5b38882dc8c06815e957c2cd5d68d2296e3e"}}

### rust.runtime-installations

- rust.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- rust.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.rust","behavior":"rust.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"Rust 正式入口的安装表的行身份和动作","forward":"rust.runtime-installations.mac.forward","reverse":"rust.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/modules/Rust/Module.tsx":"5b4a7700d44dd17494b1474e0ded5b38882dc8c06815e957c2cd5d68d2296e3e"}}

### RST2

- RST2.mac.forward 正向。自定义 CARGO_HOME 与 RUSTUP_HOME 独立，混合受管和外部路径，重开核已有版本和命令次数。
- RST2.mac.reverse 反向。错误输出不掩盖其他有效版本，不因 rustup 缺失清空静态工具链。

PARITY {"target":"module.rust","behavior":"RST2","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","CACHE","PROCESS","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Rust/index.ts","expected":"扫描受管、自定义和 RUSTUP_HOME/toolchains，空值回落 ~/.rustup，rustc --version 识别。","scope":"Rust 正式入口的Rust 工具链探测","forward":"RST2.mac.forward","reverse":"RST2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818"}}

### RST3

- RST3.mac.forward 正向。两个项目选择不同 Rust，实际进程和 IDE 目录各自核对。
- RST3.mac.reverse 反向。IDE 缺失或取消不变更项目、重绑或启动。

PARITY {"target":"module.rust","behavior":"RST3","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","PLATFORM","PROCESS","FILESYSTEM"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Rust/Index.vue","expected":"项目菜单提供 RustRover，编辑与启动使用所选项目目录和绑定工具链。","scope":"Rust 正式入口的RustRover 与项目运行","forward":"RST3.mac.forward","reverse":"RST3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1"}}

### RST4

- RST4.mac.forward 正向。不同架构回包、版本边界、缓存复用和卸载，核复制与实际 GET 的 URL 及 cargo 可执行。
- RST4.mac.reverse 反向。非本机架构、无脚本和解包失败须记录差异，不私自换源或发额外请求。

PARITY {"target":"module.rust","behavior":"RST4","platform":"macos","reviewer":"review_special","categories":["NETWORK","FILESYSTEM","CACHE","WORKFLOW","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Rust/index.ts","expected":"默认 Static，one-env 取原行 URL，tar.xz 展平，存在 install.sh 才执行目标安装，检查 bin/cargo。","scope":"Rust 正式入口的静态发行清单、缓存及目标文件","forward":"RST4.mac.forward","reverse":"RST4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/core/src/download/github_release.rs":"85ac954c8a134bfe7511779e1816a24997e34d02f82f36b229f8e88b73249087","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/modules/Rust/Module.tsx":"5b4a7700d44dd17494b1474e0ded5b38882dc8c06815e957c2cd5d68d2296e3e"}}

### rust.brew-package-source

- rust.brew-package-source.mac.forward 正向。选择、安装和移除 rust，操作对应来源刷新。
- rust.brew-package-source.mac.reverse 反向。不启用 Port、SDKMAN 或隐式安装 rustup。

PARITY {"target":"module.rust","behavior":"rust.brew-package-source","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Rust/index.ts","expected":"普通版本管理除 Static 仅 Homebrew rust，官网指向 Rust standalone installers。","scope":"Rust 正式入口的包管理器候选、动作与真实回收","forward":"rust.brew-package-source.mac.forward","reverse":"rust.brew-package-source.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Rust/Module.tsx":"5b4a7700d44dd17494b1474e0ded5b38882dc8c06815e957c2cd5d68d2296e3e"}}

### RST5

- RST5.mac.forward 正向。缺失、active/default、部分工具链失败和多 target，核已装优先、目录定位与目标复制。
- RST5.mac.reverse 反向。不将目标表错误当作版本表为空，点击复制不修改安装或默认。

PARITY {"target":"module.rust","behavior":"RST5","platform":"macos","reviewer":"review_special","categories":["UI","FILESYSTEM","PROCESS","CACHE","FAILURE","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Rust/rustup.vue","expected":"从 CARGO_HOME/bin/rustup 探测，同时读取静态表。toolchain list 和逐项 cargo version 映射已装和默认，target list 独立搜索。","scope":"Rust 正式入口的Rustup 版本和目标","forward":"RST5.mac.forward","reverse":"RST5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/modules/Rust/RustupPage.tsx":"a9fb184257ac9fb0cbfa96b19a75a20ac2b9c383a6a799510e8d27faabd09a16"}}

### rust.rustup-bootstrap

- rust.rustup-bootstrap.mac.forward 正向。以受控脚本核地址、代理、CARGO_HOME 和 RUSTUP_HOME、取消、结束及重挂。
- rust.rustup-bootstrap.mac.reverse 反向。打开页不自动运行安装器，失败无虚假安装，不写全局无关根。

PARITY {"target":"module.rust","behavior":"rust.rustup-bootstrap","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","LIFECYCLE","FAILURE","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Rust/setup.ts","expected":"无 rustup 时提供官方脚本安装，代理后运行交互终端，完成再查有无安装。","scope":"Rust 正式入口的Rustup 初装","forward":"rust.rustup-bootstrap.mac.forward","reverse":"rust.rustup-bootstrap.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Rust/RustupPage.tsx":"a9fb184257ac9fb0cbfa96b19a75a20ac2b9c383a6a799510e8d27faabd09a16"}}

### RST6

- RST6.mac.forward 正向。选定后让目录缓存过期，记录各类命令、代理、版本和目标变化、终端输入、刷新与确认次数。
- RST6.mac.reverse 反向。不额外 POST、重复扫已装或改另一工具链。目标身份变化拒绝误操作，失败和取消回收本任务。

PARITY {"target":"module.rust","behavior":"RST6","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Rust/setup.ts","expected":"rustup install 或 uninstall 版本，default 使用工具链名，target add 或 remove 目标，除 default 外含代理，结束与确认检查 Rustup。","scope":"Rust 正式入口的Rustup 命令及重查","forward":"RST6.mac.forward","reverse":"RST6.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/core/src/download/github_release.rs":"85ac954c8a134bfe7511779e1816a24997e34d02f82f36b229f8e88b73249087","crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Rust/RustupPage.tsx":"a9fb184257ac9fb0cbfa96b19a75a20ac2b9c383a6a799510e8d27faabd09a16"}}
