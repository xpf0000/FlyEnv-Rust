# Kafka 独立视觉复核 · macOS

原版 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，对照 FlyEnv-Rust f3a4aa9c 的在开发工作树。读取原版 plugins/kafka/render 下的 Vue、Module.ts 和语言入口，对照 src/plugins/Kafka 的 Module、JavaColumn、Topics、TopicController 和公共服务表。复核 [迁移选择](../modules/kafka-plugin.md)、原版 captures.cjs、adapters.mjs 及 tests/ui/verify-kafka-plugin.py。使用已有实窗证据，本次未另行启动 NSH、Cargo 或 Kafka。

**结论**　两组已拍摄状态中未发现阻断操作的缺项、遮挡或错误路由。英文浅色 1200×800、中文深色 900×800 各 24 对，另核原版每组独有的 1 张陈旧列表。可通过这些状态的布局和关键交互复核。下述不同前置条件限制了严格同数据验收。

## 对照过程

对 [原版 shots](../evidence/macos/original/kafka-plugin/shots) 运行 `shasum -a 256 -c sha256.txt`，读 layout.jsonl 和 receipts.jsonl。按去掉 original- 的同名 PNG 与 `/tmp/flyenv-phb.BObkFnex/worker/kafka-ui` 配对，Python 读取 PNG 头核对宽高，48 份新图摘要互异。用 ImageMagick montage 左原右新逐态并排检查。临时目录仅标识本次输入，重拍按 [macOS 记录](../evidence/macos/kafka-plugin.md) 执行。截图验证可见结果，动作顺序和禁用条件结合两侧源码及拍摄脚本判断。

| 状态 | 核对结果与差异 |
| --- | --- |
| service-stopped、java-menu、java-selected、service-busy、service-running、java-missing | 五标签顺序一致。Java 列 160、触发器 140，候选显示主版本与路径，选后回显。缺候选时警告入口跳 Java。停止、启动中、运行分别显示启动、忙碌、停止与重启，运行时侧栏变绿。脚本检查运行时无法展开选择。原版为 4.0.0 与 Java 21→17，新版实机 4.4.0 与 25→21，长路径菜单加宽，中文图中三项均可辨。原版仅挂 Kafka 侧栏，新版含全局工具与分组。900 宽两侧别名列均在固定服务区后，公共表保留横滚，未拍滚动。 |
| version-static | 只有 Static、官网、刷新，4.0.0 标已装，3.9.0 可安装。原图小写来自 adapters.mjs 第 74 行，原版 fork/Kafka/index.ts 第 434 行和新版都生成 Kafka-。新版外部目录标未托管，符合归属约束。此图不能证明受管卸载弹框。 |
| topics-no-version、topics-no-java、topics-loading、topics-empty、topics-list | 两类前置提示、插图、刷新与添加禁用、表格遮罩、空文案和三行名称吻合。操作列 120，删除入口靠右。新版加载图形为辐条，暗色卡片底色、分隔线及按钮底色略异。原版夹具此时服务关闭，新版实机运行。 |
| topic-create、topic-required、topic-filled、topic-created | 420 宽，顶部距窗高 15%，标签 90，名称、分区默认 1、加减、取消与确认齐全。必填错误从窗顶通知移入弹框并下推表单。取消重开，带空格名称提交后显示 order-items，分区 2。提交期间新版锁定关闭和编辑，原版仅确认显示忙碌。原图在 orders 后追加，新版排在之前，符合原版 fork 第 689 行 localeCompare。 |
| topic-delete、topic-deleted-stale、topic-deleted-refreshed | 警告图标、居中确认、取消后重开及确认路径齐全。原版 fetching 未释放，成功通知后 billing.events 仍在，两张 stale 图均如此。新版移除已删行再重读，随后手动刷新仍为三行，符合刻意修复。新版脚本关闭成功提示再拍，未对照成功通知样式。 |
| topics-unavailable | 两版均显示本地化错误及实际地址。原版在列表上刷新失败，窗顶提示且保留三行。新版停服后重进，右下通知且空表。TopicController.select 会清空，原页刷新失败则不改 names。不能据此图断言原页失败已实窗验证。 |
| config-source、log-empty、log-start-error、log-start-out、log-service | 配置保留源码、行号、默认值和底部工具，无常用面板。新版额外显示搜索与刷新，路径含转义。空日志、错误与输出内容及工具对应，运行日志为实际长文本，原图为两行夹具，不能逐行比对。 |

## 修复复验与验收边界

- 已关闭 Java 禁用字色问题。初审中忙碌和运行态仍用前景色。复核 JavaColumn.tsx，选中且可操作时使用 text-foreground，禁用时改用 text-muted-foreground，与 Select 共用 p.store.disabled(p.bin)。对[归档实窗](../evidence/macos/kafka-plugin/)运行 `shasum -a 256 -c SHA256SUMS`，48 项通过。逐对放大英文浅色、中文深色的 java-selected、service-busy 和 service-running，与原版同状态对照。两种主题从可选转为忙碌、运行后，已选文字均明显减弱且可读，位置稳定，忙碌指示及停止、重启控件仍可辨。禁用文字与原版深浅略异，未见需继续修复的视觉问题。
- 若需补齐同条件验证，在同一 Topics 挂载期间令代理不可达再点刷新，检查保留旧行、错误含端口、恢复后可重取。另以受管安装、同一 Java 候选集和相同日志内容复拍。现有图未覆盖创建中的关闭、超时未知结果、键盘焦点、输入法、800 点窗口或其他平台。
