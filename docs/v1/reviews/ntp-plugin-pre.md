# plugin.ntp-server 独立前审 · macOS

原版 ../FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，工作树干净。本仓开始于 7a782c14。首轮只查原版及 ui-reference，未读主清单。下列相对路径以原版 plugins/ntp-server 为起点，共享路径以原版根为起点。状态为待交换核差。

## 证据与历史

- git log --all -S 'ntp-server'、插件目录历史与删除过滤显示 e88ef474 新增整包及 renderer 边界测试，36928c5e 更新 registry。没有发现被删除的 NTP 专测。plugins/registry.json 官方 0.1.7 的 artifact.url 为空。本地 dist/plugins-release/ntp-server-0.1.7.flyenv-plugin 的 SHA-256 实测为 7fd5232d9e2b6fe7cc7f951012fe9ab7bc60ba264151a96ae6c04777bfb84e1b，与 registry 相同。插件包与运行时下载的服务 ZIP 分别校验。
- 885e2c2b 删除的共享回归最后见父提交 043533fa，scripts/plugin-system-test.ts 43–99、167–173 覆盖归档入口、隔离加载和热更新，scripts/plugin-manager-test.ts 251、548–552 覆盖禁用后 fork 不可见、卸载先停止再移除。沿用宿主相同结果，原版 Node import 实现随平台适配。
- 86ff55af、c1e56ebc 的 src/fork/util/ServiceStart.ts 及 scripts/service-start-diagnostics-test.ts 130–159、182–185 确立早退码、信号、当前 stderr、旧日志保留、中文行不重复、ENOENT 和返回存活 PID。另有 NTP 专属 stdout 增量补充。
- 已在固定原版运行 node --import tsx --test plugins/ntp-server/tests/config.test.ts，6/6 通过。只读执行 scripts/renderer-operation-boundaries-test.ts 第 618–632 行，10 个断言通过。未启动服务，未改主机设置和时间。ui-reference 下按文件名未找到 NTP 专图，视觉验收仍需同状态原版对照。

## 逐项行为与验收

| ID | 处置与证据 | 可观察结果 |
|---|---|---|
| NTP01 | ADAPT plugin.json、render/Module.ts、aside.vue、src/render/core/ASide.ts | apiVersion 1，ntp-server，NTP Server，other 72，clock.svg，服务、托盘、侧栏、群组可用。行导航，开关阻止冒泡。隐藏偏好、当前版本运行色、未初始化、无版本、未选择及任一版本忙的禁用状态随宿主。启停、更新、禁用、卸载沿用宿主审批与回收，禁用后无旧入口。 |
| NTP02 | ADAPT render/Index.vue、src/render/style/index.scss 244、331、light.scss、dark.scss | soft-index-panel main-right-panel 下 mt-3 分段依次服务、版本管理、配置文件、日志，main-block 条件挂载，AppModuleSetup 保存页签并 checkVersion。按原版最小宽度以上、中英明暗核对，保留插件 lang 与宿主共享词典。 |
| NTP03 | REUSE ServiceManager/index.vue、fork/index.ts installedVersions | 复用服务列表刷新、当前选择、路径、备注、启停重启状态。只扫描 AppDir/ntp-server/<三段数字版本>/ntp-server-darwin-<架构>，目录不存在返回空，其余读取错误上报。检查实际文件，版本降序，离线无需远端目录。_linkVersion 直接成功，无新全局链接、系统探测或构建流程。 |
| NTP04 | REUSE VersionManager/static、core/Module/ModuleStaticItem.ts、util/Version.ts | 仅 Static，隐藏 Brew 和 Port，链接 https://github.com/xpf0000/ntp-server/releases 。刷新、复制行 URL、下载进度、安装后复扫、已装行走共享删除对话框。删除版本与卸载插件分开，README 的 server/ntp-server 数据与日志跨重装保留。 |
| NTP05 | REUSE fork/release.ts、fork/index.ts fetchReleases、src/fork/util/OnlineVersionFetch/base.ts 130 起 | GitHub xpf0000/ntp-server 稳定发布，排除草稿、预发布、前导零等非法版本，只去单个小写 v。macOS arm64 或 x64→amd64 的 ntp-server-darwin-ARCH.zip，精确文件名、uploaded、原 tag 的规范下载 URL、sha256: 后 64 十六进制忽略大小写。坏行单独跳过。共享 helper 按三段分组、检查 URL 可用性、每组取一条降序，展示 mVersion 为前两段。 |
| NTP06 | ADAPT render/Module.ts、src/render/util/Brew.ts 50 起、fork/index.ts | 淘汰 0.1.0 固定目录缓存 fetchVerion-ntp-server，保留现有缓存优化。原版非空结果一小时缓存，命中重判 downloaded、installed。并发目录请求合并且终态释放，安装只信后端版本映射，可重取。拒绝前端覆盖 URL、目录、摘要或 bin。 |
| NTP07 | ADAPT fork/index.ts installSoft、installRelease | 已装幂等，未装同版拒重复、异版并行。Cache/<version>-<archive> 命中重验 SHA，失配重下，代理、120 秒、32 MiB、进度封顶 99。下载失败或校验失败无安装，保留真实缓存状态。临时同级 .install- 解压，检查根可执行文件、0755、写缓存、rename 发布，允许旧空目录，保护非空目录。成功 100，失败 exception，清临时与锁可重试。 |
| NTP08 | ADAPT fork/index.ts initConfig、getSettings、render/settings.ts | 首次打开配置或启动，在 BaseDir/ntp-server/config.json 以 0600 临时文件独占发布，竞争 EEXIST 保留已有内容，清理临时目录。读取提示只读已保存配置。两个请求各自去重，30 秒超时、终态释放，配置准备失败显示错误与重载。 |
| NTP09 | REUSE config.ts、tests/config.test.ts | 默认 real、0.0.0.0:12300、记录请求、开启上游 time.cloudflare.com、time.google.com、pool.ntp.org，api.enabled 缺省 false。解析去首 BOM，仅 JSON 对象，保留未知顶层、各子对象和已有 api.enabled。切换删除不适用 offsetSeconds、frozenTime。缩进两格加末尾换行。 |
| NTP10 | REUSE config.ts、render/Config.vue | host 去空白，限原 ASCII 单词字符、点、冒号、百分号和连字符，拒绝单个冒号，裸 IPv6 写方括号，回读去括号，空 host 的 :port 读作 ::。端口输入只收数字且整数 1–65535。上游输入中英文逗号转行、去空白空行，只有 real 且开启同步时强制非空。 |
| NTP11 | ADAPT render/Config.vue、src/render/components/Conf/{index.vue,common.vue,setup.ts} | 默认原文，按模块记忆常用或原文，共用 JSON 草稿、打开、保存、导入和另存，隐藏载入默认。进入常用从编辑器当前内容生成表单，非法对象提示且保留原文。编辑有效才同步 setEditValue，非法字段不覆盖上次有效草稿。原版原文保存直写，无额外全文件严格校验。 |
| NTP12 | ADAPT Config.vue commonSettings 与模板 | 常用卡片按模式、监听地址、端口、记录请求、上游同步、上游列表排序，显示帮助，无额外启用开关。后两项只在 real 展示，列表另要求同步开启。grid 2 列，lg、xl、2xl 为 3、4、5 列，gap-4。非 real 追加跨两列卡片，底部恢复实时。 |
| NTP13 | ADAPT Config.vue presets、frozenDate、config.ts parseFrozenTime | offset 整数 ±2147483647 秒，预设依次 +604800、−7200、+31536000。frozen 无有效值初填当前时间，日期时间选择器不可清空，标明当地时区。合法日历日期和时间、必需 Z 或 ±hh:mm、可选 1–9 位小数秒，写 UTC 毫秒 ISO。原版隐藏 invalidFrozenTime 提示，保留最后有效编辑值。 |
| NTP14 | ADAPT Conf/setup.ts 136–181、render/Index.vue | 无变动、禁用、写失败不重启。成功写入后只针对正在运行且非忙的对应版本由共享层延迟 800ms 重启，失败最多两次尝试，重启期间再保存需追赶。已写配置在启动失败时保留。页面无直接 IPC 或 restart。 |
| NTP15 | ADAPT fork/index.ts _startServer、ownedProcessMarkers 与 ServiceStart.ts | 重新检查受管版本和 bin 精确匹配，独立参数 -config 与配置路径，cwd 为二进制目录，追加 ntp.log 和 ntp-start-error.log。原版默认 2 秒早退观察、PID 回报。沿用既有监管模式，以配置路径和受管进程判归属，停止不得误伤同名进程。失败只补本次 stderr 和从启动前偏移读取最多 8192 字节 stdout，含占端口诊断，返回可重试状态。 |
| NTP16 | ADAPT Index.vue #tool-left、lang/{zh,en}.ts | 仅首个 run 且非 running 版本可见使用方法，绿色 http 图标、600ms 提示。先开 min(560px,92vw) 弹窗再读保存值，失败提示查配置，0.0.0.0→127.0.0.1、::→::1，其他原样。地址与 UDP 端口可选择，保留局域网及标准端口 123 说明。运行版本变化关闭，丢弃迟到结果。 |
| NTP17 | REUSE Logs.vue、src/render/components/Log/{index.vue,setup.ts,tool.vue} | 默认服务日志，可切启动错误。监听变化、切换与卸载释放，打开所在目录、刷新、清空当前文件、文件缺失禁用。任一版本忙转全部空闲时重建查看器，首次启动新建日志可见。 |
| NTP18 | ADAPT README 与上述调用链 | 后验用隔离目录和回环 UDP 实测真实预编译服务，real 无上游时可报告未同步，offset 持续走时、frozen 固定；保存重启、冲突端口、停止释放、跨重装与旧进程清理分别留证。只模拟客户端收到的时间，禁止修改主机时间、系统同步设置或替用户绑定标准端口。 |

待主清单核差，尚无实现或视觉通过结论。

## 交换核差结论

已复核 [主清单](../modules/ntp-plugin.md) 修订版。首轮将数据目录写作 cwd，按 ServiceStart.ts:506 更正为二进制目录。8192 字节上限属于 stdout，stderr 为共享当次增量。主清单已采纳上述 NTP01–18，补明三段分组可达性、异版并行、缓存重判、默认原文、保存触发边界与重试、标准端口提示和页面断言。补查 OnlineVersionFetch/base.ts:47，urlExists 使用 HEAD，禁止自动跳转，2xx/3xx 均可。已装行删除遵循 63e1377a 的共享 ServiceManager/delDialog.vue，展示目标和备注，可打开目录，只有受管目录通过身份校验才允许输入 Force Delete 确认，参见 scripts/version-delete{,-ui}-test.ts。原图标 30 点外框、6 点内边距，主清单 18 点按内容区计。

**独立前审通过。** 未发现仍需阻断开工的遗漏。安装、服务、交互、截图与回收仍须后验，本次只运行前述原版纯测试和边界断言。
