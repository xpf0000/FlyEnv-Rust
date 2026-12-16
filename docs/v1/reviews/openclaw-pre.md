# OpenClaw 独立盲前审 · macOS

独立 reviewer openclaw_pre，2026-12-16。只读相邻原版 master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，git status -sb 干净。目标仓库 main b007f9bcb7c7f39778ae0680653a625a3640ef0a，已有 Hermes 等工作区变动。未查主清单或目标实现，未运行产品、历史用例、网关命令或账户操作。本稿是源码调查与后验输入，待对照主清单和处置。macOS 以外仅保留公共解析器的历史文本用例。

首个区分性断言为点击版本行的更新，终端出现一次 openclaw update，完成后仍停在终端，确认时才刷新版本及网关。将唯一成功标识从 RPC 切到 Connectivity 时依然要显示运行中及本地 Dashboard。

下文 R 指 src/render/components/OpenClaw，F 指 src/fork/module/OpenClaw。R/setup.ts 持有模块级 reactiveBind 单例，IPC app-fork:openclaw → src/fork/BaseManager.ts 614–619 延迟实例 → F/index.ts → src/shared/child-process.ts 的 EnvSync.sync + macOS /bin/zsh。交互另经 src/render/util/XTerm.ts → src/main/core/NodePTY.ts。以下策略是给迁移方的建议。

| ID | 依据与 owner | 实际语义、正负验收与边界 |
|---|---|---|
| OCL1 | REUSE R/Module.ts、aside.vue、ASide.ts、Aside/Index.vue、groupService.ts | AI 组 openclaw，OpenClaw 图标 30、padding 5。asideIndex 2，实际同组按 typeFlag 排序。showItem 非 false 可见，行点击 /openclaw、当前高亮，重复点击不重进。isService 和 isTray 均 false，虽注册 AppServiceModule/groupDo，正常旧一键组与托盘服务列表排除。全局 trayIsRunning 聚合仍看 AppServiceModule 的 running，不要新增独立托盘项或接管退出。 |
| OCL2 | ADAPT R/ASide.ts、aside.vue、Aside/ServiceSwitch.vue | 侧栏挂载 init，开关点击阻止导航，与正文共享 gatewayRunning 和忙碌。禁用提示优先级为版本表未初始化、loading、未装 CLI、未装网关，右侧延迟 400ms。89f834c4。原版 el-switch 同步 emit update:modelValue 和 change，setter 与 switchChange 均请求切换，状态异步更新有重复调用风险。单击只发一次，重复操作互斥。 |
| OCL3 | REUSE R/Index.vue、src/render/core/Module.ts、R/Service.vue、src/render/style/index.scss 244/2656 | 仅服务和配置文件两个顶层 mt-3 分段键，默认 0，AppModuleTab 会话内按模块记忆，v-if 卸载子页。version-manager 全高卡片 body 无 padding。正文优先终端，再非忙时 CLI 缺失，再非忙时网关缺失，再双安装表单，最后 loading。两个缺失页各自 p-5、说明与 mt-5 安装钮，切勿合并。已装时刷新保留表单并展示忙碌按钮。 |
| OCL4 | ADAPT R/setup.ts init、F/index.ts checkInstalled/getGatewayStatus | 刷新按钮 loading 或 installing 时禁用，loading 旋转。并行 openclaw --version 与 openclaw gateway status，等两者收尾。按同步环境 PATH 找 CLI，两个命令均合并 stdout/stderr，临时文件 finally 移除，退出成功的非空 trim 全文为版本，无 semver 门槛。原版非零当空、IPC code 非零不覆盖旧值。应区分缺失和执行异常，独立保留另一端成功，旧响应不覆盖新状态。无版本列表、后台轮询或长期缓存。 |
| OCL5 | REUSE + ADAPT F/status.ts、F/index.ts | 精确区分 RPC probe: ok 与 Connectivity probe: ok，任一为 running，两种 failed 任一为 isStopped，布尔值独立，视图只看 running。isInstalled 为既无 Service: Scheduled Task (missing) 又无 Service: systemd (disabled)，或 running。Dashboard 取首个含 Dashboard: 的行移除前缀并 trim。8363ce65、ec122bef。注意空串及 macOS LaunchAgent 未加载均被旧解析器判 installed=true，未明确 failed 也显示停止。记录异常或无状态时的适配，不能用 Runtime、端口或进程片段冒充成功，勿因此隐藏专用安装分支。 |
| OCL6 | ADAPT R/Service.vue header、setup.openURL | 左侧 OpenClaw、官网 https://docs.openclaw.ai/，仅 running 且 dashboard 非空显示第二个绿色链接，图标 20px、左距 10px、提示 600ms，右侧刷新。命令 openclaw dashboard 另走 PTY。重扫可换 URL，拒绝任意命令协议。旧 start 只设 running，不回填新 URL，建议应用最后一次确认的状态。 |
| OCL7 | ADAPT R/setup.installOpenClaw、NodePTY.ts | CLI 缺失专用安装，currentAction 为 openclaw install；按 Server.Proxy 传入代理环境，再走官方 curl -fsSL https://openclaw.ai/install.sh 管道到 bash，send(false) 后等 1000ms 才 installEnd。代理值按环境传，下载或脚本错误不得假成功。无自行构建、无通用版本管理。 |
| OCL8 | ADAPT R/setup.installGateway、NodePTY.ts | 网关缺失专用按钮依次通过交互 PTY 发 sudo openclaw gateway install --force、launchctl bootstrap gui/$UID ~/Library/LaunchAgents/ai.openclaw.gateway.plist、openclaw gateway status --deep。870ff25a、318f9565。macOS 用 && 串接，拒绝提权时后两项不执行，第二步失败时保留第一步副作用且不重复安装。仅用户显式发起，测试使用替身。与命令组普通 openclaw gateway install 共用刷新键但实际 argv 不同。 |
| OCL9 | ADAPT F/index.startGateway、R/setup.startGateway | 播放键和侧栏均先发 openclaw gateway start，无论其成败再尝试同一用户 launchctl bootstrap，不经过专用安装或 Helper。等 3 秒读状态，未成功再等 3 秒重查，首次运行即结束。两次未运行显示 common.gateway.startFailed 或实际错误并解锁。覆盖 start 非零但复查成功、首次失败后二次成功、始终失败。d4892f75、976f4099、494c7bfa。 |
| OCL10 | REDESIGN F/index.stopGateway、src/shared/Process.ts、StopProcessList.ts、R/setup.stopGateway | 停止先发 openclaw gateway stop，成功才借共享快照查首个含 openclaw-gateway 或同时含 openclaw、gateway、--port 的命令，ProcessPidsByPid + ProcessKill(-9) 清残留。无列表或无匹配仍成功。后端错误会 reject，UI 忽略 code 强置停止。原逻辑可能误伤同名或复用 PID，保留既有监管边界与状态复核，禁止靠子串杀进程。实测拒绝、残留、无关进程存活、状态未知与失败后可重试。若仍需快照复用共享缓存，避免每模块另扫。 |
| OCL11 | REUSE R/Service.vue 表单及 command.json | p-5 顶标，版本 + ml-3 更新链接、网关状态（运行 #01cc74）、忙碌或 20px 播放/红停止、Action 余高独立滚动。14 个可同时展开分类，初始仅 common.category.basicInfo，重新挂载恢复默认。标题 14px/500，内容下距 10，按钮 12px padding 6×12、间距 8 换行，原命令标签不翻译，顶部说明提示 500ms。顺序和数量为 basicInfo 8、configuration 8、gateway 14、agents 8、browser 12、channels 8、nodes 11、models 8、skills 3、system 12、sessions 4、backup 5、plugins 6、other 12。 |
| OCL12 | REUSE + ADAPT R/setup.doAction、XTerm.writeToNodePty | 119 唯一标签，43 个 needInput 只预填标签和一个尾空格，不加回车，用户自行补全，原页仍为取消。其余 76 个按原值即时发送一次，含交互命令，保留 -- 参数和 sessions --active 120 等。用固定清单校验，拒绝任意跨桥字符串。测试预填如 config get，直接如 help。插件、设备、技能、会话、日志仅命令项，无额外业务页。 |
| OCL13 | REUSE R/setup.updateOpenClaw、taskConfirm、needRefreshActions | 版本行与 backup 类更新走相同 openclaw update。任务结束后确认才释放并对 openclaw install、gateway install/uninstall/start/stop/restart、update 刷新两探测。update status、update --dry-run、doctor --fix、uninstall 和普通命令未标刷新，取消不走确认刷新。2db12182、ec122bef。 |
| OCL14 | ADAPT R/Service.vue 生命周期、R/setup、XTerm、NodePTY | 单例 installing 拒绝重复任务，nextTick 挂载终端，运行中页脚取消，完成后确认。切配置或其他模块仅卸载视图，回原页挂同一 PTY 与历史输出，不重发。取消 stop 后销毁，退出和重开须隔离旧代回调，保留已有副作用。旧 send(false) 失败可能等不到 END，取消回调也可能销毁新终端，应明确失败终态并允许回收重试。 |
| OCL15 | ADAPT R/Config.vue、F/index、Conf/index.vue 与 setup.ts | gateway status 返回当前用户 ~/.openclaw/openclaw.json，即使 CLI 缺失也可查看已有文件。无 common/default 开关、无加载默认，文件不存在显示 configNotFound 且只读。Finder 定位、保存及 Cmd+S、加载自定义（显示隐藏，超过 5 MiB 失败，仅更新编辑器）、另存 JSON，可取消。未变不写，非服务不重启。旧组件语言默认 ini、另存默认 apache-custom.conf 属共用遗留，适配应记录。覆盖权限、外部修改、输入法与取消。 |
| OCL16 | REUSE F/index.getConfigFiles、Base/listConfigFiles、src/main/core/MCPTools.ts 和 mcpToolMetadata.ts | 内部清单 macOS 有上述 JSON 和 ~/Library/LaunchAgents/ai.openclaw.gateway.plist，Base 附 exists，日志空。c9264299。MCP_QUERYABLE_FLAGS 不含 openclaw，公开 list_config_files 和 list_log_files 先 assertQueryableFlag 拒绝。不要增加 plist 编辑页、日志页、MCP 可查询标记或版本管理入口。 |

## 回归来源和复拍建议

在原版执行 git log -- src/fork/module/OpenClaw src/render/components/OpenClaw、git log --all -S'parseGatewayStatus'、git log --all -S'needInput' -- src/render/components/OpenClaw、git log --all -i -G'openclaw' -- scripts test package.json 和相关 git show。读取删除前 043533fa41973ca81e9bb3863a99314fb637bbe3（885e2c2b^），三个 scripts 文件均由 885e2c2b 删除。

- ec122bef 的 openclaw-service-test.ts 同时断言旧 RPC 与 2026.7.1-2 Connectivity、connected-no-operator-scope 文本返回 true/true/false 和 http://127.0.0.1:18789/，两种 failed 置 isStopped，更新入口、方法及 needRefresh 缺一不可。
- 41722017 的 openclaw-command-i18n-test.mjs 校验 backup 类五项 create、verify、update、update status、update --dry-run 对应 openclaw.cmd.backupCreate、backupVerify、update、updateStatus、updateDryRun，所有分类和描述键均需在语言包存在。00e7263f 引入 needInput，68962eea、4d6bb6e0 迁入 common。迁移至少逐项断言中英文，避免漏掉 common.gateway.category 和 common.value.other。
- 7c23438a 的 stop-process-list-cache-test.ts 对 OpenClaw 有 StopProcessListFetch 源码断言，共享缓存并发单次、成功后 350ms 到期、失败不缓存、空列表缓存、请求超时 10000ms。96a8f0bf 强调停止错误传播，f84aed13 共用进程树避免复用 PPID。若新实现直接委派 CLI 且没有快照，说明消除扫描及如何确认残留和失败。

原版 Vue 同态复拍建议涵盖中英文、浅深色、有效主窗宽度、侧栏折叠和展开、双缺失分支、更新前后、延迟启停、Dashboard 有无、各分类、预填、跨页重挂、确认与取消、配置存在和缺失。使用受控替身验证安装权限路径、首错短路和迟到回调，真实系统与替身证据分列。仅查源码与历史断言，未执行视觉或命令验收。

## 主清单复核

OCL1–16 已纳入[主清单](../modules/openclaw.md)。独立复拍补充两个会改变实现的结果。原版版本行传入自动解包后的 DOM，切页返回后读 undefined.value，其他命令后可能读 null.value，未能进入 PTY。保留旧测试断言的入口和刷新意图，改由命令组同一受管任务执行。原版展开侧栏切换会提交两次，仅保留一次预期操作。OCL5 旧解析器空输出仍算已安装，保留有输出时的兼容规则，空输出、命令失败与明确缺失要区分。OCL10 排除子串匹配后强杀无关进程。OCL16 记录内部清单与实际可达边界，未授予 MCP 新权限。后审须复核真实实现和这些差异。

前置范围审查结果 APPROVED。openclaw_pre 已复核主清单、差异和 60 帧原版校验。配置页须保留导入、另存、快捷保存及 5 MiB 限制。运行态不得从版本缓存读取。
