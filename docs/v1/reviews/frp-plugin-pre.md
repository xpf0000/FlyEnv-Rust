# frpc 与 frps 独立前置审查

提取时未见主清单。两个仓库执行 git status --short --branch 和 git rev-parse HEAD。原版 ../FlyEnv master 干净，固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。目标 main af5659427ff58fda2db95e7abc4e5c2ab7e3dbce，已有其他插件及宿主修改。范围为 macOS 主窗宽度 ≥800，官方发布包，隔离本地验证。以下均为源码和历史断言阅读，未运行桌面、构建、测试、第三方插件或外部隧道，未验截图和 OS 结果。路径相对原版。

## 入口与共享行为

- FRP01 REUSE。plugins/registry.json、frp{c,s}/plugin.json、render/Module.ts、src/render/core/Plugin.ts importPlugin。官方目录 flyenv-community，API 1，networkTunnel，frp Server 0.3.1 排 76，frp Client 0.4.9 排 77。运行时以清单覆盖 Module.ts 中客户端的 76。两者各自图标、双语描述、服务、托盘。render/aside.vue 调 AsideSetup 注册 AppServiceModule 的显隐、busy、群控与开关，30px 图标内距 6，运行态高亮。行点击导航，开关阻止冒泡，src/render/core/ASide.ts 以 path+version 选择，初始加载、任一忙、未选、未安装分别提示。群控仅可见且已选，群停限运行中，传递 interactive。
- FRP02 REUSE。render/Index.vue → src/render/core/Module.ts。soft-index-panel main-right-panel 内 mt-3 单选分段和 main-block，分段间隙2、内距4、按钮高28/内距4×12/字号12，按模块记住页签，无当前版本 checkVersion 强制版本页。客户端顺序为服务、版本管理、代理、配置列表、配置文件、日志。服务端去除代理和列表。ServiceManager 与 VersionManager 静态源、关闭 Brew 和 Port，链接 fatedier/frp/releases。配置、日志独立于进程运行状态。
- FRP03 ADAPT。plugins/frp-shared/service.ts。按模块合并在途请求，结束释放，成功缓存排序结果供安装查询，刷新重取。GitHub releases API 每页100、30秒、宿主代理。非数组失败，过滤草稿、预发布、非 v三段数字、低于 0.52.0、名称或官方完整 URL 不符、非正安全整数或大于 64 MiB。frp_VERSION_darwin_{arm64,amd64}.tar.gz。只在 403/429 走 .atom 去重稳定版前10，15秒并发 expanded_assets/vVERSION 精确相对链接，提取可选 sha256，部分失败保留成功，无版本报错，全部缺匹配且有请求失败抛首错。按语义版本降序，行含主次版本、模块、路径、安装即已下载。
- FRP04 ADAPT。同文件及 src/fork/util/Version.ts。只扫描 AppDir/模块/三段版本/同名二进制，缺目录为空，其他错误传播，本地无最低版本过滤，原 realpath 只验普通文件。模块+版本排他，重复进行中拒绝、已安装幂等、未缓存向官方刷新，禁止信任调用方 URL。120秒、64 MiB、已知长度和摘要必验，进度最高99，私有 .install- 临时区内仅取对应子目录的本模块，0755 原子替换，成功100，失败 exception，最终释放占位并清理。无 link 切换。原版无专属取消接口，迁移核验跨页任务终态、取消清理、过期响应及路径越界。
- FRP05 ADAPT。frp-shared/service.ts → src/fork/util/ServiceStart.ts serviceStartSpawn。启动复验版本和完整 bin，-c 配置路径，工作目录为二进制目录，同步环境，分离进程。归属 marker 为对应安装 bin，不依赖可能切换的 profile。src/fork/module/Base/index.ts 启动前先停、确保 PID 目录可写，登记后才返回，写登记失败仍报告实际 PID。停止须隔离同名外部进程，候选 PID 与名称均核对归属和后代，SIGINT 后严格等待，新快照确认才清登记，查询失败保留现场。BaseDir/模块/模块.log 与 模块-start-error.log 追加，父句柄失败也关闭。不可写 root 普通旧日志在可写父目录改名保留，其他权限错误上报。存活约2秒才报告 PID。早退展示码、信号、本次 stderr 一次。render/Logs.vue 只将主日志交给 module-config > el-card > LogVM 与 footer ToolVM，打开、刷新、清空按 disabled，后端 getLogFiles 返回两份。Log/setup.ts 缺文件禁用、只读首次加载后监听，刷新换监听、卸载释放。原读失败尝试受权读取，macOS 清空写失败直接报错。
- FRP06 REUSE。两 render/Config.vue → src/render/components/Conf/{index.vue,setup.ts}。准备中 loading，失败不可关闭警告。宿主原文编辑器 toml 扩展、ini 高亮，无常用设置、恢复默认。底部定位文件、保存带脏点、载入和另存自定义，Cmd+S，禁用或未变不写。成功后运行中且空闲的当前服务约800ms后重启，失败有界重试、期间新保存续应用。备用文件保存也可能重启当前服务，启动仍取 active。原 fork getRawConfig/saveRawConfig 仍在，空白拒绝、previous 冲突拒绝、未变 false、写后返回是否 active，勿误作现行页面路径。

## 服务端

- FRP07 REUSE。plugins/frps/fork/{index,defaults}.ts 与 render/controller.ts。客户端控制器与后端各自合并准备请求并 finally 清理。frps.toml 普通文件原样留存，lstat 拒绝链接或目录，缺失独占创建。127.0.0.1:7000、token 24随机字节转 hex，面板 127.0.0.1:7500 admin、独立18随机字节密码，console/info、disablePrintColor=true、maxDays=3。已有旧凭据不改，禁止诊断外泄。
- FRP08 REUSE。启动解析 TOML，缺 bindAddr/Port 用 0.0.0.0/7000。仅合法数字 IP 和 1–65535 整数独占试绑并先关闭，冲突指出地址和 bindPort，其他错误透传。模板不能解析、非 IP 或端口不合格交原生程序判定。预检失败不得产生新进程。
- FRP09 ADAPT。render/Index.vue 服务 tool-left 仅 run 且 !running，绿色 20px http 图标、600ms 提示，阻止冒泡、opening 防重。点击重新读取 webServer，解析失败报错，无有效端口提示未启用；空地址、0.0.0.0、:: 映射回环，IPv6 包括号，域名限字母数字点横线，证书和密钥齐全才 https。规范化 URL 交系统浏览器，失败恢复。只验证回环与 URL 生成。

## 客户端

- FRP10 REUSE。plugins/frpc/fork/{index,profiles}.ts、frp-shared/files.ts。每目录串行队列，失败不毒化后续。每次快照排序全部大小写不敏感 .toml 普通文件，解析 configs.json，缺失允许，坏 JSON 或非对象不得静默重置。空目录才建 frpc.toml，127.0.0.1:7000、空 token、console/info、关闭颜色、按语言生成注释。只取现存字符串备注，active 缺失优先 frpc.toml 再首项。initConfig/listConfigFiles 只取启动项，listConfigs 全量。配置与状态同目录暂存 0600，新增硬链接防覆盖，修改 rename，最终回收。
- FRP11 REUSE。新建 trim 补后缀，ASCII 字母数字下划线点横线，拒绝保留设备名、大小写重复和路径穿越。用默认模板，备注 trim 写失败撤销新文件，回滚失败另报。备注清空删除键，同值不写。按快照精确找文件，激活同项 false。最后一个禁删，删 active 改用排序后其他首项，先按需更新状态再 unlink，失败还原状态并区别二次失败。只有 active 改变返回 true。
- FRP12 REUSE。render/ConfigList.vue 和 Index.vue。host-list > toolbar 新建、信息提示 > 无头卡片表格，name 作 key，文件最小240含绿色启动标签，备注180透明输入、焦点绿线、Enter 失焦、trim 不同才存，操作右230 启动/编辑/删除。当前项不可再激活，最后项禁删，删前带名确认，取消无效果。编辑指定文件进入第5标签，按名重新挂载，无名取 active，指定名消失不得回退，离开清名。新建抽屉每次清空，名称后可选备注。
- FRP13 REUSE。render/Proxies.vue。相同结构，添加按钮无 profile 或 busy 禁用。表列名称最小120、类型120、本地地址150、远程112、域名200、操作右120，无值横线，域名逗号空格连接。仅 editable 可编辑，未知类型仍可确认删除，删除前捕获 profile。两表都有空文案、loading。src/render/style/index.scss 的 main-block 与 host-list 各有 20px 8px 20px 0 内距，卡体零内距，工具条 -20/16 上下外距、gap-2.5、按钮左右30、提示600ms。注意工具条样式定义在 ConfigList.vue。两抽屉右侧500px，遮罩不关、关闭销毁，nav 左关闭和标题、右提交 loading，下方滚动 p-3 内 p-5，失败保留成功关闭。800宽验证横向滚动、键鼠焦点、输入法、亮暗及双语。
- FRP14 REUSE。代理抽屉捕获 profile 与原名。名称、五类下拉、本地 IP、并列端口，默认 tcp、127.0.0.1、8080/6080。编辑按行回填，无远端回填6080。http/https/tcpmux 改为vhostHTTPPort、vhostHTTPSPort、tcpmuxHTTPConnectPort 分流提示与每行域名，https 追加证书/私钥输入与18px选择图标。单选含隐藏文件，当前路径，crt/pem/cer/cert 或 key/pem 和全部文件。picking 防重，取消不改，迟到需仍可见且 profile、原名匹配，建议加打开代次。提交清理无关字段。
- FRP15 REUSE。config.ts。名称非空 ASCII 字母数字下划线点横线，本地地址另允许冒号和百分号、空回环。端口整数1–65535。tcp/udp 必有远端且禁域名，另三类必有去空域名、禁空白或 ://，不写远端。tcpmux 仅 httpconnect。证书限 HTTPS 成对，齐全用 proxies.plugin https2http、localAddr IPv6 括号、转义路径、hostHeaderRewrite，无普通本地字段。
- FRP16 REUSE。fork/proxies.ts。读写针对 active，写前重新匹配 profile、重读全文，拒绝无效数组、目标不存在、重名歧义、改名冲突。未知类型或其他插件只能在原文编辑。按单个数组表块增改删，保留换行、邻表及前置注释，保留自定义字段、已有插件扩展与 hostHeaderRewrite。额外字段阻止换类型，自定义插件字段阻止移除插件。表头数量不符或重解析全篇语义与预期不符则不落盘，未变 false。
- FRP17 ADAPT。render/controller.ts、frp-shared/renderer.ts。列表及代理分别合并请求，代理失败清 rows/profile，配置失败记录错误并提示。working 防并发，先等两个读取结束，提交成功提示，最后无论成败刷新所属表再解锁。备注和创建不重启，切换、删除启动项及代理变更仅后端 true 才应用，服务操作中警告稍后重启，已停跳过，重启失败警告且保留文件成功。fork 30秒，敏感 Node 300秒，超时解绑、进度非终态。原版无全局取消，验证重开与晚到隔离。

## 历史回归与交接

git log -- plugins/frp*、git log -S frpc --all -- plugins/frp*、git log -S frps --all -- scripts/renderer-operation-boundaries-test.ts 及逐提交 diff。7f60a15e 引入两插件。frpc/tests/config.test.ts 四例覆盖反斜杠路径和 IPv6、单引号注释多行域名、服务端回环和每次独立凭据、修改保留 transport.useEncryption 与 visitors 原文。profiles.test.ts 两例覆盖旧 office 备注和删除回退不改原文、并发删除一成一败且穿越失败后队列仍可创建。26dc6d46 加 lang.test.ts，en-US、zh-Hant、zhhant、es 回退，标题、校验、生成注释及确认插值。原服务端有中文硬编码，迁移补双语。

17206b68 删除 frpc 页面私有 rawGeneration、loadRaw/saveRaw 路径，最后含该实现 e75432e22dc567af9b678d9bc9c74edac7935b30。新增 scripts/renderer-operation-boundaries-test.ts 796–800 要求宿主 Conf、file、loadConfigs，禁独立输入、IPC、直接写盘和重启。635 起还要求页面走 reactiveBind controller，无直接 IPC/重启/外开。检查 plugins/frpc/tests 和上述脚本全历史未发现被删 FRP 专属测试断言。共享 ServiceStart.ts 的 86ff55af 与 c1e56ebc 纠正早退诊断，scripts/service-start-diagnostics-test.ts 覆盖静默退出7、退出2当前消息仅一次、多字节旧新隔离、SIGTERM、ENOENT 和存活 PID，Linux helper 分支不适用。

待与主清单交换并核实差异。后审需真实入口、同状态截图、失败回归与本地进程回收证据。

## 交换核对

独立提取完成后读取[主清单](../modules/frp-plugin.md)。按表格自上而下，第1行对应 FRP01–02，第2行对应 FRP03–04，第3行对应 FRP05 与 FRP10 文件边界，第4行对应 FRP07–09，第5行对应 FRP06、10–12，第6行对应 FRP13–16，第7行对应 FRP17，末行对应七项原测试。主清单已反向引用上述逐项细节。追加的本地受管布局、取消与缓存、监督进程、防链接逃逸、修订冲突保护、停用回收属于 ADAPT，后审需验证这些增强仍保留原配置与版本可见性、启动目录、切换后归属和落盘后的独立失败反馈。

交换发现 FRP09 的定位歧义，已回传。复核 src/render/components/ServiceManager/index.vue 第 3–19 行，tool-left 在卡片头部标题、自定义目录之后，与右侧刷新同排，存在任一稳定运行版本时显示一个面板按钮。FRP06 以宿主编辑器为准，备用配置保存后可能重启；FRP16 中未知插件的编辑禁用与可确认删除应分别验收。历史脚本的额外结构和故障断言按上节补足。

已复读修订后主清单第4行，面板定位已更正。独立前置源码审查通过，可进入实现。实机、视觉、失败路径与实际 diff 仍待后审。
