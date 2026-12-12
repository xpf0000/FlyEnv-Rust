# macOS 语言项目新增许可独立后审

**APPROVED**，限六个已接入语言的新增许可。审查人 `/root/etcd_visual`。对照[前审 L1–L4](project-license-pre.md)、FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、Rust `ec32243` 和界面 `7c59042`，另核对 `4518f3a` 接入目录环境后的保存顺序。独立复验修订树 `64a0352` 和 `72d9c3ee978c9a8f6a8614f419b856aecffeb18e`。失活拒绝写入，关闭失败的新增表单后恢复锁，既有项目仍能编辑。

## L3 初审 CHANGES_REQUESTED 与复验

1. 已登记三项，首次读取返回 active。打开新增表单后将许可改为 inactive。模拟保存拒绝，记录与修订保持原值，表单保留草稿并显示错误。
2. 关闭后再次点新增。独立回放得到 `locked=false`、`reopened=true`，原错误也被清空。此时没有跳转到许可证。离开再进入项目页后，读取 inactive 才恢复锁。后端仍会复验，未发现越权写入。
3. `Projects.tsx:62–78,123–138` 的许可读取只依赖 atLimit。失败的 `ProjectStore.run` 不会替换 snapshot，close 只刷新运行状态。建议在超额新增被拒时刷新本页资格，保留草稿、原始错误以及卸载后忽略迟到结果的规则。复验时关闭草稿后应显示锁，点击进入 Licenses，既有行仍能编辑。

**第一次修订**。`64a0352` 在新增关闭时按错误和数量重读资格，并用请求序号和组件存活状态排除过期结果。独立跑 `node --experimental-transform-types tests/architecture/project-license.mjs` 通过，直接关闭得到 `locked=true`、`reopened=false`。另按表单确认重载后的调用链，模拟拒绝后先重新载入，再关闭。此时 `ProjectStore.load(true)` 清空错误并读回同样三行，atLimit 计算值仍为 true。按 NSH 同值不通知的规则模拟后，得到 `locked=false`、`reopened=true`。刷新资格仍依赖一个可清除的错误提示。

**第二次修订**。`72d9c3e` 改为关闭新增时检查本页原资格和完整数量。独立重跑同一命令，两种关闭路径均通过。将本次测试的 Projects 源码依次替换成三份 Git blob，`7c59042` 和 `64a0352` 均在不应再开表单时得到草稿，退出 1，`72d9c3e` 退出 0。另用可跟踪依赖且对计算结果判等的内存替身复验，直接关闭和重读后关闭均为 `locked=true`、`reopened=false`。关闭时许可读取抛错仍保留原拒绝信息并通知读取错误。点击既有行可编辑，关闭该行不再读许可。三条减至两条时，在途的旧失败结果被丢弃。

## 其余逐项核对

- **L1**。原版历史 `4374c404` 的 addProject 和 `ade8411f` 的表头均按完整数组与激活状态判定。固定版 `LanguageProjects/index.vue:18–30,448–470` 的搜索只改变展示结果。新版读取当前语言 snapshot 总数，预览排序和筛选不改变限制。两项时正常进入新增，无须读取许可。三项读取中禁止新增。inactive、invalid、identityUnavailable 与读取抛错均受限，抛错另有通知。筛选为一条或零条仍可从锁进入设置，普通编辑仍可打开。
- **L2**。核对[签名和存储回归](../evidence/macos/project-license-authority.md)及 `crates/application/src/licensing/project_tests.rs`。六模块分别登记前三项，激活后可写第四项。重开 Node 后可写第五项，损坏凭据则拒绝下一项。失活保留所有行，允许编辑、排序和删除。减至三项仍锁，减到两项可再添加。Rust 检查修订、项目和运行时后，对无 ID 且已有三项的新增调用许可所有者，拒绝早于文件授权、目录环境及持久化。存储归属失败保留 ownership，额外传入 active 返回 argument。`4518f3a` 起正常新增会建立空 .flyenv，故障用例先移除此文件，断言被拒后未重建。
- **L3**。原版 `Setup/store.ts` 和 `App/index.ts:121–205` 用设备校验和本地回退。新版项目与设置共用离线 Authority，只有 active 放行。挂载时读取失败会报错并锁定，重新挂载返回 active 可打开新增。页面销毁后才返回的成功和异常均未写回旧状态或发布错误。未实测真实发行凭据、线上账号或原生窗口激活返回。
- **L4**。核对两侧 Composition，以及 Node、Python、Go、Java、Bun、Deno 的项目入口和 owner。Bun、Deno 复用 JS runtime 实现，各自持有独立登记。启动组候选与服务操作未加许可限制。原版 Flutter 另有 header-actions，其他尚未接入的消费者应随所属模块验收。

## 同状态视觉与验证范围

英文浅色，1200 × 800，2×。原版 `jncKxtvi` 的 Vue 隔离渲染及导航记录显示，三条与搜索 Private Bun HTTP 2 后的一条均显示锁，点击记录为 `/setup` 和 `licenses`。新版 `WUpLzfjT/filtered.png` 同为第二条、端口 57439、版本 1.2.23。锁按钮 30 × 30，悬停锁有效像素范围均为 x=1142.5–1157.5、y=99–117。提示均向左避让，主体右沿 x=1123、高 32、y=92–124。原版提示使用站点文案，背景 #193252、有箭头，锁为 #6f84a3。新版提示明确为三个项目，背景 #182c48、无箭头，锁为 #5d6b7f。原生搜索框仍有焦点和清除按钮。其余窗口范围见[交互记录](../evidence/macos/project-license-window.md)。核实 `hTmGZRwj` 的 Node 实拍、脚本和通过日志，筛选后点击进入 Licenses，返回后仍能取消编辑与删除。该组早于 Rust 接线，只用于核对交互。

独立在 Node 24 运行 `node tests/parity/verify-original-license.mjs ../FlyEnv`。另用临时内存探针截取 Projects 的 JSX 之前逻辑，调用真实 License、ProjectStore 和页面回调，模拟桥、信号、挂载与清理。该回放不覆盖原生响应式调度。Rust 与 AppKit 结论来自复核上述代码、实拍和执行记录，本次未另启 Cargo、NSH 或真实账户。
