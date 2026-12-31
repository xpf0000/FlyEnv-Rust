# 语言运行时独立后审 · 项目列表、编辑与环境

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

比对固定原版 LanguageProjects 的项目列表、ProjectEdit 及 ProjectItem，结合 original/lang-projects 的两套 Vue 实跑图、focused 的 language-list、language-editor 与 test10/edge-list。窗口核验主体为 Node、Python、Go 的 1200×800 英文亮色及 900×800 中文暗色。比较项目内容和动作，临时目录、实际扫描出的主机其他版本、Native 的侧栏与窗口宿主控件均可不同。系统命令若由测试适配器捕获则只认证目标和参数。

### LPL1

核 ProjectHeader、ProjectStore、Projects 的七列布局和大小写过滤。三入口同态图及布局验证覆盖普通行与非服务行，过滤 Local API、worker 目录和绑定版本后切页保留各自查询。edge-list 的 30 条同根记录按 ID 定位，最后一项未挪用首项，过滤不会重写登记。

PARITY module.node LPL1 review_shared APPROVED 678d7d021124456150eed362f1777b3d7a152e73785891bdfb002db5c28dc893

### LPL2

对照原版与实窗 Node 3000 主端口、4000 和 5000 两个 320×32 附加项。ProjectLinks 打开前按当前行再经 projectUrl 检查。edge-list 验损坏主值 70000 无链接、重复 49139 只有一个入口，js-project-ports 验数值与字符串去重及撤销后的旧动作失效。核到回环 URL 与调用边界，未操作用户外部浏览器。

PARITY module.node LPL2 review_shared APPROVED 98df98f7850707f2a7ec36ea53a16af1988ebe18f50f6c6b399078469638cf37

### LPL3

run.rs 的非完整编辑只改备注绕过停服，实际 Node 测试对照相同 PID 和改端口后的新 PID。解释器注册 RoadRunner、Swoole CLI 启用 quick_environment，受控预设测试计数有别于普通备注。js-node-project-runs 验交互重启须使用匹配的新回执，不能重放后台意图。快编无效端口由 Projects:292 在当前通知上绑定取消回调，仅适用 runtimeProjects。完整编辑的内联校验没有使用这一回调。

PARITY module.node LPL3 review_shared APPROVED 3410904479e98fb3edc8ff8278486d784550c68b51c9317518e1a7175057f6c9

### LPL4

逐项对照 Node、Python、Go 右端菜单图和 14 项纵坐标断言。配置、package 及 IDE 项受行与模块约束。滑杆拖动仅预览，外点后才改顺序。project_actions 的同位移动不改字节，整表调序不更换原有进程。Flutter 行编辑由其注册扩展处理。

PARITY module.node LPL4 review_shared APPROVED f15732210c829419e75d2fdfff884ed79b1b6d489c4eb4a2511f78d06accfbc2

### LPL5

ProjectRuns.runGroup 只给即将启动的有效主端口记入集合，损坏值的 0 占位不再互相遮蔽。停止分支直接按所有者。真实 Node HTTP 两项及侧栏整组重启核 PID 和端口回收。test13/js-node-project-runs 补同端口、附加口、部分失败、停失败与迟到事件，未借行级错误重复派发。

PARITY module.node LPL5 review_shared APPROVED fb16e74d868fd097c1f194742f570a467d3064d472c3fd48eaf1c3f7497b71d5

### LPE1

原版和 Native 同一新增与编辑状态均为右侧抽屉。ProjectEditor 的普通宽 550、专用预设 600，遮罩不关闭。语言编辑窗口用例核 55 高导航、滚动后 PID、隐藏服务字段再显示及 Esc 后登记字节不变，拒绝编辑仍保留草稿。

PARITY module.node LPE1 review_shared APPROVED c9e3cf6ffbce28b8666ad1197f467beef65b3d919911598d2fad11ae9eada792

### LPE2

核新增默认系统、保存后重开、再清回系统的完整 binVersion、binBin、binPath。ProjectEditor 只从有效候选建立选择，项目绑定与服务表当前版本分开。多路径由身份检查和真实绑定服务交叉验证，未由目录名提升坏行。

PARITY module.node LPE2 review_shared APPROVED 09b122e5b2c022f1dd8edb7da321a9cf8c5e98f1020a7acf46edad162e8d12c6

### LPE3

ProjectDraft.startFile 将实际选择的目录与纯文本输入分开。新增 Node 按默认服务、命令、3000 和无 sudo 展开，手输 bin/launch 保留工作目录且空命令补 ./launch。切换保留非空多行命令及文件值，js-project-editor 另验路径边界。

PARITY module.node LPE3 review_shared APPROVED a75bfe3ad9d9e9ddac9d3912c8d4a73f99cd4edb75a24e3e19ea7a9ebd4c91a1

### LPE4

主端口和附加口在 ProjectDraft、ProjectPorts 与严格请求端分别核查。重复 4000 留在当前表单，未产生 .flyenv，改成 04100 后重开为 4100。受控用例另验十进制上下界、无效格式、重复与存量损坏值不得变成启动输入。

PARITY module.node LPE4 review_shared APPROVED 22fb7a442e582ce5d041b1ef13346f6236beb69cc1a3ded4f0275d64191423f5

### LPE5

实窗逐项复核指定文本、文件、无环境、配置和日志增删、名称与 PID 回读，追加后删除未影响第一项。配置和日志选择仅补空名，选择后校验活动草稿、目录及行身份。普通 envFile 目录面板和两种专属表单文件面板另见 language.project-env-picker。

PARITY module.node LPE5 review_shared APPROVED 68ba6b2de553e2528c18329b863f7b5ab1f5b109db86a037a856820d737d4f48

### LPE6

依 run.rs 的 preflight、stop、persist、restart 复核。Node 完整改备注得到新 PID，快编只改备注保留 PID，更新为 owned.pid 后实际数字与运行记录相同。坏命令、缺启动文件及错误 PID 路径未提前停掉旧服务。终端重启由已提交修订的显式回执触发，真实提权和系统密码未测试。

PARITY module.node LPE6 review_shared APPROVED 55170e567680c6b1c7f4ff3731af09286e1635e01305a00937a0d6183bd203d8

### language.project-rows

ProjectMenu 与项目路由从登记身份派生路径。project_actions 核传给 /usr/bin/open 的目录、终端和 IDE scheme，特殊字符受编码，错误 IDE、过期修订和任意命令没有派发。实际第三方编辑器未启动，剪贴板和语言菜单核到对应调用。ProjectRow:74 与 MessageLayer:39 在任务通知优先消失后，普通成功通知可将 Escape 转交本模块已打开的文件抽屉，通知历史未保留该闭包。

PARITY module.node language.project-rows review_shared APPROVED 5ba8579482eb7ae977112618c8c5805cdd9e421ac13b85dd92dbb104888da787

### language.project-editor

完整新增与编辑逐字段比对登记，取消与重复口没有落盘，已有项目在外部修订变化后拒绝保存旧草稿。核普通服务和非服务分支及 RoadRunner、Swoole CLI、Flutter 的专用入口，不能用某一预设的必填项阻止其他语言。

PARITY module.node language.project-editor review_shared APPROVED 86ef2756a21c4eb6368aedc1cfb5b76b0601481ff5a6c68f78e845778d5e7ce2

### language.project-license

verify-node-projects.py 从第二项加至第三项，锁入口进入许可设置，已有行仍可操作。edge-list 过滤后仍按整表计数，js-project-license 覆盖激活、未激活、迟到与草稿保留。授权逻辑不额外触发在线请求，分模块计算。

PARITY module.node language.project-license review_shared APPROVED f4942d6822a89df27d906cd1ea00c47fc7763eff232249141c86f386566a2b2b

### language.project-environment

核应用层写入与环境测试。系统版本可有空 .flyenv，选中绑定按 ID 更新有效目录，快编备注和完整保存效果分开。原文件读取失败、目录移动及同目录多个登记按现有边界处理，未让一项撤销其余授权。文件写入与授权分阶段核验。

PARITY module.node language.project-environment review_shared APPROVED d12a142e527071105041c7c36e760137532ee766f7795cf9a64f354b2d0c3cd5

### language.project-runtime-env

variables.rs 和 managed_environment 的来源切换、嵌套等号、引号与不可读可选文件检查一致。Go、Java 项目窗口及 verify-runtime-services 的隔离 venv 和 Flutter SDK 的真实 dart 命令分别回报目录、版本、局部依赖或环境标记。Dart 与 Flutter 命令分路另经受控程序核 argv。失效绑定不回退冒用其他程序。

PARITY module.node language.project-runtime-env review_shared APPROVED fab56298f27b6abddff30dcfa6d2f18806e840f6da6fc423dc1f18db48e08163

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 16 项 APPROVED。沿用固定 FlyEnv c39c72df 和 Rust a8715b64 加本轮接手工作树。结合[增量前审](app-dir-pre.md)，逐条核过原有来源、双向观察和本轮涉及的正式调用点。此次没有为新启动路径增加项目动作或放宽项目权限。

- 对照原版 `Project.ts`、`ProjectItem.ts`、`ProjectEdit.vue` 及端口、排序和侧栏。LPE1–LPE5、LPL1–LPL2、LPL4 的控件和提交逻辑沿用前次验收。旧资料的缺省字段只在读视图或导入副本补齐。端口回归仍区分未提供、显式无效及可编辑的旧值。项目列表和启动组被占用时不能用空文件代替。
- 复核 LPE6、LPL3、LPL5 与项目行的影响。Node 的探测和偏好加载有所改变，执行前仍独立验证运行时。新版测试中伪造版本的失败行不能保存为绑定，在安装目录可探测但启动校验失败的包装程序未执行项目。并发冷启动、快编保留进程、完整编辑更换 PID、过期修订保留原进程、排序不启停及退出回收的用例均通过。
- 项目编辑、授权计数、目录操作与两类环境仍由原有控制器和 Rust 入口处理。复核了模块独立的免费上限、受控目录派发、项目环境文件替换及来源切换反例。旧配置未作为系统执行或文件访问授权。

本轮按[首轮 98 张窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)核过尺寸和两端摘要并回看对应页面。首轮是补旧环境标记前的布局复测。原有抽屉滚动、拖动、端口边界和专属预设的细节依据保留在上述记录，未把列表截图当作逐项重演。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`LPE1`、`LPE2` 的登记实现涉及共享改动。对照原版 ProjectEdit、正式 ProjectEditor 及运行时选择。新主题色只在对应控件使用。270 组外观组合与 75 组编辑器偏好复算均保留原有键值。复核 verify-language-editor 的中文深色 900 宽和英文浅色 1200 宽窗口，Node、Python、Go 编辑、服务字段恢复及 Esc 取消通过，Node 另验新增、保存、重开及运行时选择。复测 24 对原生截图和 8 张原版同状态图，抽屉宽 550、标题高 55，沿用此前记录的 Vue 色差。

`LPE3`、`LPE4`、`LPE5`、`LPE6`、`LPL1`、`LPL2`、`LPL3`、`LPL4`、`LPL5`、`language.project-rows`、`language.project-editor`、`language.project-license`、`language.project-environment`、`language.project-runtime-env` 仅因公共探针回执变化而重算摘要。核对项目列表、编辑、许可、排序、端口、环境与运行控制。普通编辑器仍用 ProjectFields 的 FormInput，原菜单顺序、取消不写入、备注快编不重启和先停后替换均沿用原断言。目录授权、终端申请和进程处置没有引入搜索服务的回调。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。保留原审查登记键和历史结论。

LPL3 与 language.project-rows 引用 ProjectFiles。实际差异仅为配置和日志传入 inSheet 并移除隐藏右组的条件。快编重启、备注、行菜单、编辑器、版本和环境绑定没有更换处理器，未增加终端和目录动作。项目编辑抽屉与文件抽屉的职责继续分开。

直接引用文件组件的记录为 `LPL3`、`language.project-rows`。

仅因共享文件探针回执变化而复核的记录为 `LPE1`、`LPE2`、`LPE3`、`LPE4`、`LPE5`、`LPE6`、`LPL1`、`LPL2`、`LPL4`、`LPL5`、`language.project-editor`、`language.project-environment`、`language.project-license`、`language.project-runtime-env`。原实现和双向观察均未变。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`language.project-license`。应用组合文件仅调整平台条件，原有项目授权入口、许可判断和取消行为保持原样。详见[公共改动增量后审](../governance-shared-post.md)。
