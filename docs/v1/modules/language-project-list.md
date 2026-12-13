# 语言项目列表与批量动作复核

原版 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。读 LanguageProjects/{index.vue,sort.vue,setup.ts,Project.ts,ports.ts,ProjectItem.ts,ASide.vue}、Nodejs/projects/index.vue、Python/Index.vue、GoLang/Index.vue、style/{index,light,dark}.scss。对照[三语言中英原版组件实跑](../evidence/macos/original/lang-projects/README.md)的 1200×800、900×800 和 ui-reference 公共壳。沿用之前 language.project-rows、[项目行后审](../reviews/project-actions-post.md)及受管进程、许可、环境登记和端口读写，不改动无关模块。

| ID | 组件与验收 |
|---|---|
| LPL1 | index.vue 左标题+小搜索，右授权锁或插槽和 FolderAdd。未激活且全量超过 2 个才锁，打开许可页。trim 后区分大小写匹配 path、comment、binVersion，按语言跨页保持，清空回全量。加载与空态按 el-table，错误可重试。保留最小表宽 940、路径与备注分余宽，其余 300/100/160/110/110、行高 49.2 和横滚。列表不藏运行结果。 |
| LPL2 | 路径打开 Finder，版本、路径、停用的主链接悬停黄，运行绿。空备注行悬停黄色提示，非空 800 ms 展示。主端口和附加项仅来自当前行。附加菜单 320 宽、每行 32，纯文本链接、禁用说明、点击关闭、双击不进快编。已存坏值不可生成可点击链接，坏主端口仍展示警告和有效附加端口。 |
| LPL3 | 双击非忙行快编，输入、选择、Esc、回车、点外、输入法组合区分。原版 binVersions 只列有效可用版本及系统版本。链接预览取 parseProjectPort(输入文本) 或 ASCII 短横线，提交仍区分真正编辑和脏原值。无修改不写，非法保留草稿和错误，只有端口输入重置告警，显式输入才可修复。运行项目只在主端口或版本绑定实际修改时停、存、重启，纯备注只写一次，等值如 03000 不触发写入，失败不越过依赖。按 ID 和 revision 处理同路径。 |
| LPL4 | 菜单左开，按 open、edit、operation 插槽、服务终端、环境、复制、日志、非空配置、Terminal 及 IDE、openin 插槽、排序、删除排列。Node 第三项 package.json，Python 另有 PyCharm、Go 另有 GoLand。排序 98×265、200 高反向滑轨、全量顺序、单行禁用，预览行保持 is-sorting 样式，关闭且改变才保存。筛选下以稳定 ID 删除，确认取消不写。 |
| LPL5 | 手动启停、重启和侧栏切换。侧栏已显示该语言时以全量 isService 行为准，不受筛选和滚动影响，启动仅按主端口去重，附加不参与调度，停止所有已拥有行。保留按已运行端口防二次占用，新版损坏主端口用 0 表示，不将不同项目合并到虚构的同一端口。原版用已登记 PID 停止，保留新版进程监管。启动与停止均传快照项目路径，登记同 ID 换路径拒绝。停止失败不续启，单行反馈、侧栏聚合一次，空服务操作指引、删除活动行后及时刷新。 |

现有路径 Projects.tsx、ProjectRow.tsx、ProjectLinks.tsx、QuickProject.tsx、ProjectMenu.tsx 逐段与原版对照。ProjectStore 持有各语言会话的过滤和登记，列表销毁清理临时浮层、排序预览和未提交编辑；异步操作按项目和修订复核。ProjectRuns 持有运行、派发及轮询，不因切页释放子进程。已完成的独立服务不因同组失败而撤销。终端派发、外部 PID 和 sudo 继续按[运行边界](../reviews/node-project-run-pre.md)分别验证，不凭本包推定支持。

历史 bae40f9f 引入附加项目端口，4d6bb6e0 共用词典，36e08db5 共享语言项目。固定版 scripts/language-project-ports-test.ts 在 Node v24.14.0 下执行通过，覆盖 A–F 无改动、显式修复、停止和重启、取消，链接有效性、主端口去重和已登记 PID。885e2c2b^ 的 renderer-operation-boundaries-test.ts 373–388 另核对目录环境写入与计时，未在本包执行。只验 macOS。

## LPL5 成功通知的操作边界

原版 ASide.vue 和 ProjectItem.ts 使用 util/Element.ts 的 MessageSuccess，showClose、app-el-message。style/index.scss:367 及 Element Plus message.scss:10–39 将提示宽度限定为 max-content，居中，FlyEnv 最大 70vw。公共提示只在消息自身接受点击。原生 Notifications.tsx 的成功消息由 a6098ce 引入全宽居中容器。单行和侧栏加入反馈后，正式窗口出现退出键只触发 hover、确认回调未执行的情况。需在消息存在时点击未被消息覆盖的原版操作，并在测试工具停止宿主之前核验退出、PID 和临时资源回收。
