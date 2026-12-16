# AI Memory 页面与控制器独立后审

2026-12-16，macOS arm64。审查人 memory_page_post。基线 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，工作树干净。迁移版 43b2582f8b402441440243af364804f44d0a474a 加本轮未提交的 src/plugins、应用装配与 MCP 接线。依据[独立清单](ai-memory-pre.md)核对 AM12–25。首审 RECHECK_PENDING。以下行号取自首审时的源码，复验及范围见末节。

## 需要修正和复验

1. **AM18 切换详情后的重试归属。** 原版 Index.vue 的 select 每次清空 detailOperationId，编辑和归档期间也隐藏详情里的 MemoryOperation。迁移版 Index.tsx 59–63 直接替换选中记录，MemoryUniverse.tsx 的详情只按是否有选中项挂载，Detail.tsx 20、56–58 把 request 放在持续挂载的组件内。A 永久删除失败后直接点图中的 B，A 的请求可能留在 B 的详情下。Operation 的重试会如实重放 A 的参数。应在父级选择时清空详情请求，或让详情实例按 scope、projectId、id 切换。保留原有全局操作状态，不能清掉控制器里的原请求。需要实窗复现失败后切换，再断言 B 下不出现 A 的重试入口。该风险由调用链确认，未实际执行删除。
2. **AM21 客户端写入设置与成功缓存可能不一致。** 原版 render/connect-manager.ts 使用 src/render/components/MCP/clientConfig.ts 的 configureMCPClient(client, settings)，通过准备阶段的 URL 和令牌写客户端。迁移版 connect/connect-manager.ts 23、62–63 丢掉 settings，crates/modules/mcp/src/lib.rs 的 register 重新读配置，而 connect-controller.ts 88–93 仍记录准备阶段的旧值。用真实移植控制器、请求与管理器模拟设置切换，第二次 getConfig 返回端口 16001 后把当前端口改为 16002，注册读到 16002，第一次装规则失败为 partial。切回 16001 后重试，显示 complete，但模拟注册记录只有一次 16002。建议在受信任接口核对预期设置或等价指纹，使用同一快照执行和登记，发生变化时保留重试且不装规则。测试仅用合成配置，未接触真实客户端。
3. **AM12 当前页签会丢失。** 原版 173b545a 同时引入 render/navigation.ts 和 tests/navigation.test.ts，要求重新创建页面仍选中上次页签。src/app/Router.tsx 按 typeFlag 切换页面，Index.tsx 26 每次新建 memories 信号。连接客户端已由 connect/navigation.ts 跨页保存。页签也需要同样的生命周期，复测离开连接、维护、调用再返回且其他模块选择不受影响。
4. **AM13 项目动作。** 原版 Index.vue 95–151 为目录和终端分别按路径设 running 禁用，目录选择显示加载，文件夹标签是 openFolder。Index.tsx 146、184–185 尚缺运行状态，且用 openDirectory，词典对应“打开数据目录”。控制器按路径去重、独立报错仍在。另应核对输入新路径后是否保留前一个候选项目的独立创建勾选，原版同样仅在显式切换时复位，需用实际目标核验。
5. **AM15–17 交互与 Markdown。** 原版 MemoryBrowser 使用节点完整 ID，迁移版 MemoryUniverse.tsx 分类条目只用 hit.id 作键。神经图和关联计数已有联合身份，列表也应沿用。原版 focusCategory 和 resetCamera 不发 closeDetail，迁移版 focus 和 camera 会关闭详情。需复核详情打开时按分类、返回总览、重设相机三个分支。原版 markdown.ts 把链接降为普通文本。Detail.tsx 59 已关闭 HTML、图片并设 links 为 report，默认不打开链接，但仍解析链接样式和菜单。NSH MarkdownOptions 支持 links 为 false 来保留纯文本语义。

## 核对通过的部分和剩余边界

- AM13–14 对照原版 controller.ts，检索、同查询数据回退、12 项星图缓存、偏好顺序和失效逻辑一致。AM17–18 编辑与归档捕获目标和旧版本，写入由模块级控制器持有，重复提交合并，超时后使用同 UUID 和原参数重试。编辑成功后刷新，冲突重读最新。删除确认会检查目标和记录，前述问题在失败后的详情展示。
- AM15–16 对照 f5b14e21 后的 neural 和 MemoryUniverse.vue，NSH Scene.tsx 维护分类与记录拾取、拖放、缩放、减弱动态和后台停帧，清理时取消动画帧。原版精细光效与当前 Canvas 不等价，帧率、降级重试及性能见专项验证。
- AM19 会话请求沿用 plugin:diagnostics，宿主限定 ai-memory，calls/Index.tsx 读取倒序副本和独立展开。原版 d2fb77f6 后的内存和持久日志由 PH25 专项复核。16 时 58 分生成的首轮 calls-empty 同时出现错误条和空表，不能作为成功证据。17 时 05 分复拍的中英文截图均为无错误条的空表，脚本也增加了 memory-calls-error 不可见断言。还需用新调用查看非空记录和详情。
- AM20–24 挂载只读状态和项目，通用模式独立取两类片段，写入口由显式按钮触发。准备失败不写客户端，规则失败保留已成功步骤，未知结果不自动写规则。六种路径、覆盖文件、外部锁和拒绝条件见[规则及维护独立后审](ai-memory-maintenance-post.md)。AM25 维护控制器按阶段持有请求，恢复确认与冲突分支可取消，检查异常不能显示健康。原生目录选择对话框未实测。

## 执行证据

- 在原版根目录执行 `./node_modules/.bin/tsx --test plugins/ai-memory/tests/{navigation,controller,presentation,maintenance-controller,connect}.test.ts`，65/65。若在迁移仓库启动原版 connect 测试，原版路径别名解析失败，切回原版根后通过。
- 在迁移版根目录用原版 tsx 的 -e 内存执行相同断言，导入重定向到 src/plugins/AIMemory/render 的 controller、presentation、maintenance/maintenance-controller 和 connect 下的 controller、service、request，原版 validation 作为日期协议校验，维护测试沿用 Vue 响应式探针。分别通过 33、3、13、13 项。排除 Vue 页签测试与两个 NSH 客户端选择测试，不包含窗口生命周期的保证。
- 设置竞态探针用 TypeScript transpile 在内存加载 connect-manager.ts，保留真实 connect-controller、connect-service 和 connect-request，替换 NSH、通知、读写服务和规则依赖。两次结果依次为 partial 和 complete，注册一次，最终登记端口 16002，预期 16001。
- 源码核对之后抽查原版与临时 54 张截图中英文同状态的详情、减弱动态、接入和调用空表。详情关联数均为 23，迁移版详情顶边偏上，星图选中后的背景较暗。中文接入客户端顺序一致，Antigravity 和 OpenCode 图标有别，原版 900 窗口页签左边距更大。完整复拍与后续修订见[视觉复核](ai-memory-visual.md)。未启动 NSH，未运行其他模块回归。

## 修订后复验

17 时 09 分工作树已逐项重查。Index 的 select 在更新 selected 和目标前清空操作 ID，编辑及归档时不再挂载详情重试。详情 Markdown 关闭 html、images 和 links。tab 已由模块级信号持有。项目动作使用 openFolder 及按路径的运行状态，选择器在运行时禁用。MemoryUniverse 分类列表键为作用域、项目和记录 ID 的组合，切分类和重置相机只变更相机焦点，保留详情。以上为源码复核，删除失败后切换详情的真实窗口仍未做故障注入。

连接阶段 configure 将准备结果传给 register，Rust 将 URL 和令牌与当前配置同时核对后才使用同一份配置快照。保留旧版无预期字段的调用。重新运行同样的端口切换探针，模拟 provider 按宿主规则拒绝不匹配的设置。首次 failed 且零注册，恢复原端口后第二次成功写入 16001 并遇到模拟规则失败，第三次重试仅写规则，最终 complete。总注册次数为一次，规则调用两次，没有写入 16002。

17 时 10 分独立运行 `CARGO_TARGET_DIR=/tmp/flyenv-etcd-backend-target python3 -B tests/ui/verify-ai-memory-calls.py --language en --screenshots-dir "$OUT"` 并对 zh 重复，两个 AppKit 窗口的步骤均通过。每次使用不同临时 HOME、私有插件目录、启用官方清单的受信任适配器、预留回环端口和一次性随机令牌。实际 worker 写入一条合成记忆并重开。通过普通 MCP 页启动，进入工具分组，确认五个 AI Memory 开关及内置组分离，HTTP 目录只公开已启用的搜索和读取。进入 AI Memory 调用页，向真实回环依次发送一次查询、一次故意用不存在的 ID 读取、一次按 ID 成功读取。点击刷新后检查倒序三行，展开最近的读取。真实响应含合成正文，界面可见标题和 ID，未见正文标记和 content 键。持久日志三条记录的 args 为空对象，不含标题、正文和令牌。切回 MCP 页停止服务并确认端口关闭，再点侧栏进入 AI Memory，不重选页签，保留调用页和记录。退出应用后重开 worker，记录仍为第一版。

英文 1200×800、中文 900×800 各两张截图，状态为 calls 和 call-detail。与原版模拟数据的区别有三项。原版最新一条是更新，本次是读取，展开的响应元数据更长。真实请求没有自报客户端，界面相应显示横线。实窗开启两个侧栏入口以验证跨模块往返。只在调用记录页截图，未拍摄凭据字段。

复验结论为上述五组实现修正已核实，AM12 跨页及 AM19 真实会话回放通过。AM18 删除失败与迟到回复的跨记录实窗故障注入、AM16 整体画面不可用的重试实窗、AM25 原生目录选择和恢复确认仍待补证，不对这些未执行场景作通过判定。
