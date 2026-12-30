# Windows 受保护文件 IO05、IO06 独立后审

## 审查边界

**OPEN。** 跟踪普通导入、另存、媒体导出和图片预览下载到最终回执。原生选择后有条件的文本读取及预览写入已有独立通道。通用另存沿用整根保护。二者都不能据交叉编译或模拟管道宣告真机已验。

- 2026-12-28，`/root/consumers_post`。阅读 [补充前审](helper-protected-io-pre.md)、AGENTS.md 和 flyenv-migration，再检查两个仓库 `git status --short --branch`、`git rev-parse HEAD`。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 工作区干净。Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，按 `/tmp/flyhelper.start` 区分存量脏文件。核对 `git diff a8715b64` 和 `git ls-files --others --exclude-standard`，含新增的 `SelectedFiles.ts`、`coordinator/picked.rs`、`picked/native.rs`、Windows 平台封装、Go 处理和测试，不能只读跟踪文件的 diff。仅复核 IO05、IO06，项目环境、PowerShell 安装、固定 PHP 文档、系统 Hosts 和另行迁移的功能不由本报告关闭。
- 独立审查看的是源码、历史 diff、现有断言和执行者日志。我没有运行 Cargo、NSH、GUI、PowerShell、Go、授权或真实文件操作。下文原版路径相对 `../FlyEnv/src`。`picked` 指 `crates/application/src/windows_privilege/coordinator/picked`，`平台` 指 `crates/platform/src`，`原生扩展` 指 `ext/flyenv-native/src/lib.rs`。日志短名指 `/tmp/flyhelper-<短名>.log`。

## 原版动作及历史反查

| 原版依据 | 用户可见顺序与限制 | 新版结论 |
| --- | --- | --- |
| `render/components/Conf/setup.ts:201–223,315–337`，`LanguageProjects/config.vue` | 载入单选，取消退出，普通 stat 大于 5 MiB 提示，fs.readFile 后替换内容并重建编辑器。另存从编辑器取文本，默认 apache-custom.conf，扩展来自调用者，成功后提示，不改绑定 | IO05-A，ADAPT。配置工具接入原生读取，保留会话与代次。普通导出不提权。比较基线和默认名见下文 |
| `render/components/Tools/Json/Index.vue:281–333` | 13 个结构化文本后缀，普通读取到输入区。另存取当前输出区，成功提示后定位文件 | IO05-B，ADAPT。正式工具已接入相同过滤。继承 Rust 大小和编码上限，定位时序不同 |
| `Host/Index.vue:210–317`、`Tools/PhpObfuscator/Config.vue:60–113`、`Podman/compose/composeBuild.vue:323` 与 `container/containerCreate.vue:351` | 站点 JSON 写成后才按站点 ID 和名称映射普通复制。导入先检查 5 MiB，恢复登记和相邻文件。混淆工具配置可文本导入及导出。Podman 两项为明确文本写 | IO05-C，OPEN。独立缺口分别列出，选择器存在不代表已迁 |
| `Tools/Base64FileConverter/index.vue:19–39`、`QRCodeGenerator/index.vue:26–44`、`WifiQRCodeGenerator/index.vue:34–52`、`Host/Qrcode/Index.vue` | 取消不写，解码字节或输出当前二维码，保存后定位。文件转 Base64 属普通读取。站点弹层另有悬停、预览和实际下载尺寸 | IO06-A，REUSE。通用媒体保存继承保护。并非所有站点列表在 Windows 都开放 |
| `Tools/ImageCompress/setup.ts:244–278` | 五类预览下载取点击时的结果，按 MIME 给出 `flyenv-compress-test.<ext>`，去数据 URL 前缀写字节。写成后定位。原版 JPEG 建议后缀 jpg | IO06-B，ADAPT。原生面板和预览代次共同参与，批处理不共享许可 |

**分流依据。** `main/core/AppNodeFn.ts:544–566,700–763` 第一轮普通读和文本写只因 EACCES、EPERM 转入 `tools/readFileByRoot`、`writeFileByRoot`。二进制任意首次普通写失败都可把原始 Base64 交给 `writeBufferBase64ByRoot` 校验。`fork/Helper.ts:326–354` 生产路由先走 `shared/WindowsPrivilegeOperation.ts:56–68,164–268`。允许根只由 BaseDir 与 AppDir 的父目录派生。面板或自定义项目本身不能扩根。`WindowsHelperFallback.ts` 做参数、路径与规范编码检查。通过后以普通权限重试，写前会建父目录再查路径。普通成功不查令牌，普通重试仍被拒绝且当前未提升才选择 UAC 或 Helper。不能把首次任意写失败等同于任意错误可提权。原可识别的精确系统 hosts 在 Rust 由专用确认和摘要通道控制。

**错误与历史。** 原普通读最终失败返空，严格读抛错。原二进制 Windows 失败可返 false，旧调用者 then 仍可能定位。新版失败留草稿、写成才定位是保留既有保护。对 `main/core/AppNodeFn.ts` 和 `shared/WindowsPrivilegeOperation.ts` 查路径历史和 `git log --all -S writeBufferBase64ByRoot`。`66e242ef` 分开二进制动作。`f84aed13` 受控路由、严格读和错误处理。`043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/windows-privilege-routing-test.ts:93–170` 留有删除前断言，`885e2c2b` 删除脚本。核过普通成功、反复校验、非权限错误、已提升、令牌查询失败、取消和未知结果不重放。旧测试从内部动作开始，单独不能证明 AppNodeFn 首次写失败的规则。

## IO05 正式入口

1. `src/components/Conf/index.tsx:153–181,346–367` 将读取和另存放在同组。文件不可用、加载、保存、已有读或写等状态会禁用按钮。载入前保留编辑会话和输入序号，返回时仍存活、同一会话、未输入新内容才应用，取消返回 null。`src/bridge/ModuleClient.ts:71–88` 的 configTools 与 configToolsFor 使用 `importSelected(() => FlyEnv.importConfig())`。语言项目 `ProjectFiles.tsx` 复用，PHP 的 `Files.tsx` 另选 `compareWithImported`，`DocumentController.ts:31–45` 改比较基线而保留原文档修订。其他默认仅换草稿。原 Conf 把读入值赋给 config，不能将新版所有调用者都描述成已改为同一基线。双方载入本身都不写项目文件。
2. `src/modules/Tools/Module.tsx` 把 JSON 工具、Base64 文件、普通与 Wi-Fi 二维码、ImageCompress 加入正式工具目录。`JsonConverter.tsx:46–51,163–183` 用 importSelected 包装 `FlyEnv.importJsonConverter`。捕获标签 ID 与 sequence，关闭页面、标签被删或输入发生变更后不替换新内容。序号仍有效时回原标签。另存等待转换结束，传点击时的输出和目标扩展。原版另存后才从编辑器取值，未指定建议名。新版普通写入并定位成功才通知。定位失败不会撤销输出或重写文件。
3. 原生扩展 `import_config` 与 `import_json_converter` 都在选择器返回单个路径后才调用 `AppContext::import_config_snapshot`。取消不触发后端。JSON 过滤与原版 13 项一致。应用 `crates/application/src/lib.rs:656–662` 经 admission 分平台，只有 Windows 使用 `import_selected_document`。其他调用 `flyenv_core::files::import_config` 的后端文件、拖放和文件属性探针没有被统一改为提权。`choose_config_path` 一类仅记录参数，也不是导入凭据。
4. `crates/core/src/files.rs:175–243` 用普通打开文件读取，限 5 MiB，核普通文件和读前、读后及路径元数据。非 Unix 该层只比长度和修改时间，不能把 Unix 的设备、inode、禁止跟随和单链接断言套给 Windows。支持 UTF-8 和带 BOM 的 UTF-8、UTF-16 LE/BE。原 JSON 直接读没有独立 5 MiB 门槛，原 Conf 普通 stat 后才读。Rust 沿用原有统一上限和解码错误，不再拿空文本替代错误。新 `config_text` 仅解码已取得字节，保护读另有 5 MiB 上限，不应由通用 8 MiB 上限反推可多读。
5. Windows 首次读取只有共享 Error 对 PermissionDenied 的映射 `permission` 才继续。`picked/native.rs::selected` 约束默认数据根，检查父目录解析结果和目标元数据，成功后才普通重试。重试仍拒绝，且当前未提升，才进入下文续作。明确不存在、损坏编码、读取过大、根外普通读失败或链接检查未通过不触发选择。全拒绝到连属性也取不到的文件不会进入授权，不能把只拒绝内容读取的样本当成覆盖所有 ACL。
6. **共用导出不扩权。** 原生扩展 `export_config`、`export_json_converter`、`export_base64_file`、`export_qr` 接原生保存面板，调用 `AppContext::export_config_snapshot` 或 `export_media_snapshot`。`files.rs:245–291` 文本限制 8 MiB，整棵应用根禁止，普通外部目标保留同目录暂存、现有权限、同步、覆盖或新建不抢占。根内不能借导出覆盖登记，根外不属于原版可提权根。未引入通用授权写入，保留原受保护边界。`chosen_destinations_do_not_grant_write_access_to_application_data` 同时检查文本与字节失败且旧内容未改。该反例只证明普通根内样本，不能证明所有 Windows 大小写、目录联接、别名、硬链接情况。
7. **IO05-C 仍有缺项。** `src/modules/Hosts/Module.tsx:314–365,386–390` 导出无站点时禁用。Mac 走单独备份，其他平台 `exportSites` 结果经 `hosts.json` 提示名到 `export_config`，最终为 `hosts-custom.json`。旧库导入及相邻文件备份只见 Mac 专用实现，不能声称 Windows 取回原站点 JSON、vhost 和 rewrite。`tool.PhpObfuscator` 仍见库存，当前 Tools 定义未见同名工具入口。Podman 在 `crates/application/src/composition.rs` 仅注册 Mac。前审列出的 Windows 配置导入、容器或编排文本保存未由这一对选择器覆盖。PHP 混淆执行输出、Podman 终端生成 tar、复制和目录枚举均无借用该路由的依据。

## IO06 媒体与预览身份

- `Base64FileConverter.tsx` 的 Save file 在原生面板后解码。`ext/flyenv-native/src/base64_file.rs` 使用 STANDARD，测试含空值、二进制、补位和非规范末尾位。反向文件或拖放仅普通读取。`QRCodeGenerator.tsx` 和 `WifiQRCodeGenerator.tsx` 共用当前预览与冻结输入，下载期间禁用重复点击。`save_tool_qr` 默认 qr-code.png，取消无生成或写，后端按当前输入生成 PNG 后普通导出。授权原因不需 Wi-Fi 文本或图片内容。
- 普通站点 `Hosts/Module.tsx:435–439` 的二维码动作仅 Mac，`HttpServe/Module.tsx` 仅 Mac，Tomcat 站点当前只给 Mac 和 Linux 注入。Rust 原生 `TomcatPanel` 和 `save_http_serve_qr` 函数存在不能证明三个 Windows 用户入口可进入，也未在本轮验证原 `Host/Qrcode` 悬停 1000 ms、264 宽、240 预览与 300 下载的同态窗口。
- `ImageCompress/Preview.tsx:239–295` 取可见结果，`Controller.ts:198–227` 按种类和压缩格式隔开前端代次，丢弃迟到渲染。下载带结果格式和 previewId，保存面板取消不导出，收到明确成功才请求定位。面板回传的是路径，`AppContext::remember_preview_destination` 另在原生进程关联预览和受控目标。`App.tsx` 注册首次选择处理，`composition.rs:119–131` 只在 Windows 为 Tools 设置 preview_access。预览导出原有业务参数仍是路径和 previewId，未引入渲染端指定授权正文的接口。
- `crates/modules/tools/src/image_compress/mod.rs:237–299,780–832` 受管预览按类型保留，Compress 按格式进一步区分。递增 generation，旧结果不能替换已完成的新结果。保存从当前缓存按 generation 查找，重开暂存文件，检查扩展名，jpg 与 jpeg 等同。保存的是完整编码结果，屏幕 before/after 是可缩小的 PNG。授权等待期间保留提交时的实际字节，不重新下载更新后的图，也不按 UI 当前选择换目标。原版下载以点击时闭包中的结果为准。缓存上限 128 MiB 与授权管道大小无关。默认 JPEG 显示 jpeg，原版建议 jpg。`system_codec.rs` 在非 Mac 没有提供 HEIF 编码、特殊格式解码及无损 AVIF，不能以扩展名允许列表证明该平台能生成所有预览。
- `image_compress/mod.rs::batch`、覆盖、备份与选源路径不传 preview_access。批量或普通下载不借报告中的预览动作增加提权。旧 `fork/module/Image/ImageCompressTask.ts:1027–1078` 对应普通写流程。预览受管根是 `ManagedDirectory::open(root, "tools")`，沿用当前模块自己的输出限制，不能把该例外推广至整个工具套件。

## 首次选择、授权与回执

### 目标限定与等待

- `windows_privilege.rs::is_default_root` 只承认未覆盖 FLYENV_POC_HOME 的 `%LOCALAPPDATA%\FlyEnv-Native-PoC`。普通用户可选其他位置正常读取，选择本身不赋予管理权限。`picked.rs::under` 按相对组件和角色检查，拒绝根本身、上跳、冒号、尾点、尾空格和控制字符。图像额外排除 tools 子树，限定八个扩展名。实际 Rust 预筛和执行端校验不是完全相同的集合。C# SafeParts 另查设备名，Go 结合 IsLocal 和 ValidatePathForRead/Write。Rust strip_prefix 不处理仅大小写差异，Windows 盘符、路径大小写、短文件名和联接点仍需实测。
- `windows_private.rs::selected_stamp` 请求 FILE_READ_ATTRIBUTES，用 OPEN_REPARSE_POINT，拒绝目录、重解析点与多链接。已有文件标识为卷序号和文件索引共 24 位十六进制，后接最后写时间与大小共 32 位十六进制。该值表明观察到的文件状态，不是文件内容摘要。图片不存在则记录 create。`picked/native.rs` 对父目录调用 canonicalize 后以 external_path 去除系统前缀，与原路径比较。
- `Selections::preview` 用 previewId 与路径匹配，成功移除映射。`submit` 只在普通拒绝后探令牌。已提升仍拒绝立即失败。原偏好尚未确认时，用已有全局 choice ID 或分配 `file-<修订>-<序号>`，每一个操作再配独立随机票。票据保存动作、已选目标、状态和必要时的实际图像字节。错误选择信封含 ID、ticket、动作与路径，`Reason.ts` 和 `WindowsController.ts` 只展示提炼出的动作及路径，不把字节、票据或脚本放进说明。
- `WindowsController.ts::picked` 校验错误分类、操作和 32 位票，复用现有首次选择，取消时通知后端撤票并返回 null。`Coordinator::select` 先持久化 method 及 choiceVersion 才确认该批等待者，改选偏好不会解锁旧票。`resume_selected_file` 只收票和取消标志，在 admission 中先取走票，释放状态锁后读当前偏好、取授权租约、重新核目标。真空文本导入为非 null 的空字符串。图片成功也返回空字符串，以非 null 判断写成。重复、未确认、已取消、无匹配票不能再次派发。业务不重开选择器。
- 原 `main/core/WindowsPrivilegeCoordinator.ts:80–112,162` 允许同一批等待者共用方式，持久化失败保留等待者。现 `WindowsController.select` 异常时主动结束等待并尝试 cancel，属共用协调器差异。原版 `main/Application.ts:707–723` → `main/core/AppHelper.ts:393–405` 的交互准备失败需触发安装提示并保留业务失败，下文有单独的直连漏报。

### 两套执行端

1. `windows_helper.rs::selected_document` 复用 hostsUac 或 hostsHelper 传输。角色为 selected-text 或 selected-image，与系统 hosts、特定 PHP 文档分开。帮助程序合同 `helper-go/contract/helper-contract.json` 的 nativeVariants 与 Go `main.go:890–904,933–949` 对应读三参数（路径、角色、状态）和写四参数（路径、角色、Base64、状态）。旧有单路径读和两参数写仍作为历史兼容存在，不是原生续作目标。共用 `hosts` 的内部变量名不代表该动作能改系统 hosts。
2. `windows_helper/health.ps1` 先核实例、计划任务、密钥、版本和健康，再对当前角色构造参数。绑定请求 key、模块、方法、参数数组、时间、nonce、PID 与客户端程序；UTF-8 编码及 JSON 转义与 Go `main.go:469–498` 交叉核对。每次重新读取键。只在明确收到匹配请求的 `invalid signature` 拒绝时重新签一次，服务端先验身份、签名和时效才分派。错误或丢失回执不换方式。Go `site_ca_windows.go::windowsDataDirectory` 以实际对端 PID 的令牌复核原 SID，获取其 LocalAppData，并由 `windows_document.go`、`utils/whitelist.go` 检查具体路径、允许根及安装保护。未将 SYSTEM 自己的环境目录作为用户根。
3. UAC 经 `windows_helper/broker.ps1`、`child.ps1`、`ActionPipe.cs` 的认证管道，认证后才传角色与文件数据。`HostsFile.cs::ExecutePicked` 按本地应用目录和固定相对路径验证，检查父级重解析点、文件 ID 与最终路径。两端已有文件都持同一打开句柄核实际文件、单链接、标识、时间及长度。读取回传 id 加点及 Base64。写前解码并复编码，检查格式头、扩展和身份。写内容相同返回 unchanged，实际写后截断并同步，失败尝试恢复原字节。恢复本身也可能失败，不能承诺所有副作用都回滚。新建时同目录暂存，Go MoveFile 或 C# File.Move 不替换抢先出现的同名目标。
4. 管道限制必须按层看。读取选定文件最多 5 MiB，专用响应上限 7,100,000。预览授权准入最多 6 MiB，写已有目标还会限制旧内容。Helper 整帧上限 1 MiB。UAC `broker.ps1` 使用 8,388,608 字符的输入行上限，恰好 6 MiB 图片的 Base64 已占满该行，算上元数据会更早失败。不能宣称 6 MiB 都能派发。既有大文件被小预览覆盖、超过边界的普通重试均与原通用写不同。未在 Windows 做边界实测。
5. `health.ps1:126–190` 拒绝错 key、未知状态、丢失回执、错误类型和非 changed/unchanged 写结果。`windows_outcome.rs::stamp/verify/run` 在工作线程核业务结果，按根、角色、路径、预期状态与正文隔离重复写，UAC 和 Helper 共享同一摘要。未知结果不清 pending，明确迟到结果释放。此为进程内同一写入的保护，不承诺不同数据、同名新代次、普通文件路径和进程重启后的全局去重。读结果经 `documents.rs::bounded_readback` 校验 24 位小写十六进制标识、Base64 和上限，`execute_selected` 比标识与当前目标。仍有如下缺口。

## 本轮可定位问题

以下以 09:27 北京时间的当前工作区为准。都是静态反例及预期影响，没有将其当作 Windows 复现日志。

| ID | 可复验输入与当前位置 | 影响与处置 |
| --- | --- | --- |
| IO05-D | 选择实际非空但拒绝普通读的配置。用同一卷和文件 ID 返回合法 `id.` 空串或更短的合法 Base64。`picked/native.rs:198–202` 只比 ID、当前 stamp 和解码上限 | 同一目标未变时可将截短值视作成功草稿。读回长度应与该 stamp 记录的实际长度一致，保留真实空文件。新增空、截短、过长、错误标识和文件轮换反例 |
| IO05-E / IO06-C | 使用未安装或无效的 Helper，已选 Helper 后由配置或 JSON 导入，或首次选 Helper 后由任意选定文件续作。`src/bridge/SelectedFiles.ts:14–30` 直接调用 FlyEnv，`src/bridge/index.ts:28` 只给 request 派发不可用事件 | App.tsx 的维护提示可能缺失。已有偏好的预览首调经过 ModuleClient，首次选择后的续作绕过。应在确定派发前的 helperUnavailable 路径只通知一次，并保留本次业务失败。丢失回执、用户取消和普通拒绝不进入安装流程 |
| IO05-F | Windows `src/modules/PHP/Files.tsx:49` 传 apache-custom.conf，原生 `export_config` 再拼 -custom。`LanguageProjects/ProjectFiles.tsx` 仅指定编辑语言，工具仍将 .flyenv 文件名作为提示 | PHP 得到 apache-custom-custom.conf。项目环境默认 .flyenv-custom.conf、过滤 conf。原 `LanguageProjects/index.vue:505–506` 给出 ps1 过滤，原 Conf 默认 apache-custom.conf。应分别检验默认名和过滤条件，保留确认覆盖与取消 |
| IO06-D | 原生预览另存后模拟普通写首次临时 EIO，第二次能成功。或首写发现父目录缺失。`image_compress/mod.rs:292–298` 仅 permission 进入回调，`picked/native.rs:38–44,114–134` 要求父目录已存在，先按 6 MiB 拦截 | 原受控普通重试可成功，现直接失败。复验合规目标普通重试次数、成功不探令牌、第二次非权限错误不授权。恢复顺序需保留根和目录身份保护，不能把任意错误转成特权写，也不能盲目重建已换代的目录 |
| IO06-E | 原生面板选定 A 后，在 imageCompressExport 首次普通写之前把 A 换成可写普通文件，或在原本不存在的位置放入新文件。`preview_access` 在普通失败后才比较 stamp | 普通 export_bytes 重新查看目标，可能把新占用者认成已允许覆盖的旧目标。新建防抢占只覆盖观察后发布的窗口。需要在首次实际写之前复核已选身份，拒绝后重试和派发前同样保持。相似地，读取普通重试若已变为可读，不会与拒绝后的原 stamp 关联 |
| IO06-F | 新建目标尚不存在，等待选择期间将父目录移走、在同一路径换成另一个普通目录，目标仍不存在。`Target.stamp` 是固定 create；两执行端检查路径和链接，不比对原父目录卷及索引 | 可能在换代目录写入。File.Move 和 MoveFile 只解决同名文件出现。需记录目录身份并在续作、实际授权后执行前复验，区分原先缺父与等待期目录被替换 |
| IO06-G | 构造 create 写回 unchanged。`windows_outcome.rs::verify` 的写分支将 changed 或 unchanged 都视为成功 | 现两执行端创建成功只返 changed，故这是回执兼容性负例，未见实际系统产生该值。应分别复核创建和已有同内容文件语义。普通成功、未知结果都不得被改成重复定位或重放 |

**生命周期边界。** 预览映射在格式与内容读取后才领取。旧代次已被替代、格式不符或读取失败时提前返回，可能未消费原映射。`Selections` 无独立预览淘汰上限。确认后如调用者未返回续作也未撤票，动作在本次进程内可保留到后续清理。普通交互的取消已覆盖撤票代码，不应将该观察夸大成正常取消必然泄漏。应复验关闭页面、重复打开、选择期间替换同类预览和长时间未返回的首次选择，确认旧数据不误用。

## 现有断言和运行证据

| 证据 | 能证明的范围 | 未包含 |
| --- | --- | --- |
| `/tmp/flyhelper-stage173/check.sh`、`/tmp/flyhelper-ps-test`、`ps176` | 暂存目录运行本机 pwsh 和 `tests/parity/verify-helper-windows.ps1`，日志含管道、签名、丢失回执、实例校验和 40 个综合情形。对比 active 与仓库的测试脚本、HostsFile.cs、health.ps1、broker.ps1、Go 入口和文件处理源码相同 | 40 例包含安装、恢复、其他业务，不能算成 40 个 IO05/06 测试。Go 三包结果为 cached，Windows 专用 Go 文件不由主机 go test 覆盖。脚本写有 Windows 构建命令，ps176 未单列其结果 |
| `verify-helper-windows.ps1:28–45,237–240,252–260,296–310,335–343` | 验角色、后缀、越界、PNG 头。私有测试管道验中文路径、读三参、写四参及签名字节。写 changed、错误布尔型、无回执各有断言 | 测试服务返回预设值，读例的请求状态和响应 ID 甚至不同，验证点在传输而非 `execute_selected`。没有访问真实 ACL、文件、SYSTEM 服务或 UAC |
| `cross176`、`nsh176` | flyenv-platform、flyenv-tools 和应用检查结束，末尾 Finished，保留 warning。nsh176 显示 checked flyenv-native | 没有读取或修改 Windows 文件的结果，不能由此推导 Windows 原生扩展及 TSX 实际运行情况 |
| `picked.rs::tests`、`documents.rs::tests`、`windows_outcome.rs::tests`、`helper-go/windows_document_test.go` | 已读独立票据、撤票和单次消费，歧义路径、错误角色、图像头、文件回执上限和未知结果锁定的源码断言。`crates/application/tests/wire/tools.rs:248–279` 有普通图片预览和导出样本。`crates/core/tests/config_exchange.rs`、应用 caddy_service、franken_catalog 有文件边界断言 | `cargo177` 显示 application 18 例通过、151 过滤，明确含两条 picked 和一条 checked_file_payloads，直接构建 Action 与 Selections，没有经过原生选择器。同批另有 PHP 的 a_shared_php_ini_authorizes_only_the_cgi_selected_by_the_user 失败，不能记为整体通过。其余仅见断言的用例不计已运行 |
| `tests/ui/WindowsHelperProbe.tsx:90–107` 及 `WindowsHelper.test.tsx:217–240` | 直接给控制器构造授权错误，检查路径可见、票据不可见、导入只续作一次、预览取消及失联不重放。`WindowsHelper-176` 共 19 条通过，含这两条 | 控制器用例注入替身，没有调用真实直连选择器、受保护写或安装提示。未获 Windows 同态中英文、明暗、窗口尺寸、焦点、覆盖确认和错误截图 |

## 复验动作

1. 在隔离的 Windows 测试账户使用实际默认数据根。设置 FLYENV_POC_HOME 会关闭本次受控路由。分别从已迁配置、项目环境、JSON、ImageCompress 五类预览实际点入。记录选择器次数、首次和第二次普通动作、令牌查询、偏好持久化、授权、真实写成和定位次数。反向确认普通根外动作、仅选目录、批量、通用 Base64 和二维码不会获得该许可。
2. 用普通可读、仅属性可读、属性也拒绝、已提升仍拒绝、空文件、5 MiB 与超一字节、编码异常、重名路径和父目录换代，交叉核运行根内外。比较原字节、目标字节、时间和身份、草稿与绑定，正常输出与源数据保护都需通过。对实际取消、越页迟到和重开后新输入分别复验。
3. 两种授权方式分别覆盖首次选择及已保存偏好、取消、保存选择失败、实例失效、明确签名拒绝、错误回执和发送后断连。核实际系统文件、同名抢占、重复提交、定位失败和通知次数。不能用安装成功或授权弹窗代替最终文件。原缺失独立入口及跨平台证据仍保持 OPEN。
