# 图片压缩工具独立前审

审查人 `/root/image_review`。基准 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，与原仓库当前 HEAD 一致。范围是 macOS arm64 的 Tools > Images > Image Compress。依据为基准源码、路径历史和本机 Sharp 探针。此记录不包含 AppKit 或新版实现验收结论。

| 行为 | 原版证据与迁移验收断言 |
| --- | --- |
| 导航 | `src/render/core/AppTool.ts` 动态导入并按序注册工具。`Tools/ImageCompress/Module.ts` 声明 `ImageCompress`、Images、index 2、原版图标和本地化标题，未限制平台。`Tools/Index.vue` 通过类别、收藏及已有窗口入口打开同一组件。验证正式入口、标题收藏插槽和中英文相同状态。无独立的服务、版本、托盘、权限或日志入口。 |
| 布局 | `ImageCompress/index.vue` 依次为批量处理、基础配置、压缩配置、图片效果、水印配置、纹理配置，默认批量处理。保留带边框标签、滚动配置页和内边距。批处理表格按路径持有行身份，列为多选、序号、路径、原图和处理后信息。macOS 只有同时支持图像及目录的加号，而 Windows/Linux 使用独立图像、目录按钮。验证同语言、主题、尺寸的默认、窄窗、滚动、各配置可见性与选择状态。 |
| 批量输入 | `BatchImage.vue`、`setup.ts`、`Image/index.ts::fetchDirFile`。支持多选（可见隐藏文件）、拖放文件或目录、递归发现，按扩展名大小写无关地收集 JPEG/JPG、PNG、WebP、AVIF、GIF、TIFF、HEIF。元数据解码决定实际尺寸、文件大小、格式及错误。先加入加载行，随后逐项更新；批量去重应覆盖重叠根目录及同一请求内显式重复。勾选删除只移除列表行。路径单元缩略应保留访问完整路径的方式。验证重叠目录、无支持文件、损坏图像和真实路径长文字。 |
| 批量输出 | `setup.ts::doProcess`、`Image/index.ts::doCompressTask`、`ImageCompressTask.ts::saveImage`。默认另存，必须选择输出目录。覆盖开关打开时必须选择备份目录。输出相对于源共同父路径保留子目录，转换格式调整后缀。备份必须先于源图变化并保留原字节。显示处理状态、每项原/新尺寸、大小、节省比例、错误，批次终态后打开目录。无显式取消按钮。测试坏图/不可写路径与好图混合、产物已写入后 Finder 失败、两张同名且转换到同格式、源与目标别名、备份失败、格式不变及改变的覆盖。 |
| 许可 | 批量使用三天试用，第一次调用显示试用消息并保存起点，已授权用户跳过门控，试用到期显示锁且后端拒绝。预览可独立使用。Rust 现有 `src/store/License.ts` 和模块 owner 的授权依赖可作为适配点。后端应以受控本地记录和现有授权接口判定，不依赖页面传入的布尔值或试用时间。验证首次、刷新/重开、恰好到期边界、过期拒绝无写入以及授权后操作。 |
| 基础与设置 | `BasicConfig.vue` 的可空宽高各 1–9999，保持原格式或显式选七种格式，压缩开关、禁止放大、快速缩图、保留元数据。默认保持格式、开启压缩和禁止放大，fit=cover、centre、cubic，超时 30 秒。高级配置可检查禁止缩小、ICC 和插值（nearest/linear/cubic/lanczos2/lanczos3）。`setup.ts` 用 `flyenv-tools-imagecompress` 保存配置和试用起点，处理清单、选中、目录、预览文件与运行结果只保留在会话。验证默认、编辑持久化、重启、旧配置缺少边框字段及配置损坏。 |
| 编码 | `CompressConfig.vue` 的四个卡片标签为 JPEG、PNG、WebP、AVIF。JPEG 可调质量、逐行、mozjpeg、色度采样，PNG 有质量、等级 0–9、自适应滤镜和调色板，WebP 有图像/Alpha 质量、无损、智能色度抽样，AVIF 有质量、力度、无损。另在批处理及基础预览中有 GIF、TIFF、HEIF。验证真实文件头、解码、尺寸、透明度、元数据/ICC、可观测的参数效果及编码器缺失时的实际错误。比较体积变化与语义须允许不同编码器的字节差异。 |
| 效果 | `EffectsConfig.vue`：边框（默认宽 1、#BDBDBD）、圆角（默认 8）、翻转、旋转、模糊、锐化、Gamma、色相、亮度、饱和度、阈值、透明度、灰阶、反色、标准化、色彩空间、自动裁边。历史 `b1a20203` 把边框放在图像效果之后以免染色，圆角按最终尺寸夹限，透明格式保持 alpha，JPEG 在圆角后白底。验证与水印/纹理、透明度、旋转叠加时，内容和边缘皆实际保留。阈值用于 batch，normalize 在效果预览中生效但 batch 管线没调用，迁移时显式记录并补齐界面语义。 |
| 水印与纹理 | `WatermarkConfig.vue` 有文本/图片、自定义路径、字号、颜色和背景、宽高（含百分比）、透明度、九点定位、XY 偏移及单个/平铺间距；`TextureConfig.vue` 有网格/点/线/噪声/自定义图，以及按类型条件显示颜色、透明度、线宽/间距/点尺寸/强度、混合模式、角度和缩放。启用后显示当页预览。单张预览单独处理该效果，批量顺序为基础变换、纹理、水印、透明度和输出边缘。用可辨识像素和 Unicode 水印验证定位、重复、裁切与无效素材错误。 |
| 预览与导出 | 五种配置各自有选图后自动运行、手动重试、运行中状态、错误清理、保存与 Finder 定位。基础显示尺寸、字节和压缩结论，压缩标签预览输出选定编码，支持拖动分割比较与单独展开原/效果图。效果、水印和纹理有左右比较。保存确认/取消、真实字节可解码和扩展名匹配须验证。原版 `initTestImage` 无可达页面调用，Sharp 示例代码的预设工厂也无 UI 调用。 |
| 生命周期 | 配置加载与保存属于工具，批量与异步探测/预览通过一个模块 owner 保有请求快照与状态；选择和对话框由页面维护。文件读取、任务队列、备份、编码和写入由 Rust 持有。测试重复触发、导航离开再返回、预览迟到/失败、第二批输入选择与旧批的快照隔离。使用原生文件对话框和真实文件断言，分开记录源码、单测、开发宿主和固定应用证据。 |

需要明确处置的原版边界：

- 本机 macOS arm64 Sharp 0.35.5/libvips 8.18.7 通过 `sharp(input).png().toFile(input)` 复现拒绝在同路径写入。应编码至独立缓冲或同目录暂存，再原子提交覆盖；先检查所有输出/备份碰撞与源文件身份，保证坏文件不会污染其他结果。基准代码会把改格式时的备份文件后缀也改成输出格式，即使复制的是原字节。推荐按真实原格式保留备份名，明确记录适配。原版转换可能留下源图，应以贴合源保全的产品语义和实跑结果记录选择。
- 本机同探针复现 JPEG/WebP/AVIF 的 quality=0 校验失败、JPEG 4:2:2 被拒、HEIF 默认 HEVC 遇到 “Unsupported compression”；PNG quality=0 与 AVIF effort=9 可生成文件。运行时能力、输入限制和潜在替代的真实证据须逐项记录。AVIF/HEIF 的 libvips 元数据可能使用共同 HEIF 容器命名，不能仅以 `metadata.format` 推断原扩展名。
- `fetchDirFile` 的单路径 stat 错误会终止全部扫描，`TaskQueue` 独立任务负责逐项结果。覆盖及选目录的风险点应遵循失败边界，拒绝真实依赖失败、保留独立成功、处理批次部分完成。定位 Finder 失败只是已完成工作后的附加结果。
- 原版压缩预览 JPEG 强制打开两项编码选项，基础预览重新编码读取输入/输出，可能让展示字节与磁盘真实文件有偏差。效果预览在边框/圆角时输出 PNG，圆角把显式 JPEG 视作白底。原版未提供该模块专属测试，补回归时要用实际预览和文件数据。
- 原版持久化浅层覆盖和按路径回填会有初始化、重叠筛选、导航重建后的竞态。迁移的首次载入与并发读写应保证现有偏好不被默认值覆盖，数据写入请求以启动时快照运行。

历史核对：`90df8523` 与同组提交引入批量、配置与预览；`f3b8549e` 至 `6e7b8247` 涉及试用/授权路径；`494c7bfa` 使 fork 采用当前语言；`c9264299` 显式返回空的服务配置/日志；`b1a20203` 引入可组合边框和圆角。MCP 接入历史中，目标专用文件、预览、批量动作的现行调用点位于 Tools；未发现目标专用 MCP 公开动作、服务生命周期或系统软件安装。

## 2026-12-20 增量前审

基于 Rust 02a390c6 和原版 c39c72df，独立 reviewer /root/pre 在交换前从 Tools/index.vue、ImageCompress 六页与五个 Preview、setup 和 ImageCompressTask 提取正式入口、列表、配置、导出和重入语义。交叉核实后通过。沿用已有试用、授权和文件安全前审，补核 b1a20203 的白底、圆角和真实 MIME。git log -S compressionRatio 定位 90df8523。原版仓库干净，新版已有其他工具、共享主题与导航未提交改动，本轮只接入现有外框。

本轮 ADAPT 使用 NSH 原生数值框、选择器、单选、色彩和图内滑块，保留中英文、工具标签顺序和每页滚动。REUSE 现有目录与授权。批次的不可变路径、目录和配置属于 Tools controller，Rust 校验并按项发布，成功、失败均停止进度采样。保留损坏项的独立错误。预览仅当前代次可见，临时文件由 Rust 按预览键替换与回收。

审查范围映射如下。image-compress.entry 覆盖工具箱至六页，image-compress.scan 覆盖文件与目录到表格，image-compress.batch 覆盖授权及输出，image-compress.settings 覆盖选项和恢复，image-compress.effects 覆盖像素与叠加，image-compress.preview 覆盖统计、比较与导出。/root/pre 核实上述处置后同意进入实现。

## 2026-12-20 交互增量

独立前审 /root/pre，从 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 ImageCompress 及 Element Plus 2.14.4 对照 Rust 1efe5f1f。用户补充指出手柄内图标偏移。

| ID | 独立发现及处理 |
| --- | --- |
| V1 | 五处预览共用单图查看器。补遮罩、居中、关闭、滚轮与按钮缩放、拖动、旋转和尺寸切换。按已有桥接约束显示预览数据，原尺寸指布局大小。 |
| V2 | 全图滑块抢占左右图点击。以分界条接收拖动，双箭头独立居中。保留图例点击入口。 |
| V3 | NSH 提供原语，项目内没有完整弹层。组合色相、饱和度、明度、可选透明度、文本与提交撤销。边框清空恢复默认，字色与纹理清空保存 null，背景单独关闭。 |
| V4 | 背景未启用时仍显示禁用色块，九宫格按角、边和中心区分。素材输入可编辑并保留文件选择。 |
| V5 | 纹理先线宽后间距，自定义也有颜色。类型切换只重设当前参数。关闭水印、纹理时清除该预览并使在途返回失效。 |

### IMG-UI-07 同目录另存

/root/pre 独立核查原版 c39c72df 的 Image/index.ts 与 ImageCompressTask.ts。原版按公共目录拼接路径，同名时 Sharp 可能拒绝同路径输入输出，缓冲分支还可能覆盖原图。采用 ADAPT，关闭覆盖且唯一目标为自身时生成副本，保留其他目标冲突保护。

## Tomcat 宿主注册的 L2 影响 · image-compress.preview

/root/review 核对 src/render/components/Tools/ImageCompress/BasePreview.vue。BasePreview、CompressPreview、EffectsPreview → Preview.tsx → Controller.ts 的 choose_image_compress_paths(false)、choose_save_path、imageCompressExport、show_image_compress_output。只查预览，不扩展到批量。

历史对照见 docs/v1/evidence/macos/tools-image-compress/README.md。L14、L34、L41 c37c3a33 后续复测覆盖 L8 初次阻塞，真实面板 Open/Save 取消及提交，七种格式导出解码见 Rust 文件断言。原版 ImageCompress/setup.ts:244 按 MIME 命名，起点按后端格式和 previewId 导出。不能推断取消时 Finder 负事件已有观察。

PARITY {"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","platform":"macos","start":"75bc79e825d7acd012b64262f401c29daf0287f3","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"},"target":"tool.ImageCompress","behavior":"image-compress.preview","reviewer":"/root/review","source":"src/render/components/Tools/ImageCompress/BasePreview.vue","categories":["UI","FILESYSTEM","FAILURE"],"expected":"选择图片后展示处理结果，下载当前预览时由保存面板选目标，取消不导出，保存成功后定位文件。","scope":"BasePreview、CompressPreview、EffectsPreview → Preview.tsx → Controller.ts 的 choose_image_compress_paths(false)、choose_save_path、imageCompressExport、show_image_compress_output。只查预览，不扩展到批量。","forward":"IMG-FILE-03","reverse":"IMG-UI-02"}
