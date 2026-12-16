# macOS 插件市场独立后审

审查人 market_post。结论 RECHECK_PENDING。依据 [PH01–25 前审](plugin-host-pre.md) 和 [宿主清单](../modules/plugin-host.md) 核对 PH01–14。FlyEnv 为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，工作区干净。FlyEnv-Rust 基于 15c7a3a932554ae306c8e481da99ea8765fe1663 的实际工作树，范围包含未跟踪的 Rust 子模块、授权夹具、设置组件及测试。视觉结论由独立视觉审查人提供。

## 先复核的缺陷

1. PH09 初版提交给宿主的只有 id、版本及来源。同源同版本在用户打开卡片后改变摘要或下载地址，宿主重新取目录会直接接受新包。原版 Setup/Plugins/controller.ts 的 install 传递选择时的包地址、摘要和 API。修订后控制器附带三项，changes.rs 在下载前逐项核对。应用层夹具增加空摘要、不同摘要、API 变化及地址变化的拒绝断言。
2. PH07 单个包的 author 为对象时，清单可通过而已装摘要的字符串反序列化中断整个列表。market.rs 的 installed 已改为对非字符串作者回退空值。保留已装正常项，避免整页丢失。
3. PH10、PH11 卸载保留 plugins/id/notes 后尝试再次安装。初审时 changes.rs 在目录存在且无安装记录时拒绝，误把刚保留的目录和陌生目录混在一起。复审确认新增 retainedRoots 校验设备及 inode，测试覆盖陌生目录、替换目录、目标已存在均拒绝，恢复原目录后可重开重装且保留用户文件。原版未携带 previousInstallToken 的旧版本未获删除授权，不能按目录名称直接清理。
4. PH07、PH13、PH14 将启用偏好与实际激活分开验收。inspect.rs 的 executable 固定为 false，注册表保持不变。初审时已装卡片显示启用，限制只在展开诊断后可见。复审看到 Cards.tsx 与词典已加入启用偏好和执行不可用说明，需更新截图。Settings 只提供 licenses 导航，实际变更始终返回 true，模拟返回 false 只能覆盖重启标记，尚无真实热同步失败和确认重启闭环。

## 按行为复核

原版调用链从 src/render/components/Setup/Plugins 的 index.vue、controller.ts 到 src/main/plugins/PluginManager.ts，清单依据 src/shared/plugin/PluginManifest.ts 与 PluginMCP.ts。读过 62d3ae5e 的校验及事务改动、043533fa 的 scripts/plugin-manager-test.ts、plugin-market-ui-test.ts 与 plugin-proxy-test.ts，包含克隆身份、密钥保护、停机失败、强制刷新、取消监听与代理命中断言。本次未执行这些旧脚本。

|编号|实查结果及剩余条件|
|---|---|
|PH01|manifest.rs、disk.rs 对 API、id、版本、相对路径和文件身份做检查，inspect.rs 标示平台与架构。13 份固定清单有 arm64 证据。市场描述按 en、zh 和首项回退，原版完整小写地区优先规则仍需验证。|
|PH02|核对 18 个内置工具名、禁用插件冲突占位、同插件升级和 initialize 前置拒绝。运行时调用权限仍由 PH17 及 PH21–25 验收。|
|PH03|schema.rs 检查声明大小、深度、局部引用、同输入循环、模式和组合。Rust 正则与原版 JS 正则、Ajv 的接受集合未证等价。声明检查不能代替调用参数验证。|
|PH04|state.rs 与 disk/transaction.rs 在同一目录锚点下读改写，先同步文件再改名，保留未知字段。并发源写入、密钥写入故障、身份冲突和回滚有测试。源操作不经过长下载队列，提交时重读状态和核对来源。跨 id、源变更和并发同键在途请求需保留独立断言。|
|PH05|直放、版本子目录、冲突、无效目录和缺失激活版本可诊断。开发目录专用加载、待删除冷启重试与历史版本选择未闭环。|
|PH06|明文密钥和安装标记使用原始清单，缺失或 enc: 不可用时拒绝重新签名。旧 v1 许可恢复和原版受保护密钥读取仍缺证据。|
|PH07|已装查询保留禁用项及来源。执行快照、独占数据目录和安装代次尚未提供。见上文第 2、4 项。|
|PH08|market.rs 实现官方优先、逐源容错、平台过滤后去重及来源区分。代理参数夹具通过，正式 market 及 download 入口传 None。还需复现原版设置代理后命中代理且直连次数为零的断言。|
|PH09|retrieve.rs 核查地址、摘要、120 秒和 250 MiB 上限。archive.rs 用 macOS libarchive 两遍读取 7z，检查展开计划、数量、大小、链接及实际文件树。坏包、短响应、取消和拒绝授权有证据。原版无市场来源的直接 URL 路径未验。|
|PH10|同版备份、失败回滚、连续升级保留前版、停用偏好及用户文件均有针对性断言。当前后移检查发生在目录移动后、状态提交前。接入运行时后须在停止旧 owner 前先核冲突，再验激活失败、恢复失败及受占用清理。|
|PH11|切换、重开和卸载保留 plugin-data 已测试。真实停机、占用重试与待删除记录仍待验证。|
|PH12|Setup/Index.tsx 在关于之后挂载 Plugins/Index.tsx。固定标题、标签、刷新、列表和空白分支按原版层级转写，第三方来源由 Sources.tsx 承载。实机证据只涵盖下述组合。|
|PH13|Cards.tsx 和 Index.tsx 保留三段版本比较、授权导航、不兼容禁用、会话确认、切换、卸载确认和源管理。真实窗口未完成有授权的第三方确认并下载。|
|PH14|controller.ts 使用刷新序号、同键请求共享、分项忙状态和 2/10 分钟超时。控制器测试含迟到成功和错误、失败恢复、超时及重启标记。生产重启路径见上文第 4 项。|

## 证据边界

本审查人运行 `node tests/ui/verify-plugin-market-controller.mjs` 通过 45 次模拟请求，`git diff --check` 通过。[实机目录](../evidence/macos/plugin-market/sha256.txt) 的 20 个文件均经 SHA-256 复核。未启动 Cargo、NSH 或用户插件，未使用真实许可。

读取主执行者提供的 market-state 日志。初审 app.log 报 31 项通过，包含 licensing::market_flow 子进程的合成许可、回环 HTTP 及 7z 包，其子进程结果不重复计数。catalog.log 为 3 通过、1 忽略，original.log 单独运行该项并核验 13 个固定清单。wire.log 匹配 64 个类型和 494 个模块方法。window.log 的英文浅色 1200×800 和中文深色 900×800 各 13 次回环目录请求，均无包请求。local.log 确认本地清单恢复及离线许可拒绝。以上分开证明应用层安装与实机设置交互，尚不能确认真实插件已运行。

修订复核的 app.log 报 32 项通过。market_flow 已加入卡片元数据变更时零包请求、对象作者及安装后已装列表断言。changes/tests.rs 有卸载后重装、用户文件、目录替换和同键共享失败后可重试的证据。控制器修订后再次实跑 45 次模拟请求通过。前述第 1–3 项针对本轮修订关闭。第 4 项涉及真实执行和重启，连同表中列出的未验行为仍保留。
