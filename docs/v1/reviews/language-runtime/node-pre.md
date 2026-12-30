# module.node独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### node.runtime-entry

- node.runtime-entry.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- node.runtime-entry.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，操作只影响所属项目。

PARITY {"target":"module.node","behavior":"node.runtime-entry","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/Index.vue","expected":"NodeJS 语言组 17，有托盘项目组控，按项目、服务、版本、.npmrc、新建排列。","scope":"Nodejs 正式入口的侧栏、初次页签及操作入口","forward":"node.runtime-entry.mac.forward","reverse":"node.runtime-entry.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.runtime-installations

- node.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- node.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.node","behavior":"node.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"Nodejs 正式入口的安装表的行身份和动作","forward":"node.runtime-installations.mac.forward","reverse":"node.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.installed-runtimes

- node.installed-runtimes.mac.forward 正向。控制环境变量各有无，冷扫、重开、替换一个 bin 并记录实际探测次数。
- node.installed-runtimes.mac.reverse 反向。原有成功行不被另一目录探测失败清空，不额外调用安装入口或切默认。

PARITY {"target":"module.node","behavior":"node.installed-runtimes","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","CACHE","PROCESS","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Node/index.ts","expected":"扫描 FlyEnv、系统、自定义和 FNM_DIR、NVM_DIR，Unix fnm 目录缺失时解析 fnm env，同版本多路径独立。","scope":"Nodejs 正式入口的服务页安装发现","forward":"node.installed-runtimes.mac.forward","reverse":"node.installed-runtimes.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","crates/modules/node/src/local.rs":"1d551c0607b9d512ec132b6cb68be6b7d8ecec43910b4ce548114f2cb1a71050","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.package-manifest

- node.package-manifest.mac.forward 正向。两个项目分别打开，核命令与依赖属于所选项目。
- node.package-manifest.mac.reverse 反向。文件缺失和坏 JSON 不展示旧项目内容，不创建清单或 lock。

PARITY {"target":"module.node","behavior":"node.package-manifest","platform":"macos","reviewer":"review_special","categories":["UI","DATA","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/projects/package.vue","expected":"从项目行打开 package.json，抽屉标题为项目路径，脚本在依赖之前。","scope":"Nodejs 正式入口的项目清单发现","forward":"node.package-manifest.mac.forward","reverse":"node.package-manifest.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### node.package-scripts

- node.package-scripts.mac.forward 正向。三管理器记录真实 argv、cwd、项目绑定运行时及输出，复挂同一 PID，退出后重开另起。
- node.package-scripts.mac.reverse 反向。用与内建命令同名、带空格、以连字符开头及已修改脚本，核差异和逃逸防护，无附加安装。

PARITY {"target":"module.node","behavior":"node.package-scripts","platform":"macos","reviewer":"review_special","categories":["PROCESS","LIFECYCLE","WORKFLOW","FILESYSTEM","FAILURE","CONFIG"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/projects/scripts/index.vue","expected":"在项目目录执行 npm run 脚本、yarn 脚本或 pnpm 脚本，原版送系统终端，错误可见。","scope":"Nodejs 正式入口的脚本运行与项目终端","forward":"node.package-scripts.mac.forward","reverse":"node.package-scripts.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### NPD1

- NPD1.mac.forward 正向。测空、完整与长内容完整窗口，关闭后再开另一项目。
- NPD1.mac.reverse 反向。后到读取不覆盖当前抽屉，不自动改文件。

PARITY {"target":"module.node","behavior":"NPD1","platform":"macos","reviewer":"review_special","categories":["UI","FILESYSTEM","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/projects/package.vue","expected":"右侧约 75% 宽的 package.json 抽屉，标题路径和关闭入口随当前项目。","scope":"Nodejs 正式入口的项目脚本与依赖抽屉","forward":"NPD1.mac.forward","reverse":"NPD1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224","src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### NPD2

- NPD2.mac.forward 正向。按非字母顺序输入脚本，点击复制后逐一执行。
- NPD2.mac.reverse 反向。复制不启动进程，不把上一项目脚本带入当前目录。

PARITY {"target":"module.node","behavior":"NPD2","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","PROCESS"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/projects/scripts/index.vue","expected":"脚本保留清单顺序，命令可复制，行操作依次 npm、yarn、pnpm。","scope":"Nodejs 正式入口的脚本表","forward":"NPD2.mac.forward","reverse":"NPD2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### NPD3

- NPD3.mac.forward 正向。核更新前后颜色、Dev 标记、全选及单包链接。
- NPD3.mac.reverse 反向。无更新不可选，核两组同名包的选择身份。

PARITY {"target":"module.node","behavior":"NPD3","platform":"macos","reviewer":"review_special","categories":["UI","DATA","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/projects/dependencies/index.vue","expected":"普通依赖在前，Dev 在后，存在更新才允许选择，包名链接 npmjs.com。","scope":"Nodejs 正式入口的依赖表和选择","forward":"NPD3.mac.forward","reverse":"NPD3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### NPD4

- NPD4.mac.forward 正向。本地记录普通包、私有 scope、无更新、404 和独立失败的请求、顺序及结果，核应用代理。
- NPD4.mac.reverse 反向。切换项目或关闭后旧结果不回填，不调用安装器、发往无关源或泄露令牌。

PARITY {"target":"module.node","behavior":"NPD4","platform":"macos","reviewer":"review_special","categories":["NETWORK","DEPENDENCY","PROCESS","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Node/index.ts","expected":"打开后自动检查并可手动重查，以项目 package.json 和绑定 binPath 作为 npm-check-updates 输入，结果对应当前清单。","scope":"Nodejs 正式入口的项目依赖检查和 npm 源","forward":"NPD4.mac.forward","reverse":"NPD4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/node/src/package/registry.rs":"d77b0c2f2014597aa2e8ffa12a09e9804a6f6b12b0068bec07741843f08988b4","src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### NPD5

- NPD5.mac.forward 正向。核选中子集、未选包、脚本、奇异键与两组同名包，再读文件比较差异。
- NPD5.mac.reverse 反向。取消、版本冲突、目标替换时无误写，不创建 node_modules 或修改锁文件。

PARITY {"target":"module.node","behavior":"NPD5","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","DATA","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/projects/dependencies/index.vue","expected":"用户确认后重读清单，仅改所选键，保留其他字段，写两空格 JSON，普通组先消费同名更新。","scope":"Nodejs 正式入口的依赖提交与同名键","forward":"NPD5.mac.forward","reverse":"NPD5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/core/src/files.rs":"a3476c04e1a509c20ee96275c1f5f25751a6b09956a4d774c38ca47099b0290d","src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### NPD6

- NPD6.mac.forward 正向。延迟检查、注入一次写失败并重试，其他项目独立。
- NPD6.mac.reverse 反向。关闭重开后旧回调不得更新新一代选择。

PARITY {"target":"module.node","behavior":"NPD6","platform":"macos","reviewer":"review_special","categories":["LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/projects/dependencies/index.vue","expected":"检查中禁止重复执行，检查与写入结束后恢复操作，失败影响当前清单。","scope":"Nodejs 正式入口的清单请求和并发","forward":"NPD6.mac.forward","reverse":"NPD6.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/node/src/package/registry.rs":"d77b0c2f2014597aa2e8ffa12a09e9804a6f6b12b0068bec07741843f08988b4","src/modules/Nodejs/Package.tsx":"9edf0e0cd03b314fafa17bd5035a35db92041edb1f6e9e02c4548ef3756a90d0"}}

### NCM1

- NCM1.mac.forward 正向。以存在和不存在的私有文件进入，保存后重开核实际路径和内容。
- NCM1.mac.reverse 反向。浏览不自动覆盖项目 .npmrc、用户原配置或生成无关文件。

PARITY {"target":"module.node","behavior":"NCM1","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","CONFIG","UI","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/Index.vue","expected":"使用当前用户目录的 .npmrc，提供原文和常用设置，无恢复默认命令。","scope":"Nodejs 正式入口的用户配置身份","forward":"NCM1.mac.forward","reverse":"NCM1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### NCM2

- NCM2.mac.forward 正向。在原生选择器验证同目录和异目录另存、已存在文件、导入及重开。
- NCM2.mac.reverse 反向。取消、写失败或覆盖冲突时原文件字节不变，临时草稿不外泄。

PARITY {"target":"module.node","behavior":"NCM2","platform":"macos","reviewer":"review_special","categories":["UI","FILESYSTEM","PLATFORM","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Conf/setup.ts","expected":"共用配置工具栏处理原文、文件导入、另存和保存，显式保存写回对应文件。","scope":"Nodejs 正式入口的配置文档与文件选择","forward":"NCM2.mac.forward","reverse":"NCM2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/Conf/index.tsx":"540b3473cedf3d423e36bc2393768495c3eea012167faad0f15bff6367d2f372"}}

### NCM3

- NCM3.mac.forward 正向。八项逐个开关并检查七组预置和专属后缀。
- NCM3.mac.reverse 反向。仅有注释时不错误启用，未知自定义源不被无关修改替换。

PARITY {"target":"module.node","behavior":"NCM3","platform":"macos","reviewer":"review_special","categories":["UI","CONFIG","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/Config.vue","expected":"registry、disturl、sass、phantomjs、chromedriver、operadriver、electron 和 builder 镜像共八项，提供原版预置源。","scope":"Nodejs 正式入口的.npmrc 常用项","forward":"NCM3.mac.forward","reverse":"NCM3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/UI/Fields.tsx":"66a63411fe016e7a56976535f695e3e18aabc4dfb85ecd54f87c3aa3446bacee"}}

### NCM4

- NCM4.mac.forward 正向。连续切换镜像，核原文同步次序、保存与重开。
- NCM4.mac.reverse 反向。在防抖期切页或取消，含等号值、注释、无关键和原磁盘内容不会被误删。

PARITY {"target":"module.node","behavior":"NCM4","platform":"macos","reviewer":"review_special","categories":["CONFIG","FILESYSTEM","CACHE","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/Config.vue","expected":"500ms 合并编辑，registry 变更联动已启用已知镜像，关项删除对应配置，保存前仅动缓冲。","scope":"Nodejs 正式入口的镜像草稿同步","forward":"NCM4.mac.forward","reverse":"NCM4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{}}

### NV1

- NV1.mac.forward 正向。冷开记来源探测与请求，切源、重开及过期再检验。
- NV1.mac.reverse 反向。刷新当前来源只变本地，不重复远程请求，ARM 过滤不应波及 fnm/nvm。

PARITY {"target":"module.node","behavior":"NV1","platform":"macos","reviewer":"review_special","categories":["NETWORK","CONFIG","CACHE","UI","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/node.ts","expected":"FlyEnv、fnm、nvm 三源，记住 currentNodeTool，nodejs.org/dist/ 读取主版本大于 7 的降序列表并复用一小时。","scope":"Nodejs 正式入口的版本来源及远端缓存","forward":"NV1.mac.forward","reverse":"NV1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/node/src/versions.rs":"ea6c9dd7706573e06ae5c37ffaf9d2c6cf4dfddab129e00f023e59140ffda335","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224","src/modules/Nodejs/Versions/State.ts":"d88d8f3849e0bbec5c38153dad098c66f7ce8f74210795d9062db608a948407f"}}

### NV2

- NV2.mac.forward 正向。混入旧版、当前版本与大量候选，滚末、搜索、清空并逐项复制。
- NV2.mac.reverse 反向。复制不改变默认，不因卸载其他版本切换当前，记录原版 PATH 缺 v 的差异。

PARITY {"target":"module.node","behavior":"NV2","platform":"macos","reviewer":"review_special","categories":["UI","PERFORMANCE","CACHE","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/default/index.vue","expected":"已装在前，FlyEnv ARM 远端主版本大于 15，双向子串搜索，59 像素虚拟行，复制命令与切换默认分开。","scope":"Nodejs 正式入口的版本表和复制","forward":"NV2.mac.forward","reverse":"NV2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/modules/Nodejs/Versions/Copy.ts":"972f910564b83d2bdc03be09d9fec41126ece5fe717831816374e070317fb2e1","src/modules/Nodejs/Versions/Index.tsx":"9c1030465e455a119aecb3eaf0e2bf1f36ee74fe12a95d2c1179919e0c543394","src/modules/Nodejs/Versions/State.ts":"d88d8f3849e0bbec5c38153dad098c66f7ce8f74210795d9062db608a948407f"}}

### NV3

- NV3.mac.forward 正向。并行两个版本，逐个验证缓存、坏包、实际执行、取消与卸载。
- NV3.mac.reverse 反向。失效路径、替代文件、其他版本和运行中绑定不受损，没有额外元数据请求。

PARITY {"target":"module.node","behavior":"NV3","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","NETWORK","LIFECYCLE","CACHE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Node/index.ts","expected":"按版本下载 node-vV-darwin-ARCH.tar.xz，缓存优先，坏缓存重新取包，安装于 nodejs/vV，版本独立进度和移除。","scope":"Nodejs 正式入口的FlyEnv Node 发行包","forward":"NV3.mac.forward","reverse":"NV3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/modules/node/src/versions.rs":"ea6c9dd7706573e06ae5c37ffaf9d2c6cf4dfddab129e00f023e59140ffda335"}}

### NV4

- NV4.mac.forward 正向。私有环境中分别验证首次与已有链接、手动切换及移除。
- NV4.mac.reverse 反向。既有外部或受管默认不被旁路覆盖，失败不写默认，重查次数受控。

PARITY {"target":"module.node","behavior":"NV4","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","CONFIG","WORKFLOW","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/default/setup.ts","expected":"首次成功安装且 env/node 不存在才自动设置 PATH，与已装刷新并行，当前项看 env/node。","scope":"Nodejs 正式入口的初装和默认版本","forward":"NV4.mac.forward","reverse":"NV4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/modules/Nodejs/Versions/State.ts":"d88d8f3849e0bbec5c38153dad098c66f7ce8f74210795d9062db608a948407f"}}

### NV5

- NV5.mac.forward 正向。可控命令逐项核官方来源、brew、Port 的 deactivate libuuid 和 clean/install 顺序。
- NV5.mac.reverse 反向。缺工具时无安装副作用，用户取消不启动终端，非所选管理器不变。

PARITY {"target":"module.node","behavior":"NV5","platform":"macos","reviewer":"review_special","categories":["PROCESS","NETWORK","PERMISSION","DEPENDENCY","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/fnm/setup.ts","expected":"未装管理器展示官方安装、Homebrew 和 MacPorts，禁用不可用来源，fnm 与 nvm 分别探测。","scope":"Nodejs 正式入口的fnm 与 nvm 安装入口","forward":"NV5.mac.forward","reverse":"NV5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Nodejs/Versions/Index.tsx":"9c1030465e455a119aecb3eaf0e2bf1f36ee74fe12a95d2c1179919e0c543394"}}

### NV6

- NV6.mac.forward 正向。执行、切页、重挂、结束、确认并核相应管理器和已装刷新，取消检查 PID。
- NV6.mac.reverse 反向。复制 use 不执行命令，结束前不重复发起，失败不报告成功。

PARITY {"target":"module.node","behavior":"NV6","platform":"macos","reviewer":"review_special","categories":["PROCESS","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Nodejs/nvm/setup.ts","expected":"安装、卸载和默认用可复挂终端，先代理与 unset PREFIX，nvm 设目录并 source，默认用 fnm default 或 nvm alias default。","scope":"Nodejs 正式入口的外部管理器命令与回收","forward":"NV6.mac.forward","reverse":"NV6.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a","src/modules/Nodejs/Versions/State.ts":"d88d8f3849e0bbec5c38153dad098c66f7ce8f74210795d9062db608a948407f"}}

### LCR1

- LCR1.mac.forward 正向。在两处打开同一语言，切换后重开，核当前任务、表单和目录。
- LCR1.mac.reverse 反向。不串语言状态、不新增用户步骤，其他入口默认不变。

PARITY {"target":"module.node","behavior":"LCR1","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/new.vue","expected":"NodeJS、Go、Python 独立页与站点创建入口复用对应语言的搜索、表单和运行态。","scope":"Nodejs 正式入口的新建项目及共享站点入口","forward":"LCR1.mac.forward","reverse":"LCR1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Hosts/Module.tsx":"768a32332dcf8fdae3761242fdb77878ebad8fa3f443ac7e5f3efc2604313f92"}}

### LCR2

- LCR2.mac.forward 正向。逐项比较模板名、网址、组内顺序和搜索 v、Gin 1、uv。
- LCR2.mac.reverse 反向。点击悬浮外链不建项目、不关当前对话框、不执行模板命令。

PARITY {"target":"module.node","behavior":"LCR2","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/nodejs.vue","expected":"NodeJS、Go、Python 模板分别 13、10、13 项，首字母分组排序、默认展开、两列，输入双向忽略大小写匹配。","scope":"Nodejs 正式入口的三语言模板列表","forward":"LCR2.mac.forward","reverse":"LCR2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80"}}

### LCR3

- LCR3.mac.forward 正向。检查空安装、已装和加载中打开，核扫描次数、取消与选项过滤。
- LCR3.mac.reverse 反向。目录或模板版本空白不可提交，默认不填无关运行时，频繁重开不应重复探测。

PARITY {"target":"module.node","behavior":"LCR3","platform":"macos","reviewer":"review_special","categories":["UI","PLATFORM","WORKFLOW","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/nodejsCreate.vue","expected":"选目录支持创建与隐藏，模板默认 *，默认首个运行时，也可用系统，用户的目录和版本保留。","scope":"Nodejs 正式入口的三语言模板表单和运行时选择","forward":"LCR3.mac.forward","reverse":"LCR3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80"}}

### LCR4

- LCR4.mac.forward 正向。记录真实 cwd、进程、输入输出、重挂、退出码和 Finder 目标。
- LCR4.mac.reverse 反向。运行时取消并核回收，未确认不打开目录，不自动登记语言项目或站点。

PARITY {"target":"module.node","behavior":"LCR4","platform":"macos","reviewer":"review_special","categories":["PROCESS","LIFECYCLE","PLATFORM","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/project.ts","expected":"按语言持有新建终端，跨入口可重挂，终态确认后打开所选目录。","scope":"Nodejs 正式入口的三语言模板任务与目录交接","forward":"LCR4.mac.forward","reverse":"LCR4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/application/src/composition.rs":"affffeda39cca3c11b83816dfbc8a5eb1c862f9dd140368bf4eb2238f64158a5","crates/terminal/src/session.rs":"b465c2a2700f778197d47c11028989d0118cddcb70b806c1110ef3fdf39dfd5f","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}

### LCR5

- LCR5.mac.forward 正向。比对 13 个模板步骤、VitePress 多步、NestJS 延时与代理。
- LCR5.mac.reverse 反向。系统分支不覆盖指定运行时变量，失败不再执行依赖步骤。

PARITY {"target":"module.node","behavior":"LCR5","platform":"macos","reviewer":"review_special","categories":["PROCESS","FILESYSTEM","DEPENDENCY","NETWORK","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/CreateProject/version_nodejs.ts","expected":"NodeJS 模板按原版 npm 或 npx 命令执行，指定运行时时前置 PATH、npm_config_prefix 和 npm_config_cache。","scope":"Nodejs 正式入口的NodeJS 脚手架","forward":"LCR5.mac.forward","reverse":"LCR5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","src/components/Terminal/Session.ts":"9ff042d6a8e6491f47594713f8955f48c649e388615b66f1df254017c18e837a"}}
