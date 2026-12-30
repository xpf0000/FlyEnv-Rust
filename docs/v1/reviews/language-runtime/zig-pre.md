# module.zig独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### ZIG1

- ZIG1.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- ZIG1.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，无专属 IDE、单一服务或 Rustup。

PARITY {"target":"module.zig","behavior":"ZIG1","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Zig/Index.vue","expected":"Zig 语言组 19，按项目、服务、版本排列，多项目共用组控。","scope":"Zig 正式入口的侧栏、初次页签及操作入口","forward":"ZIG1.mac.forward","reverse":"ZIG1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/application/src/composition.rs":"affffeda39cca3c11b83816dfbc8a5eb1c862f9dd140368bf4eb2238f64158a5","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Zig/Module.tsx":"e658802bf68e73081ea8ff4bc2bd68221be7eb632aee6d26d0ec248594c4cb4f"}}

### zig.runtime-installations

- zig.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- zig.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.zig","behavior":"zig.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"Zig 正式入口的安装表的行身份和动作","forward":"zig.runtime-installations.mac.forward","reverse":"zig.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/modules/Zig/Module.tsx":"e658802bf68e73081ea8ff4bc2bd68221be7eb632aee6d26d0ec248594c4cb4f"}}

### ZIG2

- ZIG2.mac.forward 正向。设置稳定版和含 dev、+ 后缀的版本，检查原文、同版本双路径、重开及单个文件变更后的探测。
- ZIG2.mac.reverse 反向。版本标识不截断，独立坏行不影响其他安装。

PARITY {"target":"module.zig","behavior":"ZIG2","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","PROCESS","CACHE","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Zig/index.ts","expected":"以 zig version 获取完整开发或稳定版本，保留开发后缀和构建标识。","scope":"Zig 正式入口的Zig 安装发现","forward":"ZIG2.mac.forward","reverse":"ZIG2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818"}}

### ZIG3

- ZIG3.mac.forward 正向。分别启动、组控、切页重开并按项目检查真实 PID、cwd 和回收。
- ZIG3.mac.reverse 反向。一个失败不取消另一个已成功项目，安装表不出现虚构服务。

PARITY {"target":"module.zig","behavior":"ZIG3","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Zig/aside.vue","expected":"Zig 项目组控逐项目启停，保留选定运行时和多个独立项目。","scope":"Zig 正式入口的项目和侧栏","forward":"ZIG3.mac.forward","reverse":"ZIG3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Zig/Module.tsx":"e658802bf68e73081ea8ff4bc2bd68221be7eb632aee6d26d0ec248594c4cb4f"}}

### ZIG4

- ZIG4.mac.forward 正向。含 dev 与 + 的构建和稳定版各安装一个，核实际版本、缓存命中、坏包回退和指定卸载。
- ZIG4.mac.reverse 反向。不改写开发编号或 URL，不误删同前缀其他版本，不额外触发目录统计请求。

PARITY {"target":"module.zig","behavior":"ZIG4","platform":"macos","reviewer":"review_special","categories":["NETWORK","FILESYSTEM","CACHE","WORKFLOW","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Zig/index.ts","expected":"one-env 返回稳定版和开发版，复制并下载对应 URL，展平到 zig/V/zig，macOS 尽力修复可执行属性。","scope":"Zig 正式入口的静态发行清单、缓存及目标文件","forward":"ZIG4.mac.forward","reverse":"ZIG4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/download/github_release.rs":"85ac954c8a134bfe7511779e1816a24997e34d02f82f36b229f8e88b73249087","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/modules/Zig/Module.tsx":"e658802bf68e73081ea8ff4bc2bd68221be7eb632aee6d26d0ec248594c4cb4f"}}

### ZIG5

- ZIG5.mac.forward 正向。各来源逐行核动作交互、实际参数、终态刷新和取消。
- ZIG5.mac.reverse 反向。无 SDKMAN，不把 zig 前缀其他包混入。

PARITY {"target":"module.zig","behavior":"ZIG5","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Zig/index.ts","expected":"默认 Static，Brew 匹配 zig 和 zig@数字，Port 精确 zig，官网 ziglang.org/download/。","scope":"Zig 正式入口的包管理器候选、动作与真实回收","forward":"ZIG5.mac.forward","reverse":"ZIG5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/package_manager/catalog/port.rs":"f58836a564b568df2a58dd11703d5e35862e81b420e3fec3f0e679223056ab06","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/ManagerTable.tsx":"0cdc2a3bc55d4fdffdc7fc034cc4632dfd885122648898777f8a81de59a0f0d6","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Zig/Module.tsx":"e658802bf68e73081ea8ff4bc2bd68221be7eb632aee6d26d0ec248594c4cb4f"}}
