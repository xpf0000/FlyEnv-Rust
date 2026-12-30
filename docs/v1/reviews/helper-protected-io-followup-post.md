# Windows 受保护文件 IO05、IO06 独立补审

## 范围与结论

**OPEN，2026-12-28，`/root/consumers_post`。** [上次后审](helper-protected-io-post.md) 的 IO05-D、E、F，IO06-C、D、E、F、G 和预览生存期已有针对性实现。此次复核又发现两处时序问题，导入重试成功后仍需认出原文件，打开预览与领取保存目标之间可能发生换代。最新代码和 `cargo186` 的确定性反例已覆盖这两处。未获得 Windows 真机的原生选择、UAC、安装服务、ACL 拒绝、目录换代与实际写后复读证据，不能签 Windows 功能或 UI 完整验收。

- 按 AGENTS.md、flyenv-migration 和 [补充前审](helper-protected-io-pre.md)，复查两仓 `git status --short --branch`、HEAD。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 工作区干净。Rust 基线 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，按 `/tmp/flyhelper.start` 隔开已有脏文件。查相对起点的 `git diff` 和 `git ls-files --others --exclude-standard`，直读未跟踪的协调器、桥接、Go、测试与探针。上次后审记录的问题用作反例输入，逐项再沿正式入口跟到底层结果。
- 旧版代码相对 `../FlyEnv/src`。下文 `picked.rs`、`picked/native.rs` 相对 `crates/application/src/windows_privilege/coordinator`，平台代码相对 `crates/platform/src`。原生扩展为 `ext/flyenv-native/src/lib.rs`。日志短名对应 `/tmp/flyhelper-<短名>.log`。本轮只查代码、历史断言、实际改动和已有执行日志，没有另跑构建、UI、授权或系统文件操作。
- 只复核所列问题。既有 Windows 站点备份与恢复、PHP 混淆工具配置、Podman 文本保存、站点二维码等缺项仍按上次后审 OPEN。PHP 专用配置读写、项目集成安装及其他系统动作不能由共用选择器或本文结论代验。

## 反查原版与正式入口

| 原版实际行为与历史依据 | Rust 正式接线及反向约束 |
| --- | --- |
| `main/core/AppNodeFn.ts:544–566,700–763`。普通文本读只在 EACCES 或 EPERM 进入受控动作。二进制首写任意失败可以转入受控动作。`fork/Helper.ts:326–354`、`shared/WindowsPrivilegeOperation.ts:56–68,164–268` 再验证参数、允许根、必要的普通建目录、普通重试。仍是权限错误且当前未提升才选授权方式 | `AppContext::import_config_snapshot` 仅 Windows 用 `import_selected_document`。`composition.rs` 仅 Windows 给 Images 注入 `preview_access`。受控重试仅限原生选择且满足默认根条件的目标。没有给外部项目、批量处理、任意路径或普通另存增加新提权能力 |
| `fork/Helper.ts:171–190`、`main/Application.ts:707–723`、`main/core/AppHelper.ts:393–405`。确认 Helper 尚不可用时有安装入口，原操作遇错仍须结束。首次选项保存与同一轮等待任务相关联 | 根 `App.tsx:14–18` 注册选择与不可用回调，`src/components/FlyEnvHelper/WindowsController.ts` 处理选择和取消。`SelectedFiles.ts` 保留原动作与结果。票据、文件身份、签名与不确定结果防重放属于技术和数据保护，不能变成二次选文件或无条件安装 |
| `render/components/Conf/setup.ts:166–181,201–223,233–266,315–337`。单选，普通 stat 后限 5 MiB。成功载入后 config 成为比较值，不改绑定路径，未改再保存不写。另存默认 `apache-custom.conf`，过滤单独取 fileExt。`PHP/Config.vue:25`、`Conf/drawer.vue:101` 与 `LanguageProjects/index.vue:505–506`、`LanguageProjects/config.vue:59,68` 决定 ini 和 ps1 | `src/modules/PHP/Files.tsx` 和 `src/components/LanguageProjects/ProjectFiles.tsx` 在指定 Windows 分支注入命名、过滤、导入比较策略。`src/components/Conf/index.tsx` 与 `DocumentController.replaceBaseline` 保留会话、草稿保护和原修订。其他调用方未被统一改成 PHP 或项目策略 |
| `render/components/Tools/Json/Index.vue:281–333`。按结构化文本后缀选择，载入输入区，另存当前输出后提示并定位。`Tools/ImageCompress/setup.ts:244–278` 五类预览下载取本次结果。`fork/module/Image/ImageCompressTask.ts:1027–1078` 批量为普通文件操作 | `src/modules/Tools/Module.tsx` 注册 JSON 和 ImageCompress。`JsonConverter.tsx` 接专用对话框，`ImageCompress/Preview.tsx` 和 `Controller.ts` 传预览 ID 与原生保存路径。实际字节由 Rust 取，未把前端任意字节、批量任务、覆盖原图或备份引入此动作 |

`66e242ef` 分离二进制动作，`f84aed13` 增加受控访问和失败处理。已对照上审查过的 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/windows-privilege-routing-test.ts:93–170` 旧断言，脚本后由 `885e2c2b` 删除。普通成功、重复验路径、非权限错误、已提升、取消、失败不换方式与不重放需继续成立。该脚本从内部路由开始，首写转入条件另以 AppNodeFn 为准。

## IO05-D 与 IO06-E 的读取部分

1. 原生 `import_config` 和 `import_json_converter` 只在用户完成单选后把路径交给后端。取消为 null。`crates/core/src/files.rs:175–243` 普通读保留非文件拒绝、5 MiB、前后元数据、BOM 与编码检查。第一次普通成功直接返回，不请求令牌。首次明确权限拒绝才尝试限定目标。普通不存在、编码错误、超限、范围不符或无法取得必要属性不能借此升级。
2. `picked/native.rs::selected` 在默认根检查父目录解析结果、路径和 `windows_private.rs::selected_stamp`。以 FILE_READ_ATTRIBUTES 和 OPEN_REPARSE_POINT 查单链接普通文件。24 位小写十六进制 ID 由卷序号和文件索引组成，点号后 32 位为最后写时间和长度。此处捕获的是首次拒绝后观察的文件状态，不是对最初点击时内容的摘要。Windows 普通读取自身的元数据检查也不能当作 Unix 的设备和 inode 校验。
3. **本次追出并复验。** 首次拒绝并记住 A，普通再读时同一路径已为可读 B。先前 `Ok(value)` 分支会直接把 B 当作成功。最新 `import_selected_document` 在重试成功时再次 `selected`，交 `picked.rs::checked_retry` 核路径与完整 stamp。目标变化、复查失败都返回 `importConflict`，不覆盖草稿也不授权。`cargo186` 的 `a_readable_replacement_cannot_finish_a_denied_import` 覆盖同路径换身份、异路径、复验错误与未变。该断言直接测比较函数，未在 Windows 操纵 ACL 触发真正的二次打开。
4. 仍被拒时才提交。`execute_selected` 获取对应方式的租约后复验 stamp，走 `selected_document`。`documents.rs::bounded_readback` 先检查回传 ID 和 Base64 上限，`picked.rs::import_readback` 再验 ID、属性格式与末 16 个十六进制字符记录的字节数，读后再比实际 stamp，最后 `config_text` 解码。合法的零长度文件返回空字符串，非空文件回空、截短、过长、错 ID、坏属性、坏 Base64 均不能按成功替换草稿。`a_signed_import_must_match_both_the_selected_file_and_its_size` 已见通过。它测解包与长度，签名另看管道验证。
5. 既有统一 5 MiB 与严格解码继续作用于 JSON。旧 JSON 调用处没有独立 5 MiB 检查。原普通读最终失败可能给空值，Rust 保留错误和原草稿。全拒到连属性都无法取得时不会进入此受控通道。

## IO05-E 与 IO06-C 的首次选择及窗口提示

- `src/bridge/index.ts::nativeFailure` 在第一次跨桥时解析，交互式 `helperUnavailable` 才调用监听器，原错误仍抛给业务。已有 BackendError 不重复通知。`src/bridge/SelectedFiles.ts` 的 `importSelected`、`exportPreview` 和 `resumeNative` 均接上此逻辑。预览首调走 ModuleClient 的 `request`，外层再次捕获不再重复提示。直接原生导入和续作也能报告。`helperUncertain`、取消、普通拒绝不会触发安装。
- 正式窗口还检查 `canRequestInstall`，仅未销毁、非已提升、选择 Helper、控制器空闲时交 `helper.need`。提示不代替原业务失败。`WindowsController.picked` 限定动作与 32 位票据，展示精简路径，不把票据、内容、签名或图像放进说明。`Selections` 每个动作一张票，可共用同一 choice。原始文件由 `Job::Picker` 持有，专用 PHP 原文档续作用 `Job::Document` 和 `windowsPrivilege.file`，不互换。
- 选择保存成功才放行。`confirm` 只确认同一次选择，`cancel` 撤该组，`take` 对单票撤回或确认后一次性移除。原生续作在释放协调器锁后执行，失败也不重新开选择器。导入面板取消返回 null，已确认的空内容仍是成功。原版选项保存失败可继续等待，新版失败撤回，属于前审保留的失败边界差异。
- `tests/ui/WindowsHelperProbe.tsx:98–125` 和 `WindowsHelper.test.tsx:222–256` 调真实两种包装及选择组件，替换首调、续作和安装回调。断言包括首读缺 Helper、首次选择后续读缺 Helper、已报告的图像错误各一次，丢失回执不重开，取消撤票，路径可见且票据不展示。没有以此证明正式 App 忙闲门槛、真实服务缺失和原生模态窗口叠放。

## IO05-F 配置另存与导入

1. **PHP 与项目。** Windows PHP `Files.tsx:43–52` 调 `tools.exportFile("apache.conf", text, "ini")`。项目 `ProjectFiles.tsx:24–32,95–112` 只在 Windows 环境项给 `apache.conf` 和 `ps1`，保留 ini 编辑语言。`src/bridge/ModuleClient.ts:73–74` 透传第三参数。原生 `export_config` 取 basename，按 stem 和原后缀在 Windows 只组装一次 `apache-custom.conf`。非空 ASCII 字母数字才作为独立过滤后缀，缺省仍按原名。旧问题的 `apache-custom-custom.conf` 和环境项 `.flyenv-custom.conf` 已没有这条拼接来源。系统面板会否自动补扩展、隐藏文件显隐、覆盖二次确认与新建目录选项仍需实机。
2. **载入与保存。** `Conf/index.tsx::loadDraft` 保存编辑会话和输入序号。只有组件仍在、非 null、同一会话且没有后续输入才应用。上述两支启用 `compareWithImported`，`src/core/Module/DocumentController.ts:39` 替换用于比较的文档正文和草稿，保留真实路径、修订与正常换行转换。导入本身不写，未编辑直接保存无写，编辑后继续用原修订。其他提供者默认只替换草稿。另存传入的是按钮按下时的草稿，原 Vue 在面板返回后再取值。二者均不把保存目标重新绑定为原文档。
3. **JSON。** `JsonConverter.tsx:46–51,162–183` 对 `FlyEnv.importJsonConverter` 使用 `importSelected`。原生 `Parse File` 过滤 txt、json、js、xml、plist、yml、yaml、php、ts、mjs、ini、conf、cnf，与旧版一致。输入返回按标签 ID、序号、页面存活和非空结果判定，空字符串与取消有别。关闭、删标签或其间输入后不覆盖。导出沿 `export_json_converter` 普通保存当前输出，等待定位后通知。原版提示与定位次序不同，原生定位失败不会再次写出。
4. **范围。** `export_config_snapshot` 和 `export_media_snapshot` 继续经 `crates/core/src/files.rs` 禁止通用导出到整棵应用数据根。受保护导入没有等价的通用写许可。项目环境原文件仍受 `language_projects/documents.rs` 的项目 ID、文档、修订和数据根限制。没有因用户选择另存而添加许可根。原生面板取消不写。原 Windows 根外普通拒绝也不能因为本次接线而升级。
5. **可观察证据。** `tests/ui/WindowsProjectFileProbe.tsx` 用真实 ProjectDocuments、抽屉和 Configuration，替换文件操作。`WindowsCommand.test.tsx:123–135` 依次打开环境、导入、直接保存、另存、编辑、保存，观察 `ready read import apache.conf/ps1/imported`，随后 `save-original saved`。`WindowsPhpProbe.tsx` 与同套断言观察默认读取和 `export-apache.conf/ini`，未真正用 PHP 打开系统面板导入拒读文件。两者观察的是桥前参数，最终文件名另由原生源码确认。没有从项目探针反推所有 PHP、JSON 入口都做过相同的 UI 操作。

## IO06-D、E、F 与预览生存期

**目标来源与范围。** `src/modules/Tools/ImageCompress/Controller.ts` 下载当前结果，面板取消无导出，明确成功才定位。原版点击时的结果和 Rust 授权等待时保存的字节对应。源文件选择、批量、备份和覆盖不共用此路径。`remember_preview_destination` 在原生面板完成后关联路径和 previewId，并清理同 ID 的上次映射。`picked.rs::under` 要求默认 `%LOCALAPPDATA%\FlyEnv-Native-PoC` 环境中的有效相对组件，排除 tools 子树并限定图像后缀。`FLYENV_POC_HOME` 覆盖、非合规目标或单独传路径不能领取受控重试。范围外可正常执行原有普通导出，仍受对应的导出保护。

**预览生存期。** `crates/modules/tools/src/image_compress/mod.rs:237–332` 按种类和压缩格式保留预览，旧代次不能覆盖更新代次。同键替换在释放缓存锁后 `retire` 旧映射。`preview_bytes` 核当前 generation，重开保存结果，核格式与后缀，jpg 与 jpeg 等价，读取完整编码结果。打开失败、旧代次、后缀不符、读取失败均触发退回该 ID。`Selections::preview` 只在 ID 和路径匹配时取走选定目标。确认等待中存的是本次实际字节，后续另一张预览不能替换它。

**本次新增反例。** 已打开缓存文件后、新一代预览在领取目标之前替代旧图时，映射可能已被清理。旧代码遇到 `claim` 返回 `Ok(None)` 可降为普通写。最新 `Images::export` 领取后重新检查 generation，即使未取到映射也必须仍有这代预览，否则在写前报错。`tests.rs:521` 起的 `a_retired_picker_binding_never_falls_back_to_an_unchecked_ordinary_write` 在注入的 claim 内清空当前预览并回 None，验证目标原文 `second owner` 未变。`cargo186` 通过。该检查守住领取时的换代窗口，没有把所有普通写声明为原子一致性事务。

**IO06-D 普通尝试顺序。** 首次 `files::export_bytes` 失败后，只要已有合规目标和受控回调就进入第二次普通尝试，不再仅判断首错 permission。`verify_preview` 先核目标并按条件处理缺父。第二次普通成功立即返回，非权限错误直接失败。仅仍为 permission 且实际编码字节不超过 6 MiB 才能进入 `submit`，已提升仍拒绝不再授权。上限位于第二次拒绝后，不阻塞普通大文件重试。6 MiB 是现行受控实现限制，不能混同原帮助程序完整消息上限或预览缓存上限。临时 EIO、根内缺父和超限后第二次普通成功的实际 Windows 文件系统路径未见实跑。

**IO06-E 文件一致性。** `preview_target` 记录既有文件 stamp 或新建状态。`preview_access.claim` 在首次普通写前用 `verify_preview(..., false)` 检查，受控第二次普通写前用 true 再核，续作 `execute_selected` 在实际派发前再核。既有目标换为其他可写文件、原文件消失或新建位置已有文件时不能按本次已授权目标继续。`only_the_current_preview_can_claim_a_selected_destination_and_retry_its_bytes` 以 macOS 文件和注入回调覆盖图片结果、已有目标冲突、旧代次、格式与拒写。该用例的替身返回成功不等于管理员实际改写只读文件。普通导出仍按路径重新解析与打开，校验与实际 I/O 之间不是同一持有句柄，尚需验证并发替换窗口。

**IO06-F 目录身份。** `windows_private.rs::selected_directory_id` 以目录和不跟随重解析点的方式取属性，只接受目录，生成 24 位卷序号与索引。已存在父目录的新目标使用 `create.<目录 ID>`。当父目录不存在时暂记 `missing`。`preview_target` 只为未存在的文件收集可观察祖先。`verify_preview` 在父目录缺失时让首次普通尝试自行报告，重试从已记录且身份相同的现存祖先逐级校验、普通 `create_dir`，检查正常目录后重取新目标 stamp。根本身不能在此补建。若同名父目录已换代、组件被先占或目标出现则失败。未见把 mkdir 交给 UAC 或 Helper。真实删除后缺父重建、已存在父目录被置换、联接和盘符大小写仍需分别覆盖。

## 两个 Windows 执行端与 IO06-G

- `windows_helper.rs::selected_document` 复用底层传输，角色限定 selected-text 和 selected-image。`helper-go/main.go` 原生读取三参数为路径、角色、状态，写四参数另含 Base64。没有改成旧单路径读取或两参数写入。`windows_helper/health.ps1` 检查实例、签名、响应 key 及结果类型，UAC 沿独立 broker。派发后超时、无回执、错身份或类型不作为重新安装或换方式补写的理由。
- **Helper。** `helper-go/windows_picked_windows.go::checkedPickedDocument` 按连接来源派生 Windows 用户数据根，经 `windows_document.go::pickedDocument` 检查路径和角色。已有文件进入 `checkedWindowsFile`。新建检查规范 Base64、格式头和路径。`publishPreview` 保持父目录打开，允许读写共享但不共享删除，`checkedWindowsIdentity` 校验最终路径、类型和卷序号及索引，要求吻合 `create.<24 位 ID>`。同目录随机临时名独占新建，句柄检查、写入、同步、再核父目录与临时文件，复验最终路径后 `SetFileInformationByHandle(FileRenameInfo)` 不替换已存在目标。失败按原句柄请求删除，未按临时文件名再次寻找并删除。
- **UAC。** `windows_helper/HostsFile.cs:155–226` 的 `ExecutePicked` 约束动作、LocalApplicationData 目录、角色、完整路径、父链和规范图片字节。`VerifyPreviewHandle` 核最终路径、普通类型与目录 ID，`PublishPreview` 打开不共享删除的父目录，独占创建临时文件，Store 同步，再核父链、目录和临时文件。用句柄信息类 3 执行不覆盖重命名，失败以类 4 请求清理。两端 `PreviewRenameInfo` 长度按绝对 UTF-16 路径字节计，不含末尾零，已有目标保留校验后原句柄写、同内容可不写和失败尽力恢复。不能保证硬件错误下全量回滚。跨账户 UAC 时实际用户根和目录 ACL 仍需验证。
- **回执。** `windows_outcome.rs:115–135,199–216` 对 `writeBufferBase64ByRoot`、`selected-image`、`create.` 组合只接受 changed。新建却报 unchanged 归 `helperUncertain`。已有同内容文件仍可 unchanged。`new_previews_must_be_published_while_existing_identical_files_can_be_unchanged` 验证分支。工作线程核业务结果，同一根、角色、路径、预期状态与正文的未确认写不能仅更换 UAC 或 Helper 就重投。该限制只证明当前进程同一动作，不承诺跨重启、异内容或所有普通写全局去重。
- **契约与容量差异。** `helper-go/contract/helper-contract.json` 的 nativeVariants 已标两种角色和参数，检查时写入仍合写 `pickedFileStampOrCreate` 及 `changed|unchanged`。需补充新建必须附父目录 ID 且只可 changed 的限定，避免按宽泛说明制作错误回执。原 1 MiB Helper 帧和 UAC 行长度、编码开销仍可能早于 6 MiB 预览准入拒绝。现有上限不能当成可派发净载荷承诺。

## 已见执行证据与缺口

| 日志或断言 | 观察到的范围 |
| --- | --- |
| `cargo183`、`cargo186` | 早轮 application 20、PHP 14、platform 11、tools 21 通过。186 分别为 21、15、11、22 通过，均有过滤项。186 含导入重查和领取后换代两条新增反例。PHP 还覆盖选中 CGI 共享配置身份和受管目录拒绝边界。没有 Windows 上下文时，非 Windows 分支或注入身份不会执行实际 Win32 API |
| `cross183`、`cross186`、`nsh184`、`wire184` | 两次跨平台检查有警告并到 Finished。原生扩展检查与构建完成。wire 的负例被拒绝，匹配 84 种 DTO 或枚举、648 个模块方法。跨编译、桥类型和运行时文件契约的范围不同 |
| `signed179`，`tests/parity/verify-helper-windows.ps1:28–51,246–249,261–267,306–318`，`helper-go/windows_document_test.go:129` 起 | 已核查对应暂存材料和当前相关实现。脚本有路径及图片头、Unicode 重命名布局、私有管道签名、身份和丢回执、模拟选定文本及新建图片回执。日志含 40 项综合业务、恢复与安装检查及 Go helper-go 通过，module 与 utils 为缓存。Go 有 32 和 64 位重命名布局检查。40 项不是 40 次真实 Windows 选中文件操作 |
| `project183` → `project184`，`WindowsCommand-184`、`WindowsCommand-186` | 前一项目探针记录 5 秒内未渲染，后一次单例通过。命令套件两轮各 7 例。186 可见 PHP 的 ini 过滤断言及项目 ps1、导入后保存时序。观察的是平台模拟下的组件和注入文件操作 |
| `WindowsHelper-182`、`WindowsHelper-184` | 两次各 20 例通过，含首次选择、撤回、丢响应和不可用只通知一次。`WindowsHelper-186` 截取时仅有原生构建行，未以此计通过 |
| `audit184` | 该次清单检查曾报 HLP05 把 `helper-go/contract/helper-contract.json` 列作无效 native 实现。需按当前清单重验，不能从 wire 或 UI 成功推出清单通过 |

### 仍需复现

1. 真实 Windows 用正式入口分别打开 PHP、项目环境、JSON 和各预览，按同数据、同语言、同尺寸、同主题与固定 Vue 侧对拍。核系统面板建议名、过滤、覆盖与取消、空文件、迟到读取、首次授权说明及维护提示是否仅一次。覆盖偏好已选、首次选择、安装不可用、授权取消、保存偏好失败、签名错误和已派发后断连。观测原文档、输出字节、业务提示和落盘次序。
2. 以隔离默认用户根分别走 UAC 和真实 Helper。对既有文件拒绝正文读写但允许查询属性，验证换文件、内容长度变更和普通重试转成功。对缺父、等待期原父被换、同名抢占、重解析点、硬链接、大小写别名、长中文路径、只读旧目标分别检查最终位置、未改旧数据、实际字节、临时文件回收和没有重复写。补上 EIO 后普通成功、再次非权限错、边界消息与大图普通成功样本。
3. 预览替换、读取失败和错误扩展已有退回路径。未消费且尚未被替换的映射、选项已确认但调用者关闭并不再续作的等待任务，仍未见独立到期证明。需在关闭页面、重复开关面板、等待时再生成预览和关闭窗口下观察撤票与资源回收。正常选择取消已有明确撤回路径，不能推断每次取消都残留。
4. 本次没有 Windows 实机同态截图和系统结果，也没有新增 Linux、macOS 正式入口全流程。驱动替身、macOS 本地普通文件、跨编译和协议脚本各自只支持上表范围。独立未迁模块及先前平台缺口继续保留。
