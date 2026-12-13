# Node 项目的 package.json

以 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 为准。原版 [Node 项目模板实跑](../evidence/macos/original/lang-projects/README.md)含[英文](../evidence/macos/original/lang-projects/original-en-node-package.png)、[中文](../evidence/macos/original/lang-projects/original-zh-node-package.png)。检查算法按[原版 run 隔离探针](../evidence/macos/original/node-updates.md)对照。迁移前 Package.tsx 将 prod/dev 拆成两张表，没有选择、最新版、检查及写回，脚本按钮常显。

| ID | 直接迁移与验收 |
|---|---|
| NPD1 | LanguageProjects/index.vue 的 operation 插槽和 Nodejs/projects/index.vue 的 package.json，项目菜单在打开、编辑之后。package.vue 的 75% 右抽屉、无自带头、左侧关闭和完整文件路径、px-5 pb-5 滚动区、flex flex-col gap-5 内的 ScriptVM 和 DependencieVM，关闭销毁。项目 ID 定位真实目录，坏文件、缺失保留可恢复提示和空表。两个原版读取合成一次一致快照。 |
| NPD2 | projects/scripts/index.vue 的 scripts 卡片、表头和命令，按声明顺序。180 Script Name、可伸缩 Command，悬停黄、点击复制原文。npm、yarn、pnpm 各 80，仅 hover 显示绿色 18 播放。保留 node.package-scripts 受管 PTY、项目 cwd、运行时复核、脚本变更拒绝、跨页与退出回收。原版 Tool/terminal.ts 外部终端用 npm run、yarn、pnpm 加脚本名，本版统一安全 argv，避免同名内建命令与注入。 |
| NPD3 | dependencies/index.vue 的单一 dependencies 卡片。两组按声明顺序，prod 在前，dev 在后。选择 55、Package Name 打开 npmjs、Is Dev 居中 140 和勾、Current Version、Latest Version。原版英文表头在两种语言都保留。仅有建议时可选、当前红、目标绿，其他目标空。全选、部分选、长文截断和提示。沿用 style/index.scss 的 host-vhost、nav、el-table、row-hover-show 和 Element Plus 默认卡片、单元格及按钮组。 |
| NPD4 | 挂载即查和小号 plain 按钮手动重查，nodejs.json 原文。Node/index.ts:461 packageJsonUpdate 调 npm-check-updates 18.3.1 的 run({packageFile,cwd})。用登记 binPath，空值按默认处理。Rust 适配注册表读取和范围计算，按固定源探针核对版本、别名、预发布、重复、跳过、.npmrc 层次和 scope。查询包括 optional 与 packageManager，表格仅显示两组。并发上限 8，部分失败保留成功，整体失败保留旧结果并提示，不执行项目代码和安装。独立项目与手动检查不共享旧建议。 |
| NPD5 | 选中且确认才改。标题、内容取 nodejs.json，写回两空格无尾换行，仅修改选中声明并保留其他键及顺序。成功再读回，未选建议保留，不重查，不动锁文件。拒绝选择外路径、清单被替换、失效修订、失效建议和并发修改。失败可恢复，取消无副作用。原版按名优先改 prod 并提前删建议，同名跨组会改错，按组和名称定位。 |
| NPD6 | Rust 持有登记身份、建议及检查和写入的互斥，终态释放。UI 以本次抽屉为所有者，关闭、切换项目、迟到响应不能覆盖新结果。写入不提权，区分检查失败、文件改写与写后重载失败。检查绕过原版 npm.ts:566–593 的跨项目缓存，参考实测重查零请求的缺陷。普通 macOS 临时目录覆盖重开、外改、链接、坏文件、检查中关闭、失败重试。 |

历史 5b0e4a82 引入、623371a8 复制、28373a21 nodePath 改 binPath、ade8411f 异步 IPC、1f3ddda2 改具名 run、f84aed13 写失败、96a8f0bf Unix 写边界。885e2c2b^ 的 scripts 未找到 packageJsonUpdate 专测，独立前审读取 fork-idle-lifecycle-test.ts 和 unix-generic-hosts-write-test.ts 的活动计时、普通用户写和 hosts 禁写，未执行历史套件。仅限 macOS。沿用现有文件边界、终端监管、宿主网络和模块桥，不构建或安装第三方软件。
