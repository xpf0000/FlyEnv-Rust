# Mailpit 首次迁移复盘

## 截止点

未找到前次复盘。按[首段前审](mailpit-service-pre.md)与 Git 重建，原生占位起点 `9714cde6`，初次实现 `8f629ce2`，本轮单模块 `58dcf162..ee73a55726b74f447ebe1da23e3accb2acdf6a6d`。原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。两次可见反馈均发生在单目标交付前，未见交付后 Mailpit 返修或用户截图。先前[后审](mailpit-service-post.md)和[增量验收](mailpit-post.md)属于迁移过程。

产品截止时无未提交 Mailpit 文件。已有 Homebrew 目录、升级、wire、ManagerTable 和测试差异随工作区参与过验证。其中 revision 展示与 PackageCatalogUpgrade 第 11 例尚未提交，不能从截止提交单独重建该结果。下次按内容去重。其余工具、主题、Skill 等既有改动未纳入。下述复盘只改检查、驱动和说明，未重开验收。

## 漏验链与反例

1. **清日志，mailpit.config-log。** 首段清空成功只证明可写。显示 A 后改配置为 B，确认回调丢失游标，旧版清空了 B。合入 `ce96d154` 后传 expectedId，同句柄核验，另测原路径轮转。[首次复现](mailpit-service-post.md#清空日志的复现和修订)与现有 log_confirmation 回归保留，未重复破坏性操作。
2. **首次选版和启动，mailpit.entry-rows、mailpit.dual-listener-inbox。** 旧窗口注入 PATH 且先点行，只等待数据库文件出现。到 `58dcf162` 已有先断言再操作的规则，旧脚本仍能掩盖默认选择错误或未就绪。虚拟侧栏要先滚动；`20242305` 的 label-only 限制在 `14c2b8fb` 移除。磁盘首选正确，组合超时本身不能证明选错。后续遇到连接被拒，改等双端口同 PID 和就绪，旧日志按钮改为实际快捷键。保留冷暖缓存对照、旧代退出和 `09f6c9e7` 的单次异常通知检查。
3. **配置交接，mailpit.config-log。** 首段只做本地捕获。完整迁移时前审沿用了该限制，`20242305` 有 44 项仍拒绝外发选项。最初测试把 14 个布尔项误计为 16，修正计数仍检不出错配。`8d4b8d9a` 又将两个 false 改成 true 迎合后台校验，测试跟着改，双方共享了错误预期。用户先要求完全对齐原版，后明确模块自身功能与模板问题不由 FlyEnv 验收。`b0c80232` 恢复默认值和 MP_ 透传，撤掉 MP_TAG 等引擎规则。后审同时拦下通配地址切换误撞自己的旧监听、无后缀数据库及 .out 被拒。`49cc012d` 补外部路径和恢复默认。今后用固定 Config.vue 和 launch_command 的实际环境分开核验，勿把外部投递当成前置条件。
4. **安装、浏览器和卸载，mailpit.releases、mailpit.brew。** 安装校验漏用扫描回退，`8d4b8d9a` 统一。下载已结束再点会打开卸载框，改在 0 B 跨页取消并查无发布。通用弹窗运行成功也会漏掉原版内联 PTY，`1f02814b` 改后核对回连与取消。`a336eee2` 前只等收件箱按钮和停机删除；两次照搬外部 bin 的选择器均超时，受管行改用 poc-版本。随后实测点击交接、运行中取消保留 PID 和确认卸载。仍有假阳性，旧脚本在整段 lsof 中分别找 PID 和地址子串，无需两者属于同一连接。
5. **计划缺项。** 既有门禁从 manifest 推导，公共配置面板和 Brew 内联终端等无独立声明。原验收手工加入六组共七项，自动计划仍只有 28 项，下一次可以把适用项误排除。现在按 module.mailpit 固定补选，未将单模块条件推广到其他服务。

## 本轮验证与余项

- macOS arm64。用 git show 读取旧版 Fields.ts，不执行历史产品。新 [目标检查](../../../scripts/check-migration.py)拒绝 `20242305` 和 `8d4b8d9a` 的第 11 项 UI 绑定，接受 `ee73a557`。同数改值、换序、错文件选择器、错布尔项均有[门禁负例](../../../scripts/test-check-migration.py)。校验依赖当前静态声明格式，改为动态构造时需调整读取方式。
- `python3 scripts/check-migration.py --plan module.mailpit` 自动选齐 35 项和 10 个探针。Neo4j 仍为 28 项、regex-cheatsheet 仍为 7 项，仅对照计划。`--probe module.mailpit --only TerminalProviders --output "$TMP/probes.json"` 通过，回执存临时目录。`--self-test` 和 `--target module.mailpit --self-test` 均通过 24 项。未改历史回执。
- [窗口驱动](../../../tests/ui/verify-mailpit-delta.py)点击前后做差，排除宿主并配对精确 PID 和反向端点。回放本机临时 mp-rec3，13439 与 83394 的三对连接均命中。PID 子串、端口前缀、错配对端三种变体旧判断均通过，新判断均拒绝。另用两个 Python 进程实连回环，验证宿主和已有连接被排除。未重新下载、启动浏览器或测试邮件功能。只有历史截图和[观察摘要](../evidence/macos/mailpit-delta/README.md)入库，临时日志未入库。
- 新连接仍需人工核实客户端身份与浏览器实际路径。原版渲染夹具侧栏为空，窗口对照仅支持目标内容区结论。系统 Brew 没有写入，既有 Neo4j 类型错误不在本轮范围。未发现需本轮修改的 Mailpit 产品行为。
