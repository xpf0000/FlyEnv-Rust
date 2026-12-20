# tools.keycode-info 前审

/root/pre 独立调查原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，随后核对 A–D，通过。起点 main 93fba980173f7ae2e76f8df1565a761d48e112cc（领先 29），原版干净。新版 Tools 外框、词典、主题、图标、验收资料等已有未提交修改，只分离提交本工具增量。

- A AppTool.ts 收集后排序，Web 2 在 MIME 和 HTTP 之间，无平台过滤。沿用 Tools/Index.vue 首页、树、搜索和收藏。原版 FloatBtn 复用同一 Tools，未迁移的公共抽屉不另建入口。
- B 55 点标题、收藏插槽、12 点内距、滚动、卡片及始终英文的提示。原版隔离运行 800/1200，空态 159，按键后 203，20 点后五行各 32，前缀 96，间距 4。
- C 文档 keydown 不吞默认，保留原字符、数字键码、物理标识、位置、Meta/Shift/Ctrl/Alt。NSH 0.8.1 keyboard.rs focused 排除编辑器，用可选择文本和聚焦视图承载只读值。仅活动 Tools 页收键，弹窗、编辑器和其他窗口不监听。检查首次打开、收藏、复制后继续输入及离开清空。
- D 复制原值含空串，NodeFn → AppNodeFn。0dcb9869 引入，5402bdc0 改 base.success，3e7b8558 迁词典，ade8411f 改 IPC。未找到专门历史测试。复用 copyValue 等待写入结果。
