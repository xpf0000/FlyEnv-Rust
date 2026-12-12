# macOS 语言项目行操作独立后审

**APPROVED**。审查人 `/root/consul_post`，行为 `language.project-rows`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。独立工作树基于 `7aad033` 合入 `f903ba9`。依据[项目行前审](project-and-service-rows-pre.md)、[终端前审](project-terminal-pre.md)及[先前后审](project-and-service-rows-post.md)，本次核实 P2 的目录移走后停止、登记目录打开、排序和一次性普通终端派发，以及 P1、P3 的存档端口读取。P2 所列修复通过。复核 7d1ce85 后，端口读取差异已消除。

## P1、P3 端口读取复核通过

独立树合入 `7d1ce851add4c4e41400f94b1959bc8641ef5108` 后，对照原版 `ports.ts` 的 inspectProjectPorts 和新版 `Snapshot::result`，重跑前次失败的临时探针 review_equal_numbers，并增加两组对照。只读解析先核对数值是否在 1 至 65535 之间且无小数部分，合法整数的表单文本不再携带小数点。下表中 0 是读取时表示无效端口的值，不生成链接。

| 存档主端口和附加端口 | 原版有效链接端口 | 新版读取结果 | 损坏警告 |
| --- | --- | --- | --- |
| `3e3`、`[4000.0,5001.5]` | 3000、4000 | 3000、[4000,0] | 有 |
| `1.0`、`[6.5535e4]` | 1、65535 | 1、[65535] | 无 |
| `"3000"`、`[4000.0,"5001",0]` | 仅 4000 | 0、[4000,0,0] | 有 |

首组完整表单与快编均返回 3000，附加文本为 4000、5001.5。第三组保留字符串类型差异，完整表单中主端口仍含引号。三组均通过。删除临时探针后重跑下方 core 命令，八项通过，26 项过滤，0.66 秒。新增正式用例验证完整数值读取、文本及写入 DTO 继续拒绝浮点表示的请求。复核限于存档读取与写入契约，本轮未重跑图形界面。

## P1、P3 首次审查 CHANGES_REQUESTED

- **首次复现。** 将 `{"projectPort":3e3,"additionalProjectPorts":[4000.0,5001.5]}` 作为已登记服务的端口字段。用 Node 24 直接执行原版 `src/render/components/LanguageProjects/ports.ts` 的 inspectProjectPorts，JSON.parse 后得到主链接 http://127.0.0.1:3000、附加端口 4000，因 5001.5 显示警告。独立树临时单测 review_equal_numbers 用 serde_json::from_str 解析相同字段，`Snapshot::result` 得到主端口 0、附加 [0,0]，只读 primary 和 quickPrimary 均为 3000.0，主端口等于 3000 的断言失败。探针已移除。
- `7aad033` 的 LanguageProject::from_stored 使用 as_u64，遗漏 JSON 中以指数和小数形式表达的整数。原版对数值执行 Number.isInteger，ProjectEdit.vue 对数字用 String，快编用 String(value ?? '')。读取时应接受 1 至 65535 内数值等价的整数，混有损坏项时表单也应显示 3000 和 4000。保持写入 DTO 严格，勿把存档字符串误判为有效数字，勿因读取重写存档。
- 其余读取路径通过。对照 `bae40f9f` 和原版 scripts/language-project-ports-test.ts 的损坏值、无改动退出、手动修复与附加链接检查。混合类型、错误容器、空值、重复和越界不会使整张表加载失败。只读 portInputs 按 ID 保留带引号的字符串、行内文本与无效容器标志。排序、修改兄弟记录和非服务项不重写原端口。缺省附加项仍缺省，明确修复后才更新。该提交仅暴露只读视图，完整编辑器及快编消费端另验。

## P2 停止、登记目录与排序

- **停止修复通过。** 原版 ProjectItem.stop 与 fork 的 LanguageProject.stopService 按登记的进程身份结束服务，不要求工作目录仍在。`d3f500d` 将行路径传入 projectStop，旧后端提前拒绝已移走的目录。`f903ba9` 在项目操作锁内重新检查登记、预期路径及服务属性，只在启动时要求目录存在。独立复跑 stop_uses_the_registered_path_after_the_working_directory_moves，真实 /bin/sleep 进程启动后重命名私有目录，错误的新路径请求被拒，旧 PID 仍存活，原登记路径可停止，PID 消失，缺目录重新启动失败。该用例从核心控制入口进入，未点击移走后的实际窗口按钮。
- **登记目录打开通过。** `f098c75`、`d3f500d` 与[动作记录](../evidence/macos/project-actions.md)一致。openProject 只接受修订、ID 和固定目标，从实际登记取得绝对规范目录。Finder 和 Terminal 单独接收目录。编辑器 URL 对照原版 IPCHandler 的 getOpenApps 和 encodeURIComponent。GoLand、IntelliJ、PyCharm 均有对应语言提供者和菜单接线。复核 project_actions.rs 对缺目录、链接重定向、非本模块目标、旧修订、特殊字符及处理程序错误的断言。系统打开请求只录参，未实测 Finder、Terminal 定位和 IDE。
- **排序通过。** 原版 sort.vue 按完整列表、ID 和逆向位置计算，单项禁用，关闭时仅保存实际变化。原版 flowScroll 查询 data-node-project-id，实际 index.vue:52 只绑定 data-project-id。全量检索未发现匹配的绑定，视觉审查也复核了此差异。未要求新增自动居中。新版 Projects、ProjectMenu 和 moveProject 使用完整列表下标和修订，移动原始记录，未改位置不写入，未知字段和文件授权保留。核对 `abf5dfa` 和应用测试，两个运行项目在上下移动后 PID 与世代保持，重新打开顺序保留。删除、重复提交、旧修订及额外输入的保护以各自请求的实际断言为准。

## T1–T8 一次性终端派发

**普通服务、无外部 PID 文件的派发通过。** 核对 `1c0889e`、原版 `1f3ddda2`、`f84aed13`、`96a8f0bf`、LanguageProject/index.ts、MacTerminal.ts 和 `043533fa` 的 scripts/macos-custom-terminal-test.ts。只有服务项提供运行命令，已运行或忙碌时阻止派发。仅打开目录另走 openProject。派发按项目 ID 和修订处理，启动前核实路径与运行时，进行中拒绝同项目第二次派发。普通服务使用原监管路径，终端派发不继承旧 runInTerminal，也不把 osascript 视为服务 PID。

独立复跑核心的 recorded_terminal_scripts 用例。真实隔离 zsh 验证路径、引号、环境字面量、PATH 和多行命令，运行时占用在派发期间受保护。另核对 project_terminal.rs 的模拟派发，含并发、已有受管进程、无 PID 登记、脚本权限、失败清理不重放、关闭时等待回收及伪造输入拒绝。外部 PID 与提权配置当前返回 unsupported_config，真实系统 Terminal、外部 PID 归属、提权、系统认证及完整退出链均未据此通过。

## 证据边界

- 首次审查在独立树运行 `cargo test --locked --offline -p flyenv-core --lib language_projects:: -- --test-threads=1`，七项通过，26 项过滤，0.65 秒。另做上述端口失败探针。应用级测试仅核对源码及[现有隔离记录](../evidence/macos/project-rows.md)，未再运行应用、NSH、系统打开命令或提权。原版被删除的脚本仅阅读断言。
- 对照[原版截图](../evidence/macos/original/bun-deno/project-actions/README.md)、临时批次 CIXEed62 的 bun-menu 和 bun-running-menu、BBkAtcLS 的 moved，英文浅色、1200 × 800 点、两行 Bun 项目，实际端口不同。菜单 13 项顺序一致，运行中终端动作变灰。移动后项目行换位，竖向控件仍在侧方。窄列和面板间距有差异。CIXEed62 后续在安装选择步骤失败，不能作为整轮成功证据。原版两行截图不足以证明长表纵向滚动。
