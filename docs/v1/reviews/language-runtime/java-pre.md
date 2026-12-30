# module.java独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### java.runtime-entry

- java.runtime-entry.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- java.runtime-entry.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，SDKMAN 不单列一级项，切换 Java 与 Maven 不串选择。

PARITY {"target":"module.java","behavior":"java.runtime-entry","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Java/Index.vue","expected":"Java 语言组 18，按项目、服务、版本、Maven 排列，服务标题 JAVA，项目入口有 IntelliJ。","scope":"Java 正式入口的侧栏、初次页签及操作入口","forward":"java.runtime-entry.mac.forward","reverse":"java.runtime-entry.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b"}}

### java.runtime-installations

- java.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- java.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.java","behavior":"java.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"Java 正式入口的安装表的行身份和动作","forward":"java.runtime-installations.mac.forward","reverse":"java.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896"}}

### java.installed-jdks

- java.installed-jdks.mac.forward 正向。系统、SDKMAN、自定义同版本不同路径并列，记录 -version 实际输出及重开探测。
- java.installed-jdks.mac.reverse 反向。坏 JDK 不清空其他安装，Java 与 Maven 不共享选中值。

PARITY {"target":"module.java","behavior":"java.installed-jdks","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","PROCESS","CACHE","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Java/index.ts","expected":"扫描自定义、/Library/Java/JavaVirtualMachines 和 ~/.sdkman/candidates/java，识别 Contents/Home/bin/java 与引号、下划线版本。","scope":"Java 正式入口的JDK 安装发现","forward":"java.installed-jdks.mac.forward","reverse":"java.installed-jdks.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","crates/platform/src/java.rs":"689870a4b9a887d447517f1e380746ab44963ecafe893bfc172b37c3ab14883c","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712"}}

### java.vendor-static-archives

- java.vendor-static-archives.mac.forward 正向。两个厂家同版本与四段 openjdk，核缓存迁移、先装 A 再装 B、复制地址、卸 A、B 仍可执行。
- java.vendor-static-archives.mac.reverse 反向。不同厂商不覆盖、不串进度、删除或状态，坏包回退，刷新不额外查第三方目录。

PARITY {"target":"module.java","behavior":"java.vendor-static-archives","platform":"macos","reviewer":"review_special","categories":["NETWORK","FILESYSTEM","CACHE","WORKFLOW","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Java/index.ts","expected":"按 type 与 version 联合区分，Java 目录缓存单独 v2，macOS static-T-V/Contents/Home/bin/java，旧缓存不能误判已装。","scope":"Java 正式入口的静态发行清单、缓存及目标文件","forward":"java.vendor-static-archives.mac.forward","reverse":"java.vendor-static-archives.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/core/src/download/github_release.rs":"85ac954c8a134bfe7511779e1816a24997e34d02f82f36b229f8e88b73249087","crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","crates/platform/src/java.rs":"689870a4b9a887d447517f1e380746ab44963ecafe893bfc172b37c3ab14883c","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9"}}

### java.jdk-package-sources

- java.jdk-package-sources.mac.forward 正向。验证默认、逐源搜索、代表性安装卸载、取消、操作后刷新与官网。
- java.jdk-package-sources.mac.reverse 反向。不将 SDKMAN 作为一级页，不自动安装管理器，不展示无关同名前缀。

PARITY {"target":"module.java","behavior":"java.jdk-package-sources","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Java/index.ts","expected":"Java 版本页依次 Static、Homebrew、MacPorts、SDKMAN，官网 Microsoft OpenJDK。Brew jdk/openjdk 可含 @版本，Port 仅匹配对应 JDK。","scope":"Java 正式入口的包管理器候选、动作与真实回收","forward":"java.jdk-package-sources.mac.forward","reverse":"java.jdk-package-sources.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","crates/platform/src/java.rs":"689870a4b9a887d447517f1e380746ab44963ecafe893bfc172b37c3ab14883c","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Sdkman/Module.tsx":"b0561accab1228922832b49e8fc72af6c7e87b4cbddd685e656bfd82405af2a2"}}

### java.maven-installed-and-catalogs

- java.maven-installed-and-catalogs.mac.forward 正向。mvn --version，首开本地不请求远端，逐源核 Maven 候选，切回后核表格和刷新。
- java.maven-installed-and-catalogs.mac.reverse 反向。不额外持久化点击版本，不串 Java 的目录、SDKMAN、别名或卸载。

PARITY {"target":"module.java","behavior":"java.maven-installed-and-catalogs","platform":"macos","reviewer":"review_special","categories":["UI","FILESYSTEM","PROCESS","WORKFLOW","CACHE","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/VersionManager/all.vue","expected":"Maven 组合页默认本地，另有 Static、Brew、Port、SDKMAN 和自定义目录、官网。扫描 SDKMAN 与 /opt/local/share/java。","scope":"Java 正式入口的Maven 本地和来源切换","forward":"java.maven-installed-and-catalogs.mac.forward","reverse":"java.maven-installed-and-catalogs.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/components/VersionManager/Combined.tsx":"186871fba6dfefc305a85a8abc9da41cd56e262c28168c0eb746d2838199a4ba","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Sdkman/Module.tsx":"b0561accab1228922832b49e8fc72af6c7e87b4cbddd685e656bfd82405af2a2"}}

### maven.static-release-archives

- maven.static-release-archives.mac.forward 正向。覆盖 archive.apache.org 和 dlcdn.apache.org，含 4.0.0-rc-7，验证缓存、可执行路径、刷新和移除。
- maven.static-release-archives.mac.reverse 反向。不套 JDK Contents/Home 规则，不额外查询其他站，不影响另一版本或 Java。

PARITY {"target":"module.java","behavior":"maven.static-release-archives","platform":"macos","reviewer":"review_special","categories":["NETWORK","FILESYSTEM","CACHE","WORKFLOW","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Maven/index.ts","expected":"Maven 通过 one-env 查对应发行，解包 maven-V/bin/mvn，保留稳定版和预发布版本。","scope":"Java 正式入口的静态发行清单、缓存及目标文件","forward":"maven.static-release-archives.mac.forward","reverse":"maven.static-release-archives.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/core/src/download/github_release.rs":"85ac954c8a134bfe7511779e1816a24997e34d02f82f36b229f8e88b73249087","crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","src/components/VersionManager/Combined.tsx":"186871fba6dfefc305a85a8abc9da41cd56e262c28168c0eb746d2838199a4ba","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9"}}

### java.maven-package-sources

- java.maven-package-sources.mac.forward 正向。分别安装和移除一个指定目标，核确认、取消、真实命令、刷新和目录。
- java.maven-package-sources.mac.reverse 反向。不把 Java 的候选和环境列表错误刷新为 Maven。

PARITY {"target":"module.java","behavior":"java.maven-package-sources","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Maven/index.ts","expected":"Brew 只匹配 maven，Port 匹配 maven数字，动作属于 Maven 组合页。","scope":"Java 正式入口的包管理器候选、动作与真实回收","forward":"java.maven-package-sources.mac.forward","reverse":"java.maven-package-sources.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Combined.tsx":"186871fba6dfefc305a85a8abc9da41cd56e262c28168c0eb746d2838199a4ba","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93"}}

### sdkman.java-maven-catalog

- sdkman.java-maven-catalog.mac.forward 正向。新旧格式、续行、不同厂商同版本和 Maven 普通列表，核显示、排序、已装、当前。
- sdkman.java-maven-catalog.mac.reverse 反向。不以版本串代替不同 identifier，未安装不执行 sdk list，重复切页不重复请求。

PARITY {"target":"module.java","behavior":"sdkman.java-maven-catalog","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","CACHE","PERFORMANCE","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Sdkman/parser.ts","expected":"先查 SDKMAN 再列所选候选。Java 兼容新旧列格式，延用上一 vendor，区分标记、版本和 identifier。","scope":"Java 正式入口的Java 与 Maven 的 SDKMAN 解析","forward":"sdkman.java-maven-catalog.mac.forward","reverse":"sdkman.java-maven-catalog.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/VersionManager/Combined.tsx":"186871fba6dfefc305a85a8abc9da41cd56e262c28168c0eb746d2838199a4ba","src/modules/Sdkman/Module.tsx":"b0561accab1228922832b49e8fc72af6c7e87b4cbddd685e656bfd82405af2a2"}}

### sdkman.java-package-actions

- sdkman.java-package-actions.mac.forward 正向。同版本不同 identifier 分别执行，核命令、输入、终态、确认与复挂。
- sdkman.java-package-actions.mac.reverse 反向。取消只停本任务，命令失败不虚报成功，重查不改其他候选。

PARITY {"target":"module.java","behavior":"sdkman.java-package-actions","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/VersionManager/sdkman/setup.ts","expected":"source sdkman-init.sh，代理后按 identifier 或 version 执行 sdk install 或 uninstall java，完成刷新所选列表和已装。","scope":"Java 正式入口的包管理器候选、动作与真实回收","forward":"sdkman.java-package-actions.mac.forward","reverse":"sdkman.java-package-actions.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Combined.tsx":"186871fba6dfefc305a85a8abc9da41cd56e262c28168c0eb746d2838199a4ba","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Sdkman/Module.tsx":"b0561accab1228922832b49e8fc72af6c7e87b4cbddd685e656bfd82405af2a2"}}

### sdkman.maven-package-actions

- sdkman.maven-package-actions.mac.forward 正向。同版本不同 identifier 分别执行，核命令、输入、终态、确认与复挂。
- sdkman.maven-package-actions.mac.reverse 反向。取消只停本任务，命令失败不虚报成功，重查不改其他候选。

PARITY {"target":"module.java","behavior":"sdkman.maven-package-actions","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/VersionManager/sdkman/setup.ts","expected":"source sdkman-init.sh，代理后按 identifier 或 version 执行 sdk install 或 uninstall maven，完成刷新所选列表和已装。","scope":"Java 正式入口的包管理器候选、动作与真实回收","forward":"sdkman.maven-package-actions.mac.forward","reverse":"sdkman.maven-package-actions.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Combined.tsx":"186871fba6dfefc305a85a8abc9da41cd56e262c28168c0eb746d2838199a4ba","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Sdkman/Module.tsx":"b0561accab1228922832b49e8fc72af6c7e87b4cbddd685e656bfd82405af2a2"}}

### sdkman.manager-bootstrap

- sdkman.manager-bootstrap.mac.forward 正向。以隔离目录和受控命令核顺序、退出与安装后识别；Java、Maven、Gradle 各自进入。
- sdkman.manager-bootstrap.mac.reverse 反向。浏览不自动外连或安装，用户取消或 bash 前置失败不再执行依赖步骤，跨页无重复安装。

PARITY {"target":"module.java","behavior":"sdkman.manager-bootstrap","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/VersionManager/sdkman/setup.ts","expected":"缺失 SDKMAN 才有安装入口，macOS 先 brew install bash，再将 get.sdkman.io 交给 brew bash。","scope":"Java 正式入口的包管理器候选、动作与真实回收","forward":"sdkman.manager-bootstrap.mac.forward","reverse":"sdkman.manager-bootstrap.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/package_manager/homebrew.rs":"4f419e72687f21fe297c73e638d6217b9ba65ba97f583e6b3e0a94efef818c8f","crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Combined.tsx":"186871fba6dfefc305a85a8abc9da41cd56e262c28168c0eb746d2838199a4ba","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93","src/modules/Sdkman/Module.tsx":"b0561accab1228922832b49e8fc72af6c7e87b4cbddd685e656bfd82405af2a2"}}
