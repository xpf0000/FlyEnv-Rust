# module.golang独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### golang.runtime-entry

- golang.runtime-entry.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- golang.runtime-entry.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，版本官网只打开对应链接，GVM 不挤占新建位置。

PARITY {"target":"module.golang","behavior":"golang.runtime-entry","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/GoLang/Index.vue","expected":"Go 在语言组 19，按项目、服务、版本、新建、GVM 排列，版本页官网 go.dev/dl/，项目有 GoLand。","scope":"GoLang 正式入口的侧栏、初次页签及操作入口","forward":"golang.runtime-entry.mac.forward","reverse":"golang.runtime-entry.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b"}}

### golang.runtime-installations

- golang.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- golang.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.golang","behavior":"golang.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"GoLang 正式入口的安装表的行身份和动作","forward":"golang.runtime-installations.mac.forward","reverse":"golang.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896"}}

### LCR7

- LCR7.mac.forward 正向。逐项核十组命令、源码引号、环境和工作目录。
- LCR7.mac.reverse 反向。前一步失败不启动依赖步骤，不覆写既有业务文件。

PARITY {"target":"module.golang","behavior":"LCR7","platform":"macos","reviewer":"review_special","categories":["PROCESS","FILESYSTEM","DEPENDENCY","NETWORK","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/go/version.ts","expected":"Go 模板按版本文件执行，指定工具链才前置 PATH，生成器读取 go env GOPATH。","scope":"GoLang 正式入口的Go 脚手架命令","forward":"LCR7.mac.forward","reverse":"LCR7.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}

### golang.new-standard-project

- golang.new-standard-project.mac.forward 正向。私有空目录实际读取 go.mod 与 main.go，核工作目录、选择的 go 和退出码。
- golang.new-standard-project.mac.reverse 反向。空格路径不拆分，目标已有文件或链接不覆盖，不自动注册项目。

PARITY {"target":"module.golang","behavior":"golang.new-standard-project","platform":"macos","reviewer":"review_special","categories":["PROCESS","FILESYSTEM","WORKFLOW","LIFECYCLE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/go/version.ts","expected":"Go 标准模板在所选目录初始化模块并写 main.go，完成确认可打开所选目录。","scope":"GoLang 正式入口的标准模板","forward":"golang.new-standard-project.mac.forward","reverse":"golang.new-standard-project.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}

### golang.new-web-framework-projects

- golang.new-web-framework-projects.mac.forward 正向。逐项录制依赖参数和落盘内容，核使用选定 go。
- golang.new-web-framework-projects.mac.reverse 反向。失败只阻断依赖步骤，不额外构建、启动服务或注册。

PARITY {"target":"module.golang","behavior":"golang.new-web-framework-projects","platform":"macos","reviewer":"review_special","categories":["PROCESS","FILESYSTEM","DEPENDENCY","NETWORK","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/go/version.ts","expected":"Gin、Echo、Fiber、Iris、GoFrame 各自初始化和拉取对应模块，按模板生成内容。","scope":"GoLang 正式入口的Web 框架模板","forward":"golang.new-web-framework-projects.mac.forward","reverse":"golang.new-web-framework-projects.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}

### golang.new-generator-projects

- golang.new-generator-projects.mac.forward 正向。隔离逐项核安装、工具路径、名称和 Cobra 模块初始化次序。
- golang.new-generator-projects.mac.reverse 反向。错误 GOPATH 或取消不会调用另一生成器，不出目标目录。

PARITY {"target":"module.golang","behavior":"golang.new-generator-projects","platform":"macos","reviewer":"review_special","categories":["PROCESS","FILESYSTEM","DEPENDENCY","NETWORK","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/go/version.ts","expected":"Go-Zero、Buffalo、Hugo、Cobra 安装对应生成器，使用 GOPATH 下工具生成约定目标。","scope":"GoLang 正式入口的生成器模板","forward":"golang.new-generator-projects.mac.forward","reverse":"golang.new-generator-projects.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}

### golang.scan-gvm-runtime

- golang.scan-gvm-runtime.mac.forward 正向。自定义根含空格、单引号，实录管理和非管理 gofmt 同目录 go 的 version 环境及缓存。
- golang.scan-gvm-runtime.mac.reverse 反向。失效活动 GOROOT 不污染其他工具链，不修改当前环境或写默认文件。

PARITY {"target":"module.golang","behavior":"golang.scan-gvm-runtime","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","PROCESS","CACHE","CONFIG","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/GoLang/gvm.ts","expected":"GVM_ROOT 去首尾空白，为空回落 ~/.gvm，gos 各子目录纳入扫描，仅其下版本命令临时设 GOROOT。","scope":"GoLang 正式入口的GVM 与非 GVM 扫描","forward":"golang.scan-gvm-runtime.mac.forward","reverse":"golang.scan-gvm-runtime.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/modules/Go/Gvm.tsx":"c34b4b76a1039a27214c3e0bbf2a084e82cb0634b5a191f25b70b366b181fcdf"}}

### golang.official-static-archives

- golang.official-static-archives.mac.forward 正向。含 1.28rc1 与稳定版，核目录请求、有效与坏缓存命中、安装后 go version、刷新、指定版本卸载。
- golang.official-static-archives.mac.reverse 反向。不把 GVM 三段过滤带入 Static，不附加 go.dev JSON、摘要或统计请求，不改其他目录。

PARITY {"target":"module.golang","behavior":"golang.official-static-archives","platform":"macos","reviewer":"review_special","categories":["NETWORK","FILESYSTEM","CACHE","WORKFLOW","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/GoLang/index.ts","expected":"POST one-env 传 golang、mac、目标架构，缓存一小时。复制和下载对应 row.url，static-go-V/bin/go，坏缓存回退。","scope":"GoLang 正式入口的静态发行清单、缓存及目标文件","forward":"golang.official-static-archives.mac.forward","reverse":"golang.official-static-archives.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/core/src/download/github_release.rs":"85ac954c8a134bfe7511779e1816a24997e34d02f82f36b229f8e88b73249087","crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9"}}

### golang.package-sources

- golang.package-sources.mac.forward 正向。切两源，核实际命令、确认/取消、已装和来源刷新。
- golang.package-sources.mac.reverse 反向。不出现其他 go 前缀包、SDKMAN 或自动安装，取消后 PID 释放。

PARITY {"target":"module.golang","behavior":"golang.package-sources","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/GoLang/index.ts","expected":"版本页默认 Static，另有 Homebrew 与 MacPorts 的 go 精确匹配，官网 go.dev/dl/。","scope":"GoLang 正式入口的包管理器候选、动作与真实回收","forward":"golang.package-sources.mac.forward","reverse":"golang.package-sources.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93"}}

### golang.gvm-manager-bootstrap

- golang.gvm-manager-bootstrap.mac.forward 正向。空私有根验证缺失态，执行受控安装、终态后检查探测与列表，真实和模拟分开。
- golang.gvm-manager-bootstrap.mac.reverse 反向。浏览不触发安装，取消或失败无虚假已装，不使用用户真实根。

PARITY {"target":"module.golang","behavior":"golang.gvm-manager-bootstrap","platform":"macos","reviewer":"review_special","categories":["UI","NETWORK","PROCESS","FILESYSTEM","LIFECYCLE","PERMISSION","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/GoLang/gvm/command.ts","expected":"scripts/gvm 缺失时提供 moovweb/gvm 官方安装，显式操作才启动交互终端。","scope":"GoLang 正式入口的GVM 独立页和该任务拥有的终端","forward":"golang.gvm-manager-bootstrap.mac.forward","reverse":"golang.gvm-manager-bootstrap.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Go/Gvm.tsx":"c34b4b76a1039a27214c3e0bbf2a084e82cb0634b5a191f25b70b366b181fcdf"}}

### golang.gvm-catalog

- golang.gvm-catalog.mac.forward 正向。自定义根，混合异常、已装未上架和默认项，设延时对照两命令重叠；切页、确认与手动刷新核次数。
- golang.gvm-catalog.mac.reverse 反向。不直访 go.dev，不额外枚举缓存包，不把已装提前，不收 rc、beta、go1.2、非官方名字。

PARITY {"target":"module.golang","behavior":"golang.gvm-catalog","platform":"macos","reviewer":"review_special","categories":["PROCESS","CACHE","PERFORMANCE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/GoLang/gvm/setup.ts","expected":"首次需要时 source 后并行 gvm listall 与 list，合并官方三段版本、去重、数值倒序、识别 => 默认。","scope":"GoLang 正式入口的GVM 独立页和该任务拥有的终端","forward":"golang.gvm-catalog.mac.forward","reverse":"golang.gvm-catalog.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Go/Gvm.tsx":"c34b4b76a1039a27214c3e0bbf2a084e82cb0634b5a191f25b70b366b181fcdf"}}

### golang.gvm-table

- golang.gvm-table.mac.forward 正向。大量候选首屏到末行、筛选和清空，核滚动边界、热区与已装按钮。
- golang.gvm-table.mac.reverse 反向。不按全量创建行，过滤不触发下载或重查。

PARITY {"target":"module.golang","behavior":"golang.gvm-table","platform":"macos","reviewer":"review_special","categories":["UI","PERFORMANCE","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/GoLang/gvm/index.vue","expected":"版本、安装、默认、操作列，支持版本和名字过滤并使用 59 像素虚拟行。","scope":"GoLang 正式入口的GVM 独立页和该任务拥有的终端","forward":"golang.gvm-table.mac.forward","reverse":"golang.gvm-table.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Go/Gvm.tsx":"c34b4b76a1039a27214c3e0bbf2a084e82cb0634b5a191f25b70b366b181fcdf"}}

### golang.gvm-release-operations

- golang.gvm-release-operations.mac.forward 正向。记录实际命令、默认切换、卸默认和残留环境恢复，重挂同一 PID，结束后重查 GVM 和已装。
- golang.gvm-release-operations.mac.reverse 反向。失败不得误删仍有效默认或其他版本，确认不重查，取消终止所属进程，默认不改写自造环境。

PARITY {"target":"module.golang","behavior":"golang.gvm-release-operations","platform":"macos","reviewer":"review_special","categories":["PROCESS","LIFECYCLE","FILESYSTEM","CONFIG","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/GoLang/gvm/command.ts","expected":"执行前处理失效 GOROOT，交互终端安装 -B、卸载、use --default，卸默认成功才清环境文件。","scope":"GoLang 正式入口的GVM 独立页和该任务拥有的终端","forward":"golang.gvm-release-operations.mac.forward","reverse":"golang.gvm-release-operations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Go/Gvm.tsx":"c34b4b76a1039a27214c3e0bbf2a084e82cb0634b5a191f25b70b366b181fcdf"}}
