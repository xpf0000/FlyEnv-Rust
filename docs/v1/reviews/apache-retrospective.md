# Apache 首次迁移复盘

## 范围

未找到更早的 Apache 复盘。按[服务前审](apache-service-pre.md)重建起点 `6d50725a80aa653099196ee88e9e7bf9e186941c`，首次实现 `758fd487`，本次单模块从 `df29e2b2` 到部分交付 `fecb9e1f`，再到两次反馈后的产品截止点 `180514962b682177891e08c6b5483c2813fc81f8`。原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。仅覆盖本会话可见反馈及可查历史。调试启动用于观察，未见用户另附截图。

截止时无未提交的 Apache 专属改动。已有 Homebrew、wire、共享 UI、Tools、迁移 Skill 主文件及状态文档等工作区差异未纳入。实窗用当时工作树，无法据单个提交复原全部共享界面。下列历史证据已入库，本机只读复核的临时日志、调试根和本轮探针回执未入库。复盘只改测试、门禁和说明，不修改产品、库存、行为结果或正式回执。

## 为什么同一个问题修了两次

1. **首次打开配置，apache.config。** 首段以私有高端口、安全进程监管为范围。到 `319b3221`，原版 #resetConf 和 `924d7d10` 加入 Timeout 120 已知，[前审](apache-delta-pre.md)仍沿用私有模板。`6dbbdd86` 的旧稿五项合并是手动导入，无法证明自动初始化。首次交付[画面](../evidence/macos/apache-delta/raw.png)只有四行。configRead 提前创建 87 字节主文件，恢复取常量。实窗以出现私有 Listen 为成功条件，把新版文档回放给原版 Vue，因而看不出模板来源。旧规则已要求核对默认值、手改键和实际启动，但 config.persist 和公共 ConfigActionsReview 只查交互，不会运行原版初始化。full.template 当时明确 NOT_RUN，目标保持 PARTIAL，未发生错误关闭。
2. **第一次反馈指出原版有默认文件。** `acc0ffc4` 补了 -V、独立副本和恢复草稿。缺文件测试先报 NotFound，修后通过。首次实窗因热更新作废，冻结后复测。新检查要求两文件相同、出现 DocumentRoot、语法通过且能恢复 120。[返修画面](../evidence/macos/apache-delta/default-restored.png)仍是摘取少数值后另拼的受管内容。主文件、副本和检查共享了相同假设。审查核实了文件保护，未用原始发行内容否定这套替代方案。默认文本还在页面挂载时缓存，未让副本在点击前变化。
3. **第二次反馈明确不要自制默认配置。** 这澄清了原有业务要求。原版 Conf/setup.ts 打开缺文件时只读，首次启动才从 SERVER_CONFIG_FILE 全文定点改写，按 md5(bin) 建两份。`18051496` 以固定原版函数和同一安装源独立比较，[启动前](../evidence/macos/apache-delta/config-before-start.png)和[恢复后](../evidence/macos/apache-delta/config-original-restored.png)分别取证。原有 SHA-256 改稿只迁入主文件。复核实测日志，Homebrew 2.4.72 与 Apple 2.4.59 四份分别匹配，两套路径长度不同，不能拿固定字节数代替内容比较。两轮通过数从 28/41 到 29/42、30/42，新增 default.pair 与原有 full.template 含义不同。

## 同期复核

- [服务切换](apache-service-post.md)最初只验单行。普通 A→B 与启动组指令身份不同，`3895002e`、`461e6ae2` 以候选占用、原 PID/HTTP、目录与登录优先级分别核验。启动诊断 `1bdcc116` 只读本次追加并测静默退出、143 和缓存重开。143 不能独立认定信号。
- [站点](apache-host-sites-post.md)的 `5fafd830` 删除登记后遗漏日志，`aaf9aedb` 先补反例，`fe7b8324` 按稳定 ID 和运行代次回收。保留兄弟站点与失败重试。[增量后审](apache-delta-post.md)还拦下 Host 子串误中 X-Forwarded-Host、清空错轮转文件和图标实绘 54→32。成功依据分别是按请求头计数、替换文件后核对原件和测实际像素。
- [包和文件面板](../evidence/macos/apache-delta/README.md)的真正入口不能合并计分。系统命令真实装卸、应用内取消及夹具 PTY 恢复是三种证据。临时 ap-panels10/11 日志显示确认响应超时和 AX 定位失败，不能据此断言产品取消逻辑损坏。另存、系统选择器取消不能覆盖合并确认取消。

## 本轮防错及验证

- 旧自动计划只从 manifest 推出 25 项、8 个探针。Apache 通过共享组件接入的文件、面板、嵌套交互、终端、缓存和协议仍可被排除。旧规则运行[新门禁测试](../../../scripts/test-check-migration.py)先失败两项。按[验收计划](../../../scripts/migration_acceptance.py)补选后 module.apache 为 32 项、10 个探针。对照 module.nginx、module.mailpit、module.neo4j、tool.regex-cheatsheet 的 --plan 输出逐字节不变。
- macOS arm64，执行 `python3 scripts/check-migration.py --probe module.apache --only ApacheDefaults --output "$work/probes.json"`，同命令单独选择 TerminalProviders，均退出 0。使用临时目录。旧正式回执缺 ApacheDefaults，实际被拒绝。缺失、失败、命令错误和摘要过期均有负例。--self-test 27 项和架构检查通过。
- [ApacheDefaults 实窗](../../../tests/ui/verify-apache-delta.py)使用受控可执行夹具、带空格的安装目录和不在应用数据根的相对配置。先证打开页面零写入、缺源启动不造文件，再放入带随机注释、重复日志和嵌套段的源文件。故意在语法检查处停止，核对源文件未变，两份 878 字节均匹配[原版函数](../../../tests/parity/apache-default.cjs)。打开后替换默认副本，读到 123，恢复 120，显式保存前主文件保持 137。此探针未运行真实 httpd 或系统包操作。
- 在临时副本回放旧调试根的 87 字节单文件、1324 字节自制副本双写、同时改错同一字节、只换副本，四项均拒绝，正确文件通过。仅归一化临时根与文件名，未执行历史产品。自制副本双写、两份同时改错这两种输入仍相同且含 DocumentRoot，能通过旧内容判断。独立复核还发现 Node 的 warn 模式能令异步断言报错却退出 0，复现后显式设置失败码。探针内再用同长度注释替换，先只改副本再改两份，warn 模式均退出 1，恢复原件后通过。
- [工作流](../../../.agents/skills/flyenv-migration/references/migration-workflow.md)补充来源与运行效果分验。仍需人工核对真实安装版本、来源、界面与运行差异。原版函数对比需要相邻 Git 仓库和支持 stripTypeScriptTypes 的 Node。受管进程仍只应用部分指令，完整落盘不能证明自定义 Include、模块或外部目录生效。现有 `apache.config` 合并确认失败及 11 项未运行见 [NOW](../modules/apache.md)。本轮未重新验收这些项目。
