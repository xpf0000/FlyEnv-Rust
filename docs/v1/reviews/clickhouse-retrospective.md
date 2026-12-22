# ClickHouse 首次迁移复盘

## 续接边界

未找到本目标更早的复盘。按历史重建，从 `1b42b933` 后的原版调查 `a9d86bcb`、首轮实现 `c4f48a2a` 到本次启动时的 `454ee5cdaff16a322e932a822fa82212bb103994`。单目标阶段从 `a6cf9b53` 至交付 `0ac03004`，含后续三轮修正。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。[CH1–6](../migration/clickhouse.json) · [前审](clickhouse-pre.md) · [后审](clickhouse-post.md) · [增量与返修实测](../evidence/macos/clickhouse/delta/README.md)。

启动时未提交的迁移 Skill、UI 基准及其他工作区修改只作上下文，不计为历史要求或本轮改动。未发现目标待提交产品差异。对照了本会话用户截图、临时失败图和日志，原始截图及临时日志未入库。仅能定位首次可见反馈，无法精确断定各缺陷最初出现在哪个构建。三轮均属原版布局偏差，未增加业务需求。

## 三轮反馈

1. **CH3 配置文件**。打开 18 行、路径超宽的 XML，横条贴第 18 行，编辑区下方留白。原版 ClickHouse/Config.vue 让 ConfVM 占满卡片主体，util/Editor.ts 自动布局且禁止越过末行。已有 `d593155f` 的长文测试验证折叠、拖动和横向偏移保留。交付时 ConfigActionsReview 验证草稿和文件操作，三档窗口对照主要是 CH1 服务表。都不能识别外框满高但内部横条悬空。实测 min-h-full 无效，`5d493b4a` 按可见行和视口补白。[修正图](../evidence/macos/clickhouse/delta/config-scrollbar.png)。
2. **CH2 单来源**。ClickHouse 只有 Static，官网在组外。原版 VersionManager/index.vue 使用 Element Plus 小号组，唯一项四角均圆。`a6231a2a` 已对齐 24 pt 高度，仍沿用逐项右边线。StaticVersions 检查发布、进度和状态，未测选中背景。后审的 ui.controls 也未记录圆角。2× 实窗旧图蓝底首行左右内收 4、2 px。`360b5446` 只对单项去掉分隔线并补四角，[修正后](../evidence/macos/clickhouse/delta/static-corners.png)为 6、6 px。
3. **同一组件多来源**。用户追问后复核 Homebrew 和 MacPorts。先前已知首左末右规则，但首修仅匹配一项。PackageCatalog 验证切换成功，后审确认多项代码未变，也就沿用了旧缺陷。旧首项左侧内收 4 px，末项右侧只有 2 px。此为漏修，未发现单项修复引入回归。`454ee5cd` 才覆盖全部位置。ClickHouse 不新增来源，多项使用[共享组件实窗](../evidence/macos/clickhouse/delta/segments.png)。

## 防错与复验

本复盘提交只涉及门禁、测试、补充探针回执和文档。未改产品或重评 33 项历史结论。两套返修脚本原来只能手动运行。现按[单目标验收](../migration/README.md#单目标验收)登记，缺少结果、失败、命令错配均阻止关闭，显式目标还拒绝过期摘要。保留原六套结果，独立临时验证后用正式命令仅追加两套[实窗回执](../evidence/macos/module.clickhouse-probes.json)。

- macOS arm64 2×，重放返修前实拍。横条底部采样为空，单项和双项两端按原尺寸截取，四个旧例均被拒。修复后短文、缩窗滚到底、切 XML 返回均距窗口底 100 pt。单、双、三项共六态通过，新增检查实际选中项以及末项变为内部项时仅增加 1 pt 分隔线。
- `python3 scripts/check-migration.py --plan` 对 module.clickhouse、module.nginx 选中两项，tool.ImageCompress 不选。旧回执实测被拒。以 `--probe module.clickhouse --only ConfigScrollbar --only SegmentCorners` 复测，`--self-test` 21 项、`--target module.clickhouse`、架构检查通过。未展开其他目标验收。
- 保留首轮有效做法。CH4 用独立旧库副本读回 714，验证换目录后拒启。CH2 曾因 403 留下缺口，配额恢复后仅补测卸载，再核对程序、缓存和列表。沿用已有项目记忆与实测记录，不重复下载或重跑服务。
- 尚需人工核对各目标真实入口、不同主题和缩放、字重及折叠后实际位置。公共探针限定 2× 与 ImageMagick，不证明其他显示环境。未对 XML 折叠箭头做实点验收。历史平台限制仍见增量实测。下次从产品截止点之后的新增反馈和上述缺口续接。

## 开放项 · CH3 纵横同时溢出

复盘在 `454ee5cd` 实窗确认另一个边界。[四帧原尺寸对照](../evidence/macos/clickhouse/delta/scroll-overflow-review.png)按左上、右上、左下、右下依次为顶部、中段、末尾和返回顶部。按 ConfigScrollbar 的空根进入中文浅色窗口，先在 1200×950 打开 ClickHouse 的 config.xml，再缩为 900×560。直接以小窗开始时导航未命中，超时轮不作证据。对编辑器依次纵滚 105、500、−700 点，各次悬停再等 250 ms。底部同一采样带深色行数为 0、0、12、0。横条仅在末尾可见，顶部和中段无法直接拖动它查看长路径。未判定触控板横滚失效。

现有脚本缩窗后直接滚到底，所以通过仅证明末尾及短文件的位置。建议另行核对 NSH 编辑器横条与视口的定位，在同一实窗脚本补入以上四态及实际横拖。复盘未改产品，也不将这个开放项计入已通过断言。
