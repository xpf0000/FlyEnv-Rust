# 帮助程序 Tomcat 证书与 Web 表单独立后审

## 范围与结论

**部分复验通过，整体 OPEN。** 上轮发现的“另一自动站点缺钥后保存或启动，Tomcat 会漏掉该站的 HTTPS”已补齐当前受管站点主路径。前次失败反例改后通过。Debian 来宾经正式应用桥签发、信任，在删钥重启后以系统默认信任完成 SNI 请求。上轮仅 Mac 的 Tomcat 站点页现已给 Linux 注入。同一结果不能外推给 Windows、系统钥匙串或所有旧配置。下文逐项记录仍有限制的路径。

- 本次为[受保护资源前审](helper-resources-pre.md) CA-02、CA-03 和关联 CA-01、CA-04 的复验，承接[初次后审](helper-resources-post.md)及[定点复审](helper-resources-followup-post.md)。只看 Tomcat 和普通 Web 编辑器影响的证书路径，不给整个 Tomcat、Hosts、PHP 或其他文件操作判定完成。
- 2026-12-28。两仓重新查 `git status --short --branch`、`git rev-parse HEAD`。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作树干净。Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加当前未提交工作区。按 `git diff a8715b64` 及 `git ls-files --others --exclude-standard` 核对，包含未跟踪的 `SiteForm.tsx`、`SiteValidation.ts`、Linux 信任实现与测试。`/tmp/flyhelper.start` 已有 `src/modules/Tomcat/Sites.tsx`、Hosts 和 Wire 等脏路径，只按能定位的代码归因。
- 复审只读源文件、合同、现有日志、截图与坐标。未自行运行构建、应用、证书工具或系统操作。下文短名代表 `/tmp/flyhelper-短名.log`，由实现者执行。原版路径省略 `src/`，Tomcat 和 Hosts 后端分别指 `crates/modules/tomcat/src` 和 `crates/modules/hosts/src`。

## 原版依据和逆向核对

| 触发 | 原版实际条件 | 新版去向与差异 |
| --- | --- | --- |
| 添加、编辑、快速改名 | `render/components/Host/Tomcat/Edit.vue`、`TomcatSiteController.ts`、`TomcatSiteSaveOperation.ts`，前端检查和目录就绪后选运行版本或当前版本，防重入，保存后更新列表、等待写 hosts，原先运行才重启 | `src/app/Composition.ts:138–142` 给 Mac 和 Linux 注入 `createTomcatSites`。`src/modules/Tomcat/Sites.tsx` 选中站点、加载、提交和排序各有状态，快编由 `SiteRow.tsx` 返回同一保存方法。保存前由模块确认部署目标，原有 generation、登记 revision 和发布归属保护保留。Windows 没有同一 Tomcat 注册 |
| 自动签发 | `fork/module/Host/index.ts:229–236` 先校验 Tomcat，`Host/Host.ts:95–117` 在 useSSL 与 autoSSL 同时开、旧自动值变化、主名及别名变化或证书对不完整时签发。无变化不查库 | `store/tomcat.rs:88–123,152–219` 对当前行使用既有记录和托管代次，主名去首尾空格、转小写，Tomcat 使用一条 SNI 名。旧别名留在记录，不加入该叶 SAN。原版通用函数包括别名。保持外部有效对，只承认本次签发的受管叶可申请系统信任 |
| 启动、增删改后的全部 XML 重建 | `fork/module/Tomcat/index.ts:154,278–307` → `ServerXML.ts:272–288 reconcileTomcatBase` 在过滤缺证的 TLS 条目前对每个双开的 Tomcat 行 `updateAutoSSL(host,host)`。快照和失败还原先于清理 | 当前部署走 `service.rs:90–124,395` → `crates/application/src/composition/tomcat.rs::deploy` → `store/tomcat.rs::deploy_tomcat`。保存走 `site/controller.rs::save_site` → Registry.save → `save_tomcat`。两者均在构建 XML 前处理缺证。单独列举、`check`、只读状态和排序不签发。恢复同组其他行不取得其系统授权 |
| 发行失败、信任被拒、结果不明 | `Host/SSL.ts:19–199` 队列串行，生成根后按固定名查询，缺失才导入，随后签叶。Unix 授权错误阻断签发，普通工具 false 与类型化错误不同 | Rust 先签发、按已提交身份重验，再向系统申请信任。发布失败不调信任，信任失败则登记仍存在并带独立错误。系统结果未知只读回，不重发写。该先后差异来自 Rust 既有信任边界，用户可观察到的失败结果仍有区别 |
| 删除、重启和回收 | 原删站成功后按证书所有者 ID 尽力清叶，不删除共享根。历史清理修正见 `361e0a02` | `site/controller.rs` 和 `site/mod.rs::RetiredLeaf` 延至旧进程不再使用时清理，`release_tomcat_leaf` 核对 revision、其他引用、所有者、标记和受管路径，保留手工文件、旧运行仍需要的文件及共享根。清理不能代替系统撤销信任 |

## XML、旧站点与补签

1. `store/tomcat.rs:4–21` 只取 type 为 tomcat 且未标记 legacyReview 的行，必须双开。证书或密钥字段为空，或绝对路径 `try_exists()` 明确返回不存在，才触发批量修复。普通文件无权访问的错误本身不会被当成不存在。相对旧路径、空白字符串、文件虽在但格式坏、权限异常、待复核旧行，不属于已证实恢复范围。原版 existsSync 和新保护的判断存在差异，不能由成功样本推导为任意旧库修复。
2. `issue_tomcat` 验 ID 和主机名，并以 `LeafProfile::Tomcat` 生成受管叶。新 Mac SNI 叶带 AKI，旧的工作中 Tomcat 叶无须仅为 AKI 换代。原站点、同组自动站点和手工证书各自有归属。主站签发的 `issued` 单独记下，其他行的暂存目录只加入待提交列表。旧根、外部保留对、共享目录和其他代次不作为删除目标。
3. 保存对动作、许可与 revision 先行校验。删除先移除目标，再处理余下行。`Sites::update_documents` 在登记锁下执行修复和回调。`site/mod.rs:214–232` 核对 Context、主机名、端口和部署文件，`site/xml.rs:226` 仍只放入实际有证书对的 TLS。修复移到筛选前，不能将校验放宽为远程指定文件。`site/controller.rs`、`service.rs` 对快照、配置发布和失败还原分别负责。回调失败，临时新对随暂存目录释放，原登记不提交。提交后保留新对。后续 Java 启动失败不等于前面已提交的注册一定回滚。
4. **上轮失败已复验。** `tomred132` 当时用站点 80 丢失密钥后添加手工站点 81，预发布回调拿到旧路径。`ca134-1` 至 `ca134-3` 三轮均有 `tomcat_sibling_repairs_follow_the_deployment_transaction`、`failed_deployment_drops_only_the_new_automatic_pair` 通过。检查同组新对在回调内已存在，回调拒绝后不留下新文件，旧 revision 和旧公钥保留。重试成功，手工行不变且没有获得信任资格。直接操作存储的夹具使用虚拟手工路径，未代替完整生产表单校验。
5. **本轮发现并修复的旧字段丢失。** 原 `Host/Host.ts:109–112` 只更新 cert 和 key。初版批量修复直接替换旧 JSON 的整个 ssl 对象。为旧行加 `ssl.extension.preserved=true` 后，`ca-red141` 两项都出现 Null。现 `store/tomcat.rs:119–122` 按对象合并两个字段，`certificates/registered/tests.rs` 保留批量保存与启动的哨兵断言。`ca142` 16 项通过、92 过滤，含上述两项。`suite136` 和 `tomcat133` 早于该细节修正，不能称为带扩展字段的系统重跑。

## 授权身份、先后和错误

- `src/modules/Tomcat/{Wire.ts,contract.json}` 与 `site/controller.rs` 的 `Change.trustCertificate` 为可省略布尔值，老客户端默认 false。`Catalog.certificateError` 和 `certificateNeedsHelper` 分开返回。应用桥请求不能指定特权根、私钥或签发者。`tomcat133` 对对象、字符串和 null 的授权参数有拒绝断言。上轮 `wire127` 早于本次字段调整，不能单独证明当前全量契约。
- `Sites.tsx` 的普通保存和快编只对非删除、SSL 与自动双开设置意图。`Change::trust_target` 在 Rust 再判动作、开关和许可意图。`Catalog::confirm_trust` 还要求当前行 issued，传已提交的 revision 和目标数字 ID。只读列举、启动、隐式补签、旧客户端、复用、手工和删除不会单独授权。`site/controller.rs:245` 的七个正反组合验证 0/1 次、提交后版本、站点 ID 和信任失败时仍留原 DNS warning。`ca134-1` 至 `ca134-3` 每轮包含 16 项 Hosts 证书和 6 项 Tomcat 站点断言，均通过。不能把同一批重跑相加成独立功能数。
- `store/tomcat.rs` 返回时注册已落盘、暂存已保留，已尝试 DNS 刷新。控制器退出 operation 和 files 两把锁后才 `trust_issued`。`store.rs::registered_for` 再核 revision、ID、冲突、type 和旧行状态，`certificates/registered.rs` 验固定代次、域名、127.0.0.1、证书链、两对私钥和根指纹。Web 与 Tomcat 身份不互用，外部对不能授予系统权限。授权中换证、登记过期或回执缺失时仍按原保护执行，不能改用名称即信任。
- Mac 复用 `certificates/trust.rs` 和 `split_dns/certificate.rs`。先验真实信任，已登记 Helper 与已核公开根才进入固定导入，仅在指明的系统非交互错误且已复验同一导入时转图形授权。无对应登记的私有根可跳过系统写操作。Linux `certificates/linux_trust.rs` 与 `split_dns/linux.rs` 绑定安装策略、当前根、用户、进程和 DER 指纹。先查，缺失才导入，最后重读真实生成包。查询错误不能当作缺失。Linux 缺 Helper 可标记维护提示，UI 请求维护不会自动重交本次站点。
- 前端 `Sites.tsx:89–116` 收下快照、清编辑态、提示独立信任错误，再等 sync。无 restart 直接结束。存在 warning 或同步失败时保留已保存结果并跳过重启，随后还会在重启前复查 revision、bin 和代次。控制器传回的证书错误本身不会阻断独立同步或单独阻止重启。与原版在生成时因拒绝而停止有区别。真实用户拒绝、证书失败与同步失败同时发生、部署中换代的 UI 消息组合尚未在同一系统测试中跑完。

## 实际系统证据

**Linux 站点信任和重建。** `suite136` 的 vfkit 离线 Debian 13 ARM64 依[Linux 验证环境](../evidence/linux/helper.md)。`tests/parity/verify-helper-linux.py:120–140` 先跑 Web 证书测试，留公开根作为样本，移掉其锚，重建并检查系统包，明确拒绝以该根已经受信的状态进入 Tomcat 用例。`crates/application/tests/helper/linux_web.rs:300–375` 执行下列链路。

1. 正式 `tomcat.ext.saveSite` 以 false 新建，明确 true 原样编辑，证书和记录不变且系统锚不存在。把名称改为 tomcat-trust.test 后提交 true，检查无 certificateError，公开锚字节与系统测试保留的原公开根相同。
2. 原样再存，核对相同条目。仅删除 ID 9241 受管目录内的密钥，调用 `tomcat.start` 后检查登记的密钥路径变化。`curl` 使用系统默认信任，经本地解析 `https://tomcat-trust.test:18447/index.html` 返回指定正文，未使用 -k 或自带 CA。停止后核对锚 inode 未变，再删站。
3. `linux_isolated_tomcat_certificate ... ok`、`Tomcat SNI verified with system trust after automatic repair`、`GUEST_DONE status=0`。这是正式应用桥、真实 Linux 系统包和 JVM 的串联结果。不能把不变的 inode 单独当作查询次数证据。另一个 86 端口 HTTP 200 测试与 TLS 验证分开。

**Mac 受管部署。** `tomcat133` 的 `crates/application/tests/tomcat_sites.rs` 两项通过。隔离数据根、真实本地 Java/Tomcat，显式自动签发，无效手工切换保持旧 XML、登记和证书。密钥移除后只列举未更改，真实启动出现新路径、revision 改变，并以指定根请求 alpha.test 的 JSP。删站后旧 JVM 仍在用的密钥保留至停服。该请求带 `--cacert`，不证明系统钥匙串已受信。旧 [Mac Web 授权实测](../evidence/macos/hosts-ssl-dns/README.md) 只适用于当时获准的普通站点和根，不当作本轮 Tomcat 授权。

**平台限制。** 当前 `Composition.ts` 及 `crates/application/src/composition.rs` 只给 Mac 和 Linux 注册 Tomcat。原 `Tomcat/index.ts` 有 Windows 入口，Rust Windows 普通 Web 的票据授权和证书测试不能替代 Windows Tomcat。Mac 与 Linux 编辑器同为 80/443 默认值。`site/xml.rs:225–285` 按表单生成端口，`site/mod.rs:225` 再验 `server_xml.rs::listeners`。`configured_port` 在 portOffset 为零时仍仅允许 Linux 使用低端口，Mac 保留起点 ≥1024 约束。使用默认端口的 Mac 保存可能在发布前失败，不能由默认值截图推导为已验证部署成功。实测 HTTPS 使用高端口，未通过放宽该限制获得成功。

## 界面、空值与失败回归

### Tomcat 站点

- 原 `render/components/Host/Tomcat/Edit.vue:123–169,212,283–326` 和 `site.ts:38–76,113–117`。默认端口 80/443。SSL 关闭不显示自动、证书、密钥和 HTTPS。开启后显示自动和 HTTPS，手工模式可输入或选文件，自动时隐藏两个文件框。这里不显示普通 Web 的问号浮层。`Sites.tsx:180–310` 与共享 `src/components/SiteForm.tsx` 保留上述触发和层级。保存与返回受 busy 保护，已有脏数据离开确认和窄屏抽屉保留。原版隐藏文件、创建目录等具体原生选择器选项未做同系统逐项实测。
- 上轮前端遗漏的校验已经接入 `SiteValidation.ts` 和 `Sites.tsx::submit`。URL 取 hostname，输入中的端口不改表单端口。原编辑器 `hosts` 明确只选 type 为 tomcat 的站点。按其他 Tomcat 名不分大小写去重，排除自己。完整编辑器与快编的名称来源分开。同步检查主机名、根、整数端口、手工成对、Context 的路径字符、重复和 docBase。提交前清理证书对的首尾空白，校验失败停在表单，修改后清错误。`tests/architecture/helper-tomcat.mjs` 有正反例，主执行者报告通过，本次未独立取得该命令的单独日志。空端口转换为 0 后新版在表单拒绝，原 `checkItem` 单独只判整数，最终还要经过端口控件与后端。
- `tests/ui/verify-tomcat-sites.py:145–176` 的 `--drawer` 通过正式入口添加，填 `https://Drawer.test:8443/page` 与隔离的高端口。先空对保存，核对名称变 `drawer.test`、未显示 Rust 文件错误和登记不变。再填两个不存在的绝对路径，等待后端 `Missing Tomcat certificate or key`，页面仍可改。开启自动、缩到 800×600，展开 Rewrite 与 Context，取消放弃、确认放弃、重新打开，无规则和手工文件框，登记未改。
- `tc-ui137` 是早期窗口结果。`tc-ui141` 有连接中断，`tc-ui142` 步骤后被热重载保护拒绝。增补空值与不存在文件后 `tc-ui143` 三段均通过且有末尾 PASS。未把重载中断计成功。该用例未在真实界面成功保存并完成图形提权，系统往返另见上文。

### 普通 Web 站点

- 原 `render/components/Host/Edit.vue:200,217,723–758` 手工证书输入使用 trim 且应在提交前检查。当前 `src/modules/Hosts/Page.tsx:359–413,512–529` 开启 SSL 且没有启用自动时，任一 Nginx 或 Apache HTTPS 端口有效、或任一文件已填，则两项都要有值，去空格后提交。空值时标示输入错误，提前返回，未进入 `p.save`、无 PHP 二次确认或写库。Caddy/FrankenPHP 独占 HTTPS 且两项均空时沿用 Rust 既有本地证书路径，这与原版通用手工必填条件不同，不能直接扩给其他引擎。
- `tests/ui/verify-site-ssl-help.py` 在临时目录使用两条已有记录，通过普通站点编辑器悬停提示、固定后点诊断、Esc 关提示保留抽屉，切手工填空白保存。`ssl140` 为早期结果，`ssl143` 新增空值路径，中英文各三段步骤通过。无弹窗，证书栏与保存按钮仍在，登记无变化，没有生成新根。用例只断言现有站点的可见结果，未专测无 PHP 的新建流程或凭此证明所有后端方法都未调用。
- 诊断在初始和仅悬停时不出现，固定后进入。中英开关垂直间距 44，浮层宽 454，高分别 203 和 337。复制与定位两个按钮同一行，高 24。坐标和原版帮助样本可结合[上轮比对](helper-resources-followup-post.md)查验。此处没有操作系统信任写入，未复核非 Mac 的系统按钮和文案在实机上的效果。

## 同状态 UI 取证

- 对比[原版坐标](../evidence/macos/helper/tomcat/renderer.log)和[新版坐标](../evidence/macos/helper/tomcat/native.log)。原版 Vue 在站点页夹具打开 Tomcat 抽屉，新版 `tests/ui/verify-helper-tomcat.py` 从正式 `App.tsx` 选择 Tomcat 项目后点击添加。脚本滚至同一底部控件位置，录英文浅色 1200×800、中文深色 800×800，实际图片均为 2 倍像素。页面背景、图标和字体栅格仍有区别，无法由这些样本声明所有页面逐像素相等。
- `tc-compare144` 的两次进入和六次取证均通过。独立解析两份坐标，关闭 SSL、手工、自动三种状态分别比较 4、8、6 个控件。两语言合计 36 个框、144 个数值，132 个完全相同。仅保存按钮的横坐标和宽度有误差，英 0.25、中 0.5625 逻辑像素。手工状态 SSL 与自动开关各 40×20，纵坐标 492 和 536。cert、key 均 388×42，纵坐标 582 和 644。HTTPS 为 296×42，纵坐标 706。未保存，脚本检查注册仍空且未生成证书目录。
- **控件框比对曾漏掉的真实文字错位。** 旧结果两语言关闭 SSL 时滚动，备注和应用基础目录占位文本越过横线。`SiteLine` 现在将失焦值和占位文字画在行内，保留真实 Input 负责编辑和辅助功能，预览层不接事件。独立目检及只读测量 `tc-compare144` 的[中文新版](../evidence/macos/helper/tomcat/native-tomcat-zh-off.png)对[中文原版](../evidence/macos/helper/tomcat/original-tomcat-zh-off.png)，两处字形物理纵坐标 144–172、288–316 对 144–170、287–315。[英文新版](../evidence/macos/helper/tomcat/native-tomcat-en-off.png)对[英文原版](../evidence/macos/helper/tomcat/original-tomcat-en-off.png)为 146–170、291–319 对 146–168、290–318。均位于 198–199 和 342–343 两条横线上方。已用 `cmp` 核对仓库六张原生截图与 144 输出完全相同。
- `tc-ui143` 和 `ssl143` 早于最后一次共享输入层调整。144 验证滚动和开关后的失焦状态。长路径光标编辑、输入法、屏幕阅读器、普通 Web 页新输入层的逐项回归，以及 Linux 和 Windows 原生截图均不由此得证。

## 保留项与复验入口

1. **CA-02** 当前行显式授权、真实 Linux 受信、旧值复用和错误分流有证据。未解的是原版先信任再签叶、新版发布后申请，授权失败的可见结果有差异。还需在获准的隔离 Mac 根上覆盖真实同意、拒绝、系统已受信和无 Helper，检查多次保存、同步、重启与真实钥匙串。Windows 先补齐 Tomcat 原生入口，不能用普通站点的票据测试代替。
2. **CA-03** 当前受管同组、删钥重启、发布失败与旧对象字段保护已复验。相对路径、异常旧对、legacyReview、历史别名 SAN 及系统尚未信任时的隐式补签仍需分开判定。重跑使用临时数据目录、一次性 Tomcat 发行目录和 JAVA_HOME。Mac 命令为 `cargo test --offline --locked -p flyenv-application --test tomcat_sites -- --include-ignored`，需指定 `FLYENV_TEST_TOMCAT`。Linux 走隔离来宾 `tests/parity/verify-helper-linux.py`，重跑前确认测试根不在系统包。不能在日常系统照抄清锚步骤。
3. 对失败边界可复跑 `cargo test --offline --locked -p flyenv-hosts --lib certificates::`、`cargo test --offline --locked -p flyenv-tomcat --lib site::` 及 `node --experimental-transform-types tests/architecture/helper-tomcat.mjs`。界面分别用 `tests/ui/verify-tomcat-sites.py --drawer --distribution <一次性目录> --screenshots-dir <输出>`、`tests/ui/verify-helper-tomcat.py --renderer-log docs/v1/evidence/macos/helper/tomcat/renderer.log --screenshots-dir <输出>`、`tests/ui/verify-site-ssl-help.py --screenshots-dir <输出>`。对照控件框之外应复看滚动后的文字。该清单是复现入口，未在审查中执行。
