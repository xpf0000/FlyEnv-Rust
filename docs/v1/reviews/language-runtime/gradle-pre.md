# module.gradle独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### GRD1

- GRD1.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- GRD1.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，不出现项目、项目组控或托盘服务。

PARITY {"target":"module.gradle","behavior":"GRD1","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Gradle/Index.vue","expected":"Gradle 语言组 19，只有服务与版本两页，默认服务。","scope":"Gradle 正式入口的侧栏、初次页签及操作入口","forward":"GRD1.mac.forward","reverse":"GRD1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/application/src/composition.rs":"affffeda39cca3c11b83816dfbc8a5eb1c862f9dd140368bf4eb2238f64158a5","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/modules/Gradle/Module.tsx":"384408a04f96bb673fa76a7671b21b7b4aecc5b3807ac2f9469666a761def3d0"}}

### gradle.runtime-installations

- gradle.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- gradle.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.gradle","behavior":"gradle.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"Gradle 正式入口的安装表的行身份和动作","forward":"gradle.runtime-installations.mac.forward","reverse":"gradle.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/modules/Gradle/Module.tsx":"384408a04f96bb673fa76a7671b21b7b4aecc5b3807ac2f9469666a761def3d0"}}

### GRD2

- GRD2.mac.forward 正向。验证系统、SDKMAN 和同版本双路径，冷扫、重开及 JVM 变化后重试。
- GRD2.mac.reverse 反向。失效 JVM 的错误不吞掉其他路径，不把补全项目当安装。

PARITY {"target":"module.gradle","behavior":"GRD2","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","PROCESS","CACHE","PERFORMANCE","FAILURE","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Gradle/index.ts","expected":"扫描自定义、系统和 ~/.sdkman/candidates/gradle，排除 gradle-completion，以 --version 识别 Gradle。","scope":"Gradle 正式入口的版本和 JVM 探测","forward":"GRD2.mac.forward","reverse":"GRD2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/gradle/src/lib.rs":"be5b1c8cc69c03d0366fe13e025fac73f275a8e06bc11d06655a0bcde51ddc03"}}

### GRD3

- GRD3.mac.forward 正向。设两套工具链，验证真实命令与解除后状态，记录环境文件和路径。
- GRD3.mac.reverse 反向。冲突或取消不覆盖原命令，不把环境动作变成服务启动。

PARITY {"target":"module.gradle","behavior":"GRD3","platform":"macos","reviewer":"review_special","categories":["CONFIG","PROCESS","FILESYSTEM","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Tool/path.ts","expected":"在安装表设置环境和别名，启动命令能定位所选 Gradle。","scope":"Gradle 正式入口的环境与别名","forward":"GRD3.mac.forward","reverse":"GRD3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/gradle/src/lib.rs":"be5b1c8cc69c03d0366fe13e025fac73f275a8e06bc11d06655a0bcde51ddc03","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/modules/Gradle/Module.tsx":"384408a04f96bb673fa76a7671b21b7b4aecc5b3807ac2f9469666a761def3d0"}}

### GRD4

- GRD4.mac.forward 正向。安装并实际运行 gradle --version，核刷新、卸载、缓存命中和坏缓存回退。
- GRD4.mac.reverse 反向。无额外发行或摘要请求，不覆盖其他版本，属性修复失败不误清理好包。

PARITY {"target":"module.gradle","behavior":"GRD4","platform":"macos","reviewer":"review_special","categories":["NETWORK","FILESYSTEM","CACHE","WORKFLOW","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Gradle/index.ts","expected":"one-env 查 Gradle，按相应 zip 展平到 gradle/V/bin/gradle，macOS 最大努力修复可执行属性。","scope":"Gradle 正式入口的静态发行清单、缓存及目标文件","forward":"GRD4.mac.forward","reverse":"GRD4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/download/github_release.rs":"85ac954c8a134bfe7511779e1816a24997e34d02f82f36b229f8e88b73249087","crates/modules/gradle/src/lib.rs":"be5b1c8cc69c03d0366fe13e025fac73f275a8e06bc11d06655a0bcde51ddc03","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/modules/Gradle/Module.tsx":"384408a04f96bb673fa76a7671b21b7b4aecc5b3807ac2f9469666a761def3d0"}}

### GRD5

- GRD5.mac.forward 正向。分别操作两种系统来源，录制入参、权限、实际安装路径与终态刷新。
- GRD5.mac.reverse 反向。不包含 gradle-completion，取消后未留下任务或额外环境变更。

PARITY {"target":"module.gradle","behavior":"GRD5","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Gradle/index.ts","expected":"版本页默认 Static，随后 Brew、Port 和 SDKMAN，Brew/Port 精确 gradle，官网 gradle.org/releases/。","scope":"Gradle 正式入口的包管理器候选、动作与真实回收","forward":"GRD5.mac.forward","reverse":"GRD5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/package_manager/catalog/port.rs":"f58836a564b568df2a58dd11703d5e35862e81b420e3fec3f0e679223056ab06","crates/modules/gradle/src/lib.rs":"be5b1c8cc69c03d0366fe13e025fac73f275a8e06bc11d06655a0bcde51ddc03","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Gradle/Module.tsx":"384408a04f96bb673fa76a7671b21b7b4aecc5b3807ac2f9469666a761def3d0"}}

### GRD6

- GRD6.mac.forward 正向。核缺失、选择、安装、卸载、重挂和复制命令实际内容。
- GRD6.mac.reverse 反向。原版复制非 Java 写成 maven 的缺陷应单列，不能把执行目标改成 Maven。

PARITY {"target":"module.gradle","behavior":"GRD6","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Sdkman/index.ts","expected":"SDKMAN 通过 source 后执行 sdk install 或 uninstall gradle 标识，刷新 Gradle 列表与已装。","scope":"Gradle 正式入口的包管理器候选、动作与真实回收","forward":"GRD6.mac.forward","reverse":"GRD6.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/gradle/src/lib.rs":"be5b1c8cc69c03d0366fe13e025fac73f275a8e06bc11d06655a0bcde51ddc03","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Gradle/Module.tsx":"384408a04f96bb673fa76a7671b21b7b4aecc5b3807ac2f9469666a761def3d0","src/modules/Sdkman/Module.tsx":"b0561accab1228922832b49e8fc72af6c7e87b4cbddd685e656bfd82405af2a2"}}
