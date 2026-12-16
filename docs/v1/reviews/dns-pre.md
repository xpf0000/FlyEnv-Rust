# DNS Server 独立盲前审 · macOS

dns_pre 以相邻 FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 为准，原版工作区前后干净。FlyEnv-Rust main feb56bd418836531f9a47074262bb0ba606c87bf 有并行工作。本轮独立调查未查阅新版 DNS 清单或实现，只读原版源码、锁定依赖、历史变更和测试。未联网、启动应用或服务，未读写真实系统 hosts、网络设置和用户配置。以下为待交叉核对的验收依据。

## 入口和消费者

- DSP01　`src/render/core/AppModules.ts` 通过 glob 收集 `components/DNS/Module.ts`。路径 /dns，dnsServer 分组，dns2.svg，DNS Server，顺序 15。同组 Numa 顺序 1，有独立服务和版本能力。DNS 只有 isTray，未声明 isService。侧栏 `DNS/aside.vue` 按 showItem.dns 不为 false 显示，图标 30×30 内距 5，运行标记，行点击导航，ServiceSwitch 阻止点击冒泡，处理中加载并禁用，89f834c4 引入共享控件和禁用提示。状态应从同一 DNS 所有者读回。
- DSP02　`Aside/Index.vue` 199、459–475、556–656、790 和 `Aside/groupService.ts`、`StartupGroup/class/StartupGroupRuntime.ts` 125 共同决定范围。虽然专用 aside 实现 groupDo，实际组入口按 isService 过滤，DNS 不进一键组或启动组候选。托盘包含 DNS 和运行图标状态，`main/ui/TrayManager.ts` 以 disabled、running 决定菜单能否触发 switchChange。原版侧栏只看 fetching，托盘沿用 `core/ASide.ts` 的版本禁用条件，空 installed 占位可能令菜单一直禁用。记录此差异，不要为此引入安装流程。
- DSP03　`render/store/brew.ts` 的 1.0 与 aside 的空 installed 都是兼容占位。`main/core/HomebrewOperationCoordinator.ts` 明确排除 DNS。`scripts/homebrew-upgrade-{admission,lifecycle}-test.ts` 覆盖独立服务不阻塞准备、无版本启动。`test/mcp-tool-metadata.test.ts` 17、31、33、57 要求排除 DNS 生命周期、版本查询和可执行信息。c9264299 后端 getConfigFiles 返回 DNS config、DNS default config，getLogFiles 为空。没有软件构建、软件安装、版本表、独立日志文件页，也不负责变更客户端 DNS 设置。

## 组件及交互

- DSP04　`DNS/Index.vue` 直接按 soft-index-panel、main-right-panel、mt-3 单选组、main-block 转写。仅服务和配置文件两项，AppModuleSetup('dns') 初始 0，应用内记忆切换，子页 v-if 重建。共享 `render/style/index.scss` 244–325 规定按钮高 28、字 12、内距 4/12、组间距 2、组内距 4、圆角 8、选中主色和键盘焦点。外层内容内距 20/8/20/0。
- DSP05　`DNS/service.vue` 1–74 与 index.scss 390 起、2452，light.scss 317、dark.scss 508。服务页左右内距 18。顶部 DNS IP 居中、字 26、上距 24，标题右距 20，运行绿 #01cc74。读取 dns.json 有非空且非 0.0.0.0 的 bind 时显示固定文本，否则多 IP 用宽 200 的下拉，零或单 IP 用文本。问号 17，左距 20，悬停 800ms，提示最大 50vw 并保留换行。中英 `host.dnsInfo` 讲解局域网客户端设置、测试、恢复，插值取 selectedIp 或 ip，原版固定 bind 与提示可能不一致。原版 Node 提示与内置服务的实际依赖应分开核实。
- DSP06　内层 main-block 上下内距 30/20，卡片铺满，头部内距 13/12，正文无内距。左侧空闲 play 21，运行 stop2 21、间隔 20、icon_refresh 23，忙时只显加载。右侧清空走 68962eea 的 common.action.clear。固定虚拟表头、行高均 60，host 小写、IP Address、TTL 三列宽 300/240/120，首列标题和内容左内距 24。每个答案一行，最新在前，`DNS/dns.ts` 的 App_DNS_Log 截至 1000 行，清空只清当前列表。监听只注册一次，离页不断服务，切页、重开页面不重复订阅。验空表、长域名、多答案、滚动、清空后新请求、重复启停、中文深色与英文浅色。ui-reference 未找到文件名含 DNS 的图，同状态原版截图待隔离复拍，主窗只验 800 及以上。
- DSP07　`DNS/Config.vue` 使用共享 `Conf/{index.vue,setup.ts,common.vue,commonItem.vue}`。f328799d 修正类型 dns、扩展 json、常用设置。底栏按原文/常用、打开、保存含脏标记、载入默认、载入自定义、另存顺序，默认文件缺失时禁用载入默认。原文支持 Cmd+S。常用页单张 bind 卡，复选框决定键存在与否，问号提示 Bind IP Address，下拉首项 0.0.0.0 后接本机 IP。深度监听 500ms 后合并编辑缓冲区并两空格缩进，保留未知键，关闭时删除 bind。注意快速保存、切页时的迟到写入，解析失败保留原文，文件变更避免覆盖。保存不会触发版本服务自动重启，重新启动后才读取新绑定。

## 数据、服务与终态

- DSP08　`fork/module/DNS/index.ts` 38–69。进入服务页首次 init 或配置页缺文件时初始化 BaseDir/dns/dns.json 和 dns.default.json。已有当前文件即返回，不能覆盖用户改动。默认 bind 为 0.0.0.0，resolveIP 中 phpmyadmin.test 指向 127.0.0.1。原版 Lang 为 zh 时 resolveServer 依序 223.5.5.5、119.29.29.29、180.76.76.76、114.114.114.119，其他为 1.1.1.1、1.0.0.1、8.8.8.8、8.8.4.4。区分侧栏先启动未访问服务页的情形，start 本身在无文件时只用空映射、默认绑定和解析器自身默认。覆盖并发初始化、默认文件单独缺失、半写入、非法 JSON 和权限失败。
- DSP09　`render/util/NodeFn.ts` → `main/core/AppNodeFn.ts` 214 → `shared/network.ts`。过滤内部和非 IPv4，物理优先于虚拟，保留 utun、bridge、awdl 等虚拟候选。各组内按 192.168/16、10/8、172.16–31、其他普通地址、100.64–127、其他 172、169.254、127 的次序。getIP 每次挂载选择首个物理或第一项。选择只改界面与帮助，未发送给服务。监听地址来自 bind。站点应答另由启动时 getPrimaryLocalIPAddress 取首选 IPv4，无候选回退 127.0.0.1。三者需分别断言。
- DSP10　`fork/module/DNS/index.ts` 71–181、`fork/Fn.ts` 310、`fork/module/Host/UnixHosts.ts` 7、`shared/{siteRuntime,PlatFormConst}.ts`。初始 resolveIP，按查询触发最多每 60 秒读取一次 /private/etc/hosts，原版走受限 host.readHosts。系统映射中 ::1、127.0.0.1、localhost 转本机首选地址，其他有效 IPv4 保留。站点名与逐行 trim、去空去重的别名映射到本机首选地址，启动成功即同步，站点变化替换，停止解绑。预期同名优先站点、系统、配置，精确键优先于通配。07609044 引入实时同步，c7be4c1e 处理 alias 缺失，072bd1b2 与 `render/App.vue` 139 确认先加载站点。DNS 自身只读，系统 hosts 写入及清缓存属 Host。
- DSP11　c2ca0e94 的通配候选按 *.www.xxx.test、*.xxx.test、*.test 由长至短，含原版对根域尝试 *.根域 的语义。原版 find 返回键名并误当地址，须验证实际 A 记录取映射值。另有 initHosts 未 await 导致首次外发、本轮覆盖顺序不稳，Object.assign 累积导致删除站点或系统条目残留，lastTime 跨重启导致短期漏读，空格拆分漏制表符与行尾注释。分别保留各来源快照，失效后重建，拒绝旧代次覆盖。验首查、并发、同名冲突、别名删除和更名、跨 60 秒刷新、短时重启、读取失败，避免本地域名因异步竞态发往上游。
- DSP12　`fork/module/DNS/index.ts` 130–249 及 yarn.lock 锁定 dns2 2.4.0 的 server/dns.js。createServer 只开启 udp，listen 仅遍历已创建的 server，实际监听 UDP 53，未启用 TCP。取首个问题，本地回答 A、IN、TTL 60，复用请求对应响应。上游是 tangerine 1.6.0 的 resolve(name, 'A', {ttl:true})，按地址和 TTL 逐条返回并记日志。依赖 index.js 358–430、1040–1168、1446、1578 起使用 HTTPS GET /dns-query、DNS 消息编码、按序上游与失败重试、内存缓存、小写类型与域名键、剩余 TTL、最长 86400 秒，默认上游 1.1.1.1、1.0.0.1。空结果和异常回复空答案，不伪造成功日志。验证上游变化后的缓存隔离、取消迟到回复、异常包和无问题请求。其他记录类型、TCP 服务、系统 DNS 接管均无对应产品入口。
- DSP13　`fork/BaseManager.ts` 528、`main/core/{ForkManager,ForkWorkerPolicy,ServiceProcess}.ts`、`fork/module/DNS/index.ts` 251–277。专用所有者持有监听资源，监听完成才算成功，运行期间不被闲置回收。f84aed13 必须等待 close，失败保留实例可重试，进程标识仅用于登记清理，不得终止宿主或外部占用者。原版 dnsStop 的 renderer 未检查失败码，不能沿用误报。覆盖重复启动、外部占用、拒绝绑定、停止失败、停止后立即重绑、重启先停后启、窗口关闭及晚到响应。实测优先临时数据根和显式回环绑定，区分测试高端口与正式 53 的实际证据。

## 已删除断言和证据边界

通过 git log --all -S 跟踪 initAppHosts、checkWildcardDomainMatch、getDedicatedServiceTransition、buildSiteHostnames 和服务登记，并核对各提交 diff。885e2c2b 删除前最后版本 043533fa 的 `scripts/dns-renderer-test.ts` 要求 alias 缺失仍返回主名、无不安全直接 split。`scripts/fork-service-worker-policy-test.ts` 与 `scripts/fork-item-idle-restart-test.ts` 147–159 要求只有成功启动固定专用 worker，只有成功停止解除固定并安排 10 秒闲置回收，失败、进度码 200 和 initConfig 均不改变固定状态。Rust 监管按同等资源生命周期验证。以上均为源码断言，未执行测试。后审还需原生 UI、真实 UDP、上游及失败恢复证据。
