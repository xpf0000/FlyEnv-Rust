# module.tomcat 首次迁移复盘

## 覆盖边界

2026-12-24，macOS arm64。原版只读 master `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust main 起点 `75bc79e825d7acd012b64262f401c29daf0287f3` 至 `4c6287a11e98420c17d413640c0413ef14a34d15`，共 21 个本地提交，最后产品改动 `0149d594`。未查到先前 Tomcat 复盘。按[前审](tomcat-pre.md)、[历史后审](tomcat-post.md)、[行为清单](../migration/tomcat.json)、[实测索引](../evidence/macos/tomcat-gate.md)、可见答复及项目记忆重建。7d2e3507 与 6608f812 是中途交接，只有末轮报告完成。未见交付后产品返修或新的用户故障样本，其他会话未知。

起点已有未提交 AGENTS.md、迁移 Skill、单模块任务书及未跟踪双向任务书，按前审指纹核对，只作规则背景。未提交产品增量为零。运行日志 navRust、siteTrees、treeAligned、labels 等仅在临时根可见。旧图标有提交快照，站点中间失败图没有独立版本，不能从最终同名截图还原。下文短 ID 均属 tomcat。

## 动作、漏验与反例

1. **查看日志、选择安装、启动及停止**（catalina-log、discovery、installed-foreground-jvm、base）。起点 JSP 成功未证明打开的是原版 Unix 单页 Catalina，a7f64681 直接核对编辑器及无分段。随后发现固定路径不等于原对象，旧 TempDir 在同名替换后停机删掉哨兵。0962e780 复核目录身份与私有凭据、拦截另一安装包含已选 base。cc14ae39、ddadf01a 至 b8ab77d7 继续补初始化中断、运行目录替换、登录环境和停机超时。只复制五个探测文件时，选中与重开均通过却缺 conf。改用完整发行，同时验 base 和无错误。早期“无有效行”还误用了初始化失败允许重试的预期。[发现用例](../evidence/macos/tomcat-discovery.md)和 [foreground、--transition](../evidence/macos/tomcat-readiness.md)分别保留单 jar 失效、替换哨兵、暂停自有 JVM 后仍受管与再停。首次日志只等五秒漏掉缓冲 GET，改查停止刷盘后的内容。
2. **安装与重试**（static、brew）。7cc514a3 接入静态页，05a50a6b 补旧缓存。只测正常发布分不出截断、可解压却缺启动文件。ddadf01a 按用户决定分开自动重下和手动再试，[用接收字节及发布目录判定](../evidence/macos/tomcat-static.md)。常规搜索包含裸名，掩盖公共查询默认补裸名。65bed120 按答复只查询搜得项，空结果、失败及仅有版本配方时核对实际 info 参数、保留错误。[对照 MariaDB](../evidence/macos/tomcat-brew-impact.md)防止专属策略扩散。
3. **保存站点与配置**（site、config、consumers）。12839597 到 d349d48d 补站点发布回滚和 hosts 确认，45e8aaa5、043082b4 到 c806f7bb 补菜单、按站点隔离、轮转日志与原生二维码导出。无日期文件可读不能证明读到本次访问，单站点也识别不了串读。用本站 GET、其他 ID、无效日期和无日期回退区分。[日志命名与手写配置边界](../evidence/macos/tomcat-site.md)来自用户决定。6e92ee02、103c23c2 到 0149d594，另存成功仍可能误写原文件，切页成功也不代表通知没有遮挡。保留实际同名取消和覆盖、受管目录拒绝、两份 XML 不变、[冲突端口旧 JSP 仍可用及重试后换 PID](../evidence/macos/tomcat-config.md)。导入与导出共享最近路径，改在各自操作后立即重开。TC11 初稿误写通知不遮挡，后审核回原记录，实际须先关闭。
4. **侧栏、菜单及站点操作**（navigation、site）。起点 ui.frame 已要求量可见范围，c4e5cba7 已有 MinIO 经验，前审也列出 30 点及内距 5。4fc2309d 的 navRust 验开关、JSP 和页签却没量图，也没点开行菜单。公共默认图形裁切、额外详情及空表 Browse versions 直到独立后审才识别。0149d594 改 20 点等比，逐项验两条命令与空态。[实窗与隔离 shell](../evidence/macos/tomcat-consumers.md)核实实际版本。站点测试也曾按 ID 点击无可见文字的开关，单行正常增删覆盖不到子域、重名及排序。第一版树展开使备注错列，siteTrees 仍绿。修正缩进位置后 treeAligned 通过。[后审](tomcat-site-post.md)还核对了行内切焦、重名不写和红框。两处共同盲点是已操作控件却只断言业务结果。
5. **计划推导**。1fc8ff05 已给 Apache 补间接能力。Tomcat 的 manifest 不列 Hosts 抽屉、JDK 冷启动和共用控制器，旧规则也未匹配本模块。结果是 28 个场景和 9 个探针，靠人工补到 37 和 10。正式交付已有这些证据。旧规则不会强制阻止错误排除，独立后审与已有签名仍另有约束。

日志拒读保留错误及自动恢复、外部目录逐套重选、不转换 startup.sh、取消 HEAD、退出仅同步状态和 hosts 失败留记录等见[原决定与验收](../modules/tomcat.md)。这些属于用户选择，不计作重复缺陷。

## 本次防错与验证

只改检查、测试及文档。临时测试根与正式回执分开，未更新任何历史签名、验收结论或库存。未重复真实包写入。可用隔离发行和 JDK 21 在仓库根复现，`T9`、`T10` 为含 bin 和 conf 的 9.0.120、10.1.63 根目录，`OUT` 取新目录。

- [推导规则](../../../scripts/migration_acceptance.py)按模块补 interaction、files、panels、terminal、cache、wire、drawer、dependency。[门禁负例](../../../scripts/test-check-migration.py)逐组拒绝 N/A。临时复制验收索引、后审、模块声明、探针及证据，每次移除一组场景并追加对应 N/A 说明。直接调用 check_target，修改前完整样本与八个删减样本均通过，修改后完整样本通过，八个均报 mandatory group excluded。此处隔离验证适用性，未伪造或重签 PARITY。分别运行 `python3 scripts/check-migration.py --plan` 加 module.tomcat、module.apache、tool.EncryptDecryptText。Tomcat 新增 9 项必检和 TerminalProviders，后两者 32、8 项计划逐项不变。`python3 scripts/check-migration.py --self-test` 44 项通过。
- [导航脚本](../../../tests/ui/verify-tomcat-consumers.py)按已有 MinIO 方法调用 ImageMagick 7，限 1200×800 浅色展开、仅 Tomcat 运行的图标列。原版 [aside 夹具](../evidence/macos/tomcat/original-running.png) 2× 绿色范围 40×29。用 `git show 4fc2309d:docs/v1/evidence/macos/tomcat/tomcat-nav-running.png` 取同状态旧图，check_running_icon 拒绝 36×35，修后存图 40×28 在每边 ±2 像素内。只量外框，内部形状与遮挡仍须人工对照。
- [站点脚本](../../../tests/ui/verify-tomcat-sites.py)在三行树同时检查父子备注列、悬停浮层和关闭前预览。抽屉核对 SSL 打开前后的文本变化，保留缺证书时不写、重开与取消。源依据为原版 Host/Tomcat/Edit.vue 的 span、ListTable.vue 的 default-expand-all 和备注浮层。专项用例依赖本地发行，不由 --probe 自动启动 JVM，审核时查下列命令的独立结果。

```sh
export JAVA_HOME=$(/usr/libexec/java_home)
OUT="$(mktemp -d)"
python3 -B tests/ui/verify-tomcat-sites.py --distribution "$T10" --screenshots-dir "$OUT" --tree
python3 -B tests/ui/verify-tomcat-sites.py --distribution "$T10" --screenshots-dir "$OUT" --drawer
python3 -B tests/ui/verify-tomcat-consumers.py --distributions "$T9" "$T10" --screenshots-dir "$OUT" --navigation
```

实测三项退出 0。首次 tree 遇冷构建，Native 描述阶段 8 分 30 秒，macOS 宿主未就绪即触发 900 秒超时，未执行断言。等待同一构建结束后 drawer、navigation 通过，再单跑 tree 通过。drawer 验证 Automatic SSL 隐藏再出现，缺证书不提交。tree 验证备注从一份到浮层出现的两份，改变置顶时预览、关闭后显示和注册表顺序一致。navigation 前后均为 PID 35181、端口 50784、JSP Group 10，实窗图标 40×28，最后停机。另用 `python3 scripts/check-migration.py --target module.tomcat` 确认既有完整索引符合新规则。以上只验防错增量。

## 仍开放

- 保存成功通知覆盖 web.xml，首次点击不能切页，关闭后可操作。建议限定在共用通知热区核对。Java 预设重开进入模块前已有 Fail，隐藏 Tomcat 仍出现，早期调试宿主崩溃重试通过。两者根因未定，不归因为 Tomcat。
- 树样本三行，未测长列表行定位。文字存在不保证未被遮挡，仍需同状态截图。既有目录替换反例覆盖先换后停，没有证明核对身份到删除之间并发改名安全。建议单独验证该时间窗。本轮未改产品。
- 下次以 4c6287a1 之后的产品变更和上述未决项为界。本次复盘提交仅含本页、迁移 README、规则和自检脚本及两份专项脚本，不计为产品返修。

## 增量复盘 · 公共门禁

2026-12-24。用户在首次复盘后追问公共收益，随后指定按新版任务书补公共保护。历史范围和产品截止仍为上文的 75bc79e8 至 4c6287a1。本轮从 5afe97e21cf0b9ff7bed0af3c65c1449a0a2e4de 续接，无新增产品提交或产品工作区差异。另读未提交新版复盘任务书，连同原四份用户文件只作背景，不提交。沿用原版 c39c72df、专项实测和开放项，未重新签收 Tomcat 或其他产品。

### 重复原因和适用边界

- [MinIO](minio-retrospective.md) 到 f4848493 的字标裁切与 Tomcat 是同一条断链。共享 Aside.tsx 默认 18 点，contain 取模块配置。c4e5cba7 的 MinioWordmark 只被专名选中，RustFS、Neo4j 的几何检查也限指定页面。原 ui.frame 有审查文字，机器只验窗口宽度和两个布尔值。初次复盘把测量放进 --navigation，仍靠人点名。现在按侧栏入口从原版和实窗分别量前景，保留字母分段、图形细节和具体软件尺寸的专项依据。
- [Mailpit 首开](mailpit-retrospective.md) 已防预点行，Tomcat 仍能在缺 conf 时通过。原 installations.first 只拒绝预选与预点。MinIO 组启后回页失联和 Tomcat 停机超时伪停也说明，真实进程成功与页面状态可能分离。公共检查绑定发行资源、下游对象、动作后的新增错误、进程与资源。JVM 归属、Valve 文件名、JSP/SNI、权限恢复和具体停止协议仍由专项验证。
- 5afe97e2 用名字补八组条件。另一服务、拆分页面和声明遗漏依然可能漏选。此次从模块入口及导入、Composition 额外挂载、控制器和后端调用补推导，去掉 Tomcat 专名选择。还查明旧 Qdrant 负例错误。VersionDocuments 通过 configToolsFor 继承 importFile/exportFile，Conf 实际有原生面板。改作正例，以无入口和未挂载文件作负例。

### 自动路径及对照

[正常流程和字段](../migration/README.md#按实际入口核对运行结果) · [推导与校验](../../../scripts/migration_effects.py) · [隔离反例](../../../scripts/test_migration_effects.py)。以下 A 为 Tomcat，B 为没有本轮专属分支的 n8n。两者使用真实源码、库存与导入，隔离构造观测和回执，另跑没有 capabilities 的 module.example。三者均按 plan → template → audit 调用和命令行相同的选择与关闭代码，无手选场景或探针。每次只改一项，逐一核实预期错误，恢复后通过。测试不代表 n8n 产品或 NSH 新实测。

| 上轮经验与触发 | 默认拦截和恢复 | 合法差异及人工核对 |
| --- | --- | --- |
| ①⑧ 侧栏图形、截图量化 | ui.frame 按 PNG 摘要、逻辑宽高拒绝裁切及换图。另在未登记目标回放 4fc2309d 的 36×35 和 MinIO 的 36×34 均拒绝，40×28 和完整字标通过 | 1× 对 2×、留白不同通过。Tomcat 用原版 40×29，MinIO 缺同状态 Vue 整图，用历史认可的 30 点字标宽度及独立绘制包围框，未冒充原版。公共阈值按背景色差，字标量得 60×10，专项蓝色阈值为 60×8。形状、位置、低对比度和合法裁切仍需同状态后审 |
| ②③ 开关、菜单及默认项 | ui.controls 拒绝有 ID 无可见标签，ui.extras 拒绝空态 Browse 和行内 Details，恢复原条件文字及顺序通过 | 无入口页不选。原版仅图形时核图形和提示，文字位置、遮挡及未列入预期的入口由后审查 |
| ④⑤ 完整发行、下游初始化 | installations.first 拒绝只留 bin、代建结果、绑定另一安装。core.entry 拒绝未完成、回读空、后台新增错误 | 发行多带无关文件通过。人工核对清单来自原版、下游结果不是复述选中值、旧消息与新错误的分界 |
| ⑥ 服务启停 | service.transition 拒绝进程不符、失败时界面丢 owner、停机后仍占资源。恢复同一进程及释放记录通过 | 无服务入口不要求。选择能保留进程的失败输入，后审核真实 PID、端点及重复操作 |
| ⑦ 间接能力 | 逐组错误 N/A 被拒。未登记夹具另挂 Sheet、Java 环境和缓存命中八组，终端失败回执不能关闭 | 注释、未挂载页面、无面板工具不触发对应项。静态推导不能穷举动态别名、跨包转发与运行条件 |
| ⑨ 构建与磁盘 | probePlan 自动列空间、复用候选及最小补跑命令。Tomcat 10、MinIO 11 份匹配，n8n 缺 7 份。隔离改一份只补 InstalledRows，失效回执拒绝。默认调度模拟 TerminalProviders 退出 7，复用其余三份，只补一份后通过 | 复用上轮冷构建等待 900 秒、同一构建结束后定向通过的对照。不自动清缓存、跳过受影响项或承诺耗时，确认间接影响和冻结环境后再复用 |

分别运行 `python3 scripts/check-migration.py --plan` 加 module.tomcat、module.minio、module.n8n、module.qdrant、tool.EncryptDecryptText，并核对 n8n 的 --template。A、B 均自动生成六项，文本工具零项。缺任一观测或独立 EFFECT 行均拒绝。完整签名夹具还验证标签错误阻止关闭、恢复通过。显式 --target module.tomcat 和 module.minio 均按预期拒绝缺 init 的原索引。默认检查保留原历史，未补写回执或改动签名。自检中的探针调度只模拟进程返回，图像测量实际执行。未重跑有效旧窗口。最后执行 `python3 scripts/check-migration.py --self-test`，默认审计与 49 项自检通过。本次仅有规则、测试和两份文档增量。下轮以本节覆盖的公共规则与上文产品边界为准。
