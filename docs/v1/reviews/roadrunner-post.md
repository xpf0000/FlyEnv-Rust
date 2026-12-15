# RoadRunner Rust 独立后审

rr_post 核对固定原版 c39c72d 的 fork/module/RoadRunner/index.ts、RoadRunner/ProjectEdit.vue 与 project.ts、LanguageProjects/Project.ts，主清单与独立前审，以及 c8bc6d9 后工作树的实际 diff 和未跟踪 Rust 模块。仅读取现有测试结果，未启动 Cargo、NSH、外部服务或系统安装。

## 需复核的风险

1. RR5 高优先。core/src/files.rs 的 save_checked_config 在 formatted == old 时提前返回。新增的 update_projects 将 save_project_config 放进 save_private_config_after 的 ready 回调，注册 JSON 相同时回调会被跳过。例子是已经保存 Fileserver 后手动删除 .rr.yaml，重开编辑不改字段直接保存，应按原版重建文件。还可能在无记录变更时忽略配置冲突。建议相同内容时仍调用 ready 并复查目标身份及 revision，保留注册文件本身不变，加未变更保存的成功与冲突回归。
2. RR4/5 旧 Custom、Octane 项目可带已有配置。原工作树保留路径但编辑器不读取这两类配置 revision，保存会误报冲突。后续变更已限定 full 为 Existing、Worker、Fileserver，其余仅同步已有配置端口，源码已修正。建议补旧键携带配置并完整保存的用例。ProjectRuntime 声明处原错移的 cfg(unix) 已归位。
3. RR3 首版 TSX 以 roadrunner 为包前缀，实际是 packages/rr-版本/rr。随后工作树已在 Module.tsx 指定 archivePrefix 和 archiveExecutable 均为 rr，符合 ManagedArchiveSource 的精确匹配。已有 provider 卸载验证，窗口确认、运行中卸载和取消仍需实测。
4. RR5 仍有跨文件失败边界。运行记录变更时 commit_registration 先校验候选、复查记录、停止后持锁保存，并在失败且旧记录仍相等时恢复。配置成功后若注册表发布或后续 shell 步骤失败，已写入的配置不会撤销，旧服务可能用新配置恢复。手动加号是显式独立动作，应保留。普通保存建议针对部分失败提供明确提示及实测，避免误报旧端口仍可用。
5. RR5 限定项目内普通单链接文件、拒绝应用和系统根、路径穿越以及符号链接、复核 inode 与摘要、缺失时 no-clobber，符合保护边界。原版允许的外部自选配置尚无独立授权流程。当前检测与修改共用整行 address 正则，原版修改使用首个匹配前缀，尾部自定义内容有差异。普通启动没有额外改写配置。
6. RR6 MCP 独立 8080 服务、版本配置和日志未见实现。现有语言项目入口、组控及项目日志不能替代它。

## 已验证与待验

- RR2 发现 rr 及旧版目录、旧路径和受管收据校验复用既有目录和二进制身份缓存。按父目录 --version、version，成功合并 stdout 和 stderr，保留错误、失败可重试。原版同名正则及四段版本、后备命令与缓存测试通过。
- RR3 OneEnv 供目录，官方预构建 GitHub 资产按 macOS 架构分流，2025.1.15 逐资产固定摘要，其他版本要求 GitHub SHA256，未实测其可用性。解包支持单层目录或根，校验 Mach-O 标头、0755 和实际报告的版本，拒绝未经确认的删除。原版 xattr 修复、Intel Mac 及其他版本未验证。
- rr-test.log 8/8，通过六类关键点，包括旧字段重复读取、候选和快编、受管命令、模板、链接拒绝、版本探测与安装。29 个 arm64 候选中选择 2025.1.15，已缓存归档下载 0 字节，11.13 秒。rr-cold.log 1/1，143.51 秒，19168733 字节。两次均 Installed，无警告，SHA256 cc0521bd31478cc39403c2f090fc73db45e87e33a66b6783e9bcf096f321729a，实扫命中且确认卸载目录消失。rr-wire.log 核对 63 类型与 289 个模块方法并拒绝注入漂移，包含 inspectProject 和 createConfig。
- 上述结果不证明真实项目运行、重启、并发冲突、系统选择器和独立 MCP 入口。首次审查结论为 RR2 和 RR3 的已测 provider 路径通过，RR5 须复核相同记录保存，RR6 继续实施。

## 修订复核

工作树 files.rs 的相同内容分支已加入 ready() 和发布前路径及摘要复查，新增 unchanged_registration_still_runs_preparation_and_rechecks_the_revision 覆盖准备失败和并发写入。第 1 项已有源码修正，实际 Fileserver 无变更保存重建和跨文件部分失败仍按主线结果验收。
# RoadRunner 独立 TSX 后审

rr_ui_review 先查 c39c72d 的 RoadRunner/ProjectEdit.vue、project.ts、LanguageProjects/index.vue 与 Project.ts 以及 docs/v1/reviews/roadrunner-pre.md，核对 c8bc6d9 后工作树、新增模块、共享编辑器、桥及 tests/ui/verify-roadrunner.py。仅审查源码和已有证据。本次没有运行 NSH、构建或启动服务。对应的 rr-appkit.log 审查时尚无窗口结果。

## 需修订与复查

1. RR5 快编会重写命令。LanguageProjects/Module.tsx 的 save 对快编和完整编辑都用 options.presets.forSave，RoadRunner/Project.ts 的 forSave 调用 generate。旧记录只要含 rr serve 即可被推断为 Existing，原命令 rr serve -c alt.yaml -d 仅改备注就会丢失 -d。原版 LanguageProjects/index.vue:579–608 快编更新路径绑定、版本、端口、备注及环境，Project.ts:84–111 只补空命令。建议单独处理 RoadRunner 快编，保留非空命令，单测带参数的旧记录。共享 Swoole 的命令准备规则不同，应保留。
2. RR4、RR5 目录失焦后紧接着点击预设可能漏发现。ProjectEditor.tsx:75–97、预设 onPress 作废在途目录探测并立即执行非目录探测，lastDirectory 被提前标为已看过。目录从 A 换到 B 时旧 launchScript 可能仍指向 A/.rr.yaml，新目录里的 rr.yml 可能被跳过；初次输入时也可能直接走 B/.rr.yaml。建议保留目录结果的路径和修订号，显式选中的预设优先，显式改配置路径才放弃旧探测。手填端口通过请求返回时比较 primary 防止普通迟到覆盖，但若探测失败后保存重试，旧值已作为新的请求基线，配置端口可能覆盖用户手填值。可按当前目录或配置路径维护手动端口编辑状态。
3. RR5 配置冲突恢复。新增项目探测后文件被外部修改，保存会正确拒绝，reload 对空 id 没有 fresh，失效 launchRevision 未清，下一次保存会继续拒绝。加号失败仅显示 message，没有 reload，inspect 也按已捕获 revision 跳过。建议给冲突提供显式重读当前配置的动作，保留无关草稿及用户端口，未确认时继续拒绝变更。
4. RR4、RR5 原版 onConfigPathChange 按预设重算 roadRunnerConfigManaged。新版手动输入或选择配置路径只清 revision，旧 Worker 记录若带 false，选新配置仍不更新 PHP 命令。原版 refreshPHPVersion 在挂载与保存按 PHP 路径重查，当前仅 onChange 更新 launchPhpVersion，可能显示过期标签。需覆盖同路径版本替换和已移除的 PHP。选择器调用 chooseProjectLaunchFile 返回纯路径，不授权外部配置写入；当前项目外配置明确受限，隐藏文件选择和创建目录未实测。
5. RR4、RR5 共享 prepareProject 验证额外端口，但预设抽屉没有对应控件。若旧项目 additionalProjectPorts 无效，点保存或加号可能无提示失败。保留旧数据，提供明确、可操作的错误处置。原版加号不依赖无关端口。

## 已对齐的路径

- RR1 Composition.ts 挂载 createRoadRunnerModule，语言侧栏第 7，28 点图标。项目、安装表、Static，未添加独立服务开关。静态包已指定 rr 前缀和可执行文件，受管卸载仍需窗口实测。
- RR4 ProjectEditor 600 点抽屉，备注/目录、RoadRunner、五预设、条件 PHP、端口、条件配置及加号、命令、环境、sudo 顺序与 Vue 相符。仅 Custom 可输入命令，其余为可选择文字。标题、选项和环境变量默认项匹配词典。Application.installed 按 PHP 目录读取，projectRuntimes 取 phpBin 或 installDir/bin/php，过滤失效项与重复服务身份。PHP 选择、真实 CLI 与配置命令联动仍需窗口证据。
- RR5 挂载、失焦、系统选择、保存及加号均有触发路径。原版候选、配置端口、受管模板和 SHA 修订校验由 Rust 提供。切换 Custom 或 Octane 去除当前主配置和对应项。完整编辑的已有 revision 防止保存前自动重读并掩盖外部修改。加号立即写入并取回新 revision。普通启动不额外修改配置。前述异常路径需补验证。

## 处置

原有非空命令在快编时保持。选择预设而目录尚未探测完时重新发现目录，保留手选预设，手改端口优先。配置路径变更后按预设更新受管标记。重读明确刷新配置 revision；加号单独检查主端口。按 CLI 实际路径重查 PHP 标签。旧项目中无效隐藏端口会提示，完整修复入口与外部配置授权仍待联验。
# RoadRunner 独立视觉及交互后审

rr_visual 核对固定原版 c39c72d 的 RoadRunner/Index.vue、ProjectEdit.vue、原版 VISUAL.md 及实际截图、1a6407f 后的 RoadRunner/Module.tsx、LanguageProjects/ProjectEditor.tsx、tests/ui/verify-roadrunner.py 和 rr-appkit2.log 及 rr-native 内 20 图。只读现有证据，未另行启动应用。英文浅色 1200×800，中文深色 900×800，Retina 2×。ui-reference 未找到以 RoadRunner 命名的截图。

## 同状态及可比部分

- RR1 英文空表及默认添加抽屉同状态。项目、Service、Version 三段顺序、视图切换和英文单数 Project 一致。侧栏 280 点与 45 点两档。原版隔离宿主只挂当前模块，AppKit 为产品侧栏。新版运行图有刚操作后的提示和悬停浮层。
- RR4 英文默认 PHP Worker 的 Add 最可比。以抽屉内 x20 和 x38 逻辑点取样。两边抽屉宽 600，导航高 55，卡片宽 576，基础信息 y117.5–273.5，RoadRunner 版本框 y360–392。预设组新版约 454 点，原版相差约 1 点。原版预设 y407–431，新版 y408–432。所在卡 y340–450 对 y340–452，导致 PHP 及端口卡下移 2 点，两卡高度 72、82 一致。端口 3000、选择提示、标题及加号顺序对齐。若微调，优先看预设上下间距，保持控件本身高度。
- RR4、RR5 英文逐次换五种预设可核对条件显隐。仅 Worker 与 Octane 有 PHP，Worker、Existing、Fileserver 有配置，Custom 可输入命令。新图多为添加态，原版为编辑态，滚动位置也不同。中文版 Fileserver 编辑下半屏确认命令、环境、sudo 顺序，无多余配置文件列表。原图为 Worker、指定变量，新图为 Fileserver、无变量，不能作逐像素匹配。
- RR2、RR3 双语 Service 表及 Static 单来源，表头和各列、官网和刷新、操作布局一致。原版有两版本和错误行，Static 两项已装。新版外部和受管为同版 2025.1.15 不同目录，英语有一项已装，中文重开已卸。原版安装表有备注与环境标记，新图未设置。原版项目两行，新版一行，第一列表头的截断和深色面板颜色有细微差异。

## 交互证据和未覆盖项

rr-appkit2.log 最终 PASS，结合脚本及 en-revision-conflict、en-installed、en-managed、en-removal 可确认加号写入、真实 Fileserver HTTP、运行中换端口、旧端口释放、停止、外部改动冲突及重读、未改注册时恢复缺失配置、官方缓存安装、卸载取消及确认保留外部程序、中文重开启动和停止。冲突及卸载弹窗缺原版同态图。

未看到 AppKit PHP 下拉展开及选定 CLI、真实 Worker 命令、原版编辑时从配置同步 38080 到 38081、中文五预设及英文指定变量下屏、错误版本行、Env 和别名、隐藏文件选择、实际 sudo 等同态证据。已有可比较的页面布局和操作未发现阻断问题。剩余状态需按原版数据另验。
