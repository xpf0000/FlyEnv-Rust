# 语言项目新增授权独立前审

范围为 `language.project-license`，macOS，原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原生基线 `7aad0339311c1b1a874766647de9847df2a0ff2e`。独立审查者 bun_deno_pre 先读取原版并提交 L1–L4 清单，再收到主审对照，最后核对 Rust。以下是源码与历史调查，尚未实跑界面或真实账号。

## 独立提取

- L1 计数和入口。原版 `src/render/components/LanguageProjects/setup.ts` 按 typeFlag 创建 Project，`Project.ts:234–277` 读写 `flyenv-<flag>-projects`，`index.vue:18–30,448–470` 按完整数组长度和 SetupStore.isActive 判断。无授权可加第三项，已有三项时锁定新增。服务与非服务、失效目录、未安装的运行时绑定均计数，搜索筛选与其他语言无关。锁图标 24 px，右侧工具提示，点击 toLicense 选中 licenses 并导航到 /setup。header-actions 和添加文件夹同时隐藏。中英文 `host.licenseTips` 沿用“三个站点”和“three sites”，Setup 的 restrictions 也只列站点。项目页应明确说明每种语言可添加三个项目。
- L2 变更边界。`Project.ts:addProject` 打开新增表单前再次检查，受限时 MessageError。确认后 prepareProject 和 setDirEnv 成功才 unshift 和保存。原版保存回调没有复检表单打开后的授权变化。`ProjectEdit.vue`、`index.vue` 快编与 `Project.ts:action/delProject` 对既有项目不做数量拦截。失活、恢复列表、卸载运行时均无按许可截断列表的步骤。既有超额项目仍能查看、改端口或备注、切换服务属性、排序、启停和删除。删除确认且成功停止后才释放名额。四项删至三项仍锁，删至两项重新允许添加。
- L3 所有者。`Setup/store.ts` 默认未激活。`src/fork/module/App/index.ts:121–205` 通过 licensesInit 和 licensesState 校验设备与凭据，网络失败回退本地验证。刷新和 APP-License-Need-Update 广播同步状态。当前设备解绑清除激活状态，成功绑定后刷新。GitHub 登录、账号列表及七日提示均不能证明已激活。`Setup/Licenses/index.vue` 展示状态、绑定与刷新。解绑不会清空项目登记。
- L4 消费者与历史。Bun、Deno、DotNet、Erlang、Flutter、GoLang、Java、Nodejs、PHP、Perl、Python、RoadRunner、Ruby、Rust、SwooleCli、Zig 共用该入口。Flutter 的 header-actions 另开 CreateProject 登记非服务项目，RoadRunner 和 SwooleCli 有专用编辑器。StartupGroup 读取项目作候选。git log -S 和历史 diff 表明 `4374c404` 已有项目阈值，`36e08db5` 扩大语言服务支持，`d62527fd` 接入 Flutter，`f80bef84` 和 `92e6d432` 涉及账号及刷新流程。`bae40f9f` 的 `scripts/language-project-ports-test.ts` 验证快编、停止和 PID 边界，历史 `043533fa` 的启动组脚本核对组数。原版检索未找到覆盖语言项目授权阈值的直接断言。这些脚本只读未运行。

## 主审对照与处置

主审确认 L1–L4，补充需验证 toLicense 可达、前后端均消费现有许可。对照 `7aad033` 发现 `src/components/LanguageProjects/Projects.tsx` 缺少授权状态，`crates/core/src/language_projects/mod.rs::save_project` 对已激活用户也拒绝第四项。`node_projects.rs`、JS runtime 的 `projects.rs` 已验证免费限制和按模块计数，缺少已激活、失活恢复与存储失败的项目回归。

- REUSE 复用 `src/store/License.ts` 和 `crates/application/src/composition.rs` 中 Cron 与启动组已有的 Authority.active。只承认本机受信校验，现有离线签名和显式旧档导入策略见[许可后审](license-offline-post.md)。本项不增加账号、联网、卸载或签名逻辑。
- ADAPT 六个已接入项目 owner 分别持有各模块 projects.json。新增且已有至少三项时，在现有 revision 校验下复读同一许可所有者，防止表单打开后失活仍写入。授权缺失或无效返回 license，存储失败保留原错误。拒绝时列表、修订和项目目录保持原样。首次三项及既有项目操作不读取许可。无额外长任务、后台轮询、特权或新协议。
- 后审输入为隔离临时目录、现有 synthetic fixture、两种项目类型、六模块独立列表、失活后重开及删除恢复。主线另核锁、设置跳转、激活返回、跨页刷新和提示本地化，视觉与运行证据单独记录。未接入的语言消费者随各自模块复验。
