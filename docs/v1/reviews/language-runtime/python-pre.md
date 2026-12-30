# module.python独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### python.runtime-entry

- python.runtime-entry.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- python.runtime-entry.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，版本页不露 Static、SDKMAN 或官网。

PARITY {"target":"module.python","behavior":"python.runtime-entry","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Python/Index.vue","expected":"Python 语言组 20，按项目、服务、版本、新建排列，项目入口有 PyCharm。","scope":"Python 正式入口的侧栏、初次页签及操作入口","forward":"python.runtime-entry.mac.forward","reverse":"python.runtime-entry.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b"}}

### python.runtime-installations

- python.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- python.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.python","behavior":"python.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"Python 正式入口的安装表的行身份和动作","forward":"python.runtime-installations.mac.forward","reverse":"python.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896"}}

### LCR6

- LCR6.mac.forward 正向。核 13 项命令、切目录、环境和输出文件，下载或第三方安装分支用隔离记录。
- LCR6.mac.reverse 反向。未选择 uv 不安装 uv，不覆盖既有 app.py，不把环境写回全局。

PARITY {"target":"module.python","behavior":"LCR6","platform":"macos","reviewer":"review_special","categories":["PROCESS","FILESYSTEM","DEPENDENCY","NETWORK","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/python/version.ts","expected":"Python 逐模板执行，指定解释器才前置 bin，FastAPI、Flask、Streamlit 和 uv 各自使用对应步骤。","scope":"Python 正式入口的Python 脚手架命令","forward":"LCR6.mac.forward","reverse":"LCR6.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}

### python.installed-paths

- python.installed-paths.mac.forward 正向。同路径坏在先、好在后，双方都好和均失败各一组，冷扫及重开计调用。
- python.installed-paths.mac.reverse 反向。好条目不与同路径错误条目并存，不按版本吞并不同目录。

PARITY {"target":"module.python","behavior":"python.installed-paths","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","PROCESS","CACHE","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Python/index.ts","expected":"扫描 Python.framework/Versions、libexec/bin/python、bin/python3，--version，按路径留首个可探测结果后排序。","scope":"Python 正式入口的Python 安装发现","forward":"python.installed-paths.mac.forward","reverse":"python.installed-paths.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712"}}

### python.package-sources

- python.package-sources.mac.forward 正向。测双源、有一源、无源，选 python312 录制 py312-pip 同步安装和移除。
- python.package-sources.mac.reverse 反向。无静态或 SDKMAN，不把同一策略带到其他包，不额外请求目录或越权。

PARITY {"target":"module.python","behavior":"python.package-sources","platform":"macos","reviewer":"review_special","categories":["NETWORK","PROCESS","DEPENDENCY","PERMISSION","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Python/index.ts","expected":"仅 Brew 与 MacPorts，优先已可用 Brew，仅 Port 可用时选 Port。匹配 python@ 和 python数字，Port 伴随 py数字-pip。","scope":"Python 正式入口的包管理器候选、动作与真实回收","forward":"python.package-sources.mac.forward","reverse":"python.package-sources.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/package_manager/catalog/operation.rs":"97a3618c75a0e1b9241654d3f07a94e25b449eb08792b7fc679426956d98d931","crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/components/VersionManager/CatalogOperations.ts":"e556d83f069b6f1a1fd12099f1f657425ae09bf901eb2413d82eedb6a3bf6465","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/components/VersionManager/PackageSources.ts":"f84a3ad47aaf92a9bd44f9ddd00c363c8ab12f11cb14f3d6c6d7811a51ce4e93"}}

### python.new-project-templates

- python.new-project-templates.mac.forward 正向。核 13 项可达、首项默认、系统选择和成功确认交接。
- python.new-project-templates.mac.reverse 反向。取消未启动不写，失败不注册，不把临时环境或运行态传给 Go 和 Node。

PARITY {"target":"module.python","behavior":"python.new-project-templates","platform":"macos","reviewer":"review_special","categories":["UI","DEPENDENCY","PROCESS","FILESYSTEM","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/python/create.vue","expected":"从 Python 新建选框架、目录和可选解释器运行模板，可切页和重新挂载。","scope":"Python 正式入口的Python 新建正式入口","forward":"python.new-project-templates.mac.forward","reverse":"python.new-project-templates.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}
