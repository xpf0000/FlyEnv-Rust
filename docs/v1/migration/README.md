# V1 迁移清单

每个 JSON 文件存放一个工作包或子功能的行为记录。工作包名与 [modules](../modules/) 中的验收文档同名。记录的原版提交以 [INVENTORY.json](../INVENTORY.json) 的 `baseline.legacy` 为准。

- 按工作包增补记录。比如快捷命令的记录在 [command-shortcuts.json](command-shortcuts.json)。
- 每个文件最多 32 KiB。新增独立子功能时优先保存为 `<工作包>/<子功能>.json`，例如 [工具箱时间戳](tools/timestamp.json)。同一工作包的记录沿用同一个验收文档。
- 行为 ID 在所有工作包间保持唯一。保留原版路径、实现、平台状态、审查与验证证据。按 ID 查找可运行 `rg -n '"id": "CS01"' docs/v1/migration`。
- 在仓库根运行 `python3 scripts/check-migration.py --self-test`。脚本自动发现分文件，检查文件大小、归属、跨文件重复 ID 与证据引用，并拒绝重新建立旧的总表。

## 单目标验收

由执行者从 INVENTORY 定位稳定 ID。先从固定原版独立调查，再按实际能力核对[项目复盘](../../../.agents/skills/flyenv-migration/references/migration-workflow.md)与[正式入口](../UI-BASELINE.md#从正式入口验收到内容区)。下面用 Qdrant 演示命令。草稿放在临时目录，已存在的记录只补差异。

```sh
id=module.qdrant
python3 scripts/check-migration.py --plan "$id"
work=$(mktemp -d)
python3 scripts/check-migration.py --plan "$id" --template > "$work/report.json"
# 首次无回执时运行下行。已有回执先看 probePlan，按影响补验。
python3 scripts/check-migration.py --probe "$id" --output "docs/v1/evidence/macos/$id-probes.json"
# 关联实测、独立后审，复核草稿后保存为 docs/v1/acceptance/<完整ID>.json
python3 scripts/check-migration.py --target "$id" --self-test
```

- `required` 从原版库存、原生声明和已确认的模块特性选取。首次接入后再看一次计划。逐组审查 `conditional`，例如涉及文件的工具按实际情况在计划、模板、探针命令上都加 `--include files --include panels`。有条件组命中时补入全部对应断言。没有公共套件时跳过探针命令，仍需真实业务测试。
- `probePlan` 列可复用候选、缺失或失效项和可用 GiB。确认生产代码、间接依赖与环境后用 supplementAfterReview 中的参数补跑，另补受影响项。空数组表示没有机械缺项。复用冻结实例和构建缓存，冷启动超时先查活跃构建。
- `--probe` 只执行登记的隔离 NSH 测试和实窗脚本。每套结果即时写入指定文件，失败后继续独立套件。保留原失败日志，可用 `--only StaticVersions` 等单独复测。关闭时重算测试与直接打开的 TSX 夹具摘要。生产实现、间接依赖和环境是否失效由后审核实。通用实窗断言见 [migration_probes.py](../../../tests/ui/migration_probes.py) 和 [direct、download 调用](../../../tests/ui/verify-qdrant-delta.py)。
- `config` 选取 `ConfigScrollbar`，用隔离 ClickHouse 配置页作为共享编辑器样本，比较短而宽的文件、缩窗滚到底、切文件返回时的横条位置。`versions` 选取 `SegmentCorners`，在同一控件动态切换单、双、三项，验证选中态、首尾圆角、内部分隔线。两项使用 macOS arm64、2× 和 ImageMagick 7 的 `magick`。可用 `--only` 分别复测，严格门禁重算实窗驱动、夹具及对应组件摘要。后审仍须从目标自己的入口核对实际使用的尺寸、主题、内容和显隐，不能用公共样本代替目标截图。见[漏验反例](../reviews/clickhouse-retrospective.md)。
- 配置和日志的查找交互分别在 `ConfigActionsReview`、`LogReader` 中执行[公共断言](../../../tests/ui/FileSearchChecks.ts)。打开、输入、关闭时核对正文位置和可见内容，追加后同时看文件、视口与计数。仅 `module.frankenphp` 追加 `FrankenPHPFiles`，在隔离窗口核对原版模板、默认副本和双通道日志。夹具不能证明真实引擎启动输出，升级时须另核实际版本、有效配置和标准流文件。见[复盘与复现](../reviews/module.frankenphp-retrospective.md)。
- 工具栏同规格图标逐一悬停，分别量点击区域、背景和实际图形中心。标签对齐、点击成功都不能证明图形居中。仅 `module.rustfs` 运行 [RustFSControls](../../../tests/ui/verify-rustfs-delta.py)，在 2× 浅色实窗核对运行行控制台和 Static 旁主页。隔离状态只验证布局，真服务和浏览器仍由专项用例验证。见[反例](../reviews/rustfs-retrospective.md)。
- 有独立侧栏入口时，查原版模块的 aside 模板和公共图标框。整窗后审要看选中行内实际绘制的图形，空侧栏截图只支持主区结论。宽字标尤其要查裁切和比例。仅 `module.minio` 运行 [MinioWordmark](../../../tests/ui/verify-minio-wordmark.py)，在 2× 浅色实窗测量五个字母，依赖 ImageMagick 7。其他图标按自身尺寸和状态核对。见[反例与复跑](../reviews/minio-retrospective.md)。
- 通过 ID 点到开关时，另验相邻文字和条件显隐。若排序在关闭时提交，分别检查关闭前预览与关闭后落盘。Tomcat 使用[专项实窗命令](../reviews/module.tomcat-retrospective.md#本次防错与验证)核对运行图标、站点抽屉与父子行。需要两套完整发行，普通组件探针不启动它们。
- 模块按照同名包、行为 ID 的模块前缀和原版注册路径归属，工具按原版组件目录归属。分散或共享记录可在行为对象中显式指定 `acceptanceTarget` 为完整库存 ID。检查关联行为的 macOS 实机记录及全部断言。支持 ID 对 PASSED 的字典和带 id、result 或 status 的数组。目标独有行为照常逐项验收。行为级 N/A 须为 NOT_APPLICABLE 并在 findings 写明依据。
- 草稿的 `excluded` 只保留确实不适用的条件组，将值填为原版或平台依据。在关联独立后审中逐行写 `组名 N/A 同一依据`。必需组不能整体删掉。组内部分分支不适用时在该项审查说明具体边界，未运行和受阻不得当作不适用。
- 每个 `checks` 项填 `behavior`、`assertion`、`artifact`、`revision`、`quote` 和 `result`。引用该行为已登记的 macos 文本证据、其中的 8 至 40 位代码提交号及至少 8 个字符的具体实测摘录。不同场景引用不同观察。实际通过填 PASSED。复用有效旧证据填 CLOSED 并补 `impact`，写明改动为何没有使这条证据失效。后审逐行写 `场景ID 断言ID 实测结论`，旧证据的同一行须包含 impact 原文。已有后审可由本轮独立复核补充增量。
- `observed` 记录真实测量。进度用同一单位记录轨道宽度和填充宽度，首帧空条、部分进度和完成分开取证。整窗以不同逻辑宽度验证最小、常宽和宽屏。菜单数组保留顺序。旧库用已有业务标记和真实回读值。不得用凭据或用户私有数据。脚本校验观测关系、证据引用和审查对应，截图语义、实际前置步骤和未自动识别的能力由独立审查负责。

目标关闭时把验收索引加入版本控制，更新 INVENTORY 对应目标为 VERIFIED。显式 `--target` 严格检查所选目标及其历史关联行为。其他目标的无关验收项和双向签章不影响本目标关闭。全库库存、行为记录结构仍照常检查。默认检查和既有 CI 自动检查新增 VERIFIED 目标以及所有已有验收索引。a84a6db8 时已在 INVENTORY 关闭的五项保留原历史结论。独立的历史行为记录不触发整项目标关闭。仅改已有模块局部功能时按变更影响复验，历史结论不能替代新验收。

共用文档可能把尚未关闭的行为归到另一模块。`--plan` 的 `parity.sharedBindings` 列出已复核的原 ID 及实际目标。仅当固定历史中两模块和行为都在进行中、旧关联只来自文档名，且原版组件目录与 Rust 入口唯一指向同一模块时，才允许按实际归属复核。当前注册须一致，目标和行为均须已验，行为须显式绑定目标。前审须引用原行为的来源。检查时只取该 ID 在目的索引中的场景，复核实测、双向证据和独立后审，不抵扣共用文档所属模块的覆盖要求。证明不足时计划仍列缺口，严格检查失败。参见[归属前审](../reviews/governance-binding-pre.md)和[独立复核](../reviews/governance-binding-post.md)。

### 按实际入口核对运行结果

`--plan` 的 `effects` 随当前入口推导，`--template` 把空字段放回对应场景的 `effects`。先对照原版定预期，实际操作后填实测值。每项由该行为的独立后审另写一行 `EFFECT <名称> <断言ID> <检查依据和结论>`。列明对照了什么、如何排除假通过。保留原场景证据、审查行和 PARITY 签名。缺数据、矛盾、截图变更、漏审均阻止关闭。

| 名称 | 数据和反例 |
| --- | --- |
| icon | reference 与 actual 各填仓库内 docs/v1/evidence/macos 下整图 path、sha256、物理像素 box 数组 [左,上,宽,高]、整数倍率 density。固定语言、主题和状态，框住完整图标槽，避开字和开关。ImageMagick 7 实测相对主背景色通道差超过 55 的前景，按倍率比较宽高，允许 1 点栅格误差。核实原版内距、缩放、合法裁切、内部形状和对齐。不要用同一图或缩小取框掩盖裁切。 |
| labels、menu | expected 和 actual 各为状态到有序可见项数组的映射。菜单至少含 empty、row，无入口填空数组。开关列出条件前后状态，纯图形用实际图形及提示识别。后审排查文字被遮、热区错、仅有无障碍名称和组件多带的入口。 |
| install、init | required 与 found 是所需发行资源和实际命中清单。selected 与 resolved 写同一选择及实际绑定身份。preparedByTest 为 false。初始化 settled 为 true，expected 与 readBack 记录非空下游结果，不能重复行选中值。newErrors 只列进入后新错误，成功时为空数组。 |
| lifecycle | owner 写带代次的进程身份，resources 写实际端口、套接字等资源标识数组。started、afterFailure、stopped 分别记录系统 process、界面 visibleOwner、实际 held 数组。选择能保留原进程的受控失败，前两步核实同一对象，重试停机后两项身份为 null、持有数组为空。不要对用户进程注入故障。 |

[推导范围](../../../scripts/migration_effects.py)包括侧栏库存、模块本地导入、组合入口另挂的页面、共用控制器和同名 Rust 模块中的高风险调用。动态分派和跨包间接调用仍需独立查证。报告中的实测值须有可复核的原始证据。结构检查不能证明数据采集真实。默认全库审计保留与 5afe97e2 逐字相同的旧验收索引原有要求。新建、变更索引及显式 `--target` 均执行新规则。自检需要该段 Git 历史和 ImageMagick 7。

## 双向行为门禁

沿用行为 JSON、目标验收索引和两次独立审查。先看 `--plan` 的 `parity`，再沿正式入口、桥、provider 和公共默认值补齐适用项。FULL 核对全部适用行为和类别，DELTA 只补影响项。类别由登记能力和已审范围取并集，见 [GROUPS](../../../scripts/migration_parity.py)。计划列出已审 ID、缺项、共享探针和候选旧证据，候选仍须核实有效性。模板只生成原有场景索引。以下字段由同一脚本校验，完整隔离样例见 [ParityTests](../../../scripts/test-check-migration.py)。

1. 实施前由独立 reviewer 在原 `*-pre.md` 写每项一行 `PARITY ` 加单行 JSON。必填 `target` 完整库存 ID、`behavior` 全局行为 ID、`platform` 为 macos、`reviewer` 与 pre 决策相同、`categories` 非空类别数组、`legacy` 原版固定完整 SHA、`source` 行为已列原版路径、`expected` 原版效果、`scope` 消费者与影响范围、`forward` 和 `reverse` 两个不同断言 ID。每个可独立失败的效果单列，合并同类时断言要能定位。公共组件另验目标入口实际继承的请求、写入、权限、失败传播和顺序。
2. 同行 `start` 为任务最初 Rust HEAD 完整 SHA，`dirty` 为相关已有改动路径到起始内容或脱敏差异摘要的 SHA-256 映射，干净时填空对象。审查正文保存可核查说明。交接、提交和压缩不换起点。缺基线保留 IN_PROGRESS 或 BLOCKED，补取原始快照再关闭。
3. 行为对象增加 `parity`，含实际效果 `actual`、未决列表 `open`、来源 `origin`、差异 `change` 和证据字典 `proof`。ORIGINAL 用 SAME，actual 直接复用 expected。EXISTING_RUST 只允许相同语义及起点未改的登记入口 `consumer`，不能批准新增。EQUIVALENT 用 INTERNAL 并写 `equivalence` 等价理由。ADD、REMOVE、ORDER、COUNT、DEFAULT、TRIGGER、BLOCK、MODIFY 必须有下列依据。UNRESOLVED 或非空 open 阻止关闭，保护冲突保留保护。确需撤销行为保留原 ID 并核验 REMOVE 的效果。
4. `authority` 含 `path` 与原文 `quote`（至少八字符）。PROJECT_REQUIRED 核对起点和当前有效条款。USER_APPROVED 引用 docs/v1/approvals 下 JSON，PLATFORM_REQUIRED 引用 docs/v1/evidence/macos 下 JSON。两者均写 target、behavior、scope、decision（差异类型）、statement（同 quote）、source（原始出处）。前者另写 approvedBy 为 user，后者写 platform 为 macos、necessity 和指向该行为已登记平台实测的 source。
5. `proof` 以两项断言 ID 为键，各含 artifact、完整 Rust revision、具体 quote（至少八字符）。断言均须 PASSED。已登记 macos 文本证据逐行写 `PARITY 目标ID 行为ID 断言ID revision quote`。复用冻结索引中完全配对的行为、通过断言、路径、原始文件、摘录和提交（旧短号对应完整 SHA）可填 result 为 CLOSED 并补 impact，说明为何仍有效。共享探针仍用原回执。保留真实入口与隔离测试的边界。
6. 后审按实际 diff、实测、引用和独立清单逐项核对。运行目标检查，核实无误后在原 `*-post.md` 记录提示的唯一行 `PARITY 目标ID 行为ID reviewer APPROVED 摘要`。摘要绑定计划、行为、适用场景、实现与证据，变化后重审受影响项。摘要不是签名。脚本无法鉴别人员身份、判定用户原话真实性、证明起点完整、条款适用或语义等价，也无法发现所有未登记副作用。独立后审须实际核验这些条件，未决不得签结。

历史资格按本仓库 3cca37462e839e5d330dd2ed3ff314ec2deebfe0 的库存、索引、行为路径、ID、内容和所引文件判定，不随 HEAD 移动。旧结论不补记反向通过。保留旧 ID，新增和修改单独核对。共享文件变化先按引用找出候选，独立核对直接与代表性消费者，复用仍有效的断言。无关文档不触发业务复验。默认检查也覆盖单独声明 VERIFIED 的新行为，目标严格检查同时要求完整索引。缺本地提交时恢复对应仓库历史，缺实测时补证后重跑相同命令。门禁不联网。
