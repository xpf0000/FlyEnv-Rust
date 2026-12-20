# 图片压缩 macOS 实测

2026-12-20，macOS 15.0.1、arm64。原版 FlyEnv 4.21.2，固定源码 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust 起点 `f73fff44a9978bf9c82796bd3943445866d6aa24`。使用专属临时数据根与正式 Tools 入口的 NSH AppKit 开发宿主。面板尝试的宿主报告 build 1。锁屏时开发宿主将窗口内容绘制到截图。最终冻结验收待做。

| 断言 | 结果 | 依据 |
| --- | --- | --- |
| IMG-UI-01 | PASS | 1200×800、中文浅色、正式入口、批量空态、拖入正常及损坏 PNG、基础配置。 |
| IMG-UI-02 | BLOCKED | 真实 Open 面板取消未由 AX 观察到。保存／取消和读回未执行。 |
| IMG-UI-03 | NOT_RUN | 系统目录面板之后的混合批次、Finder 及文件断言待跑。 |
| IMG-UI-04 | NOT_RUN | 系统备份面板、覆盖、重启及原始备份字节的实窗断言待跑。 |
| IMG-UI-05 | NOT_RUN | 800 点、英文深色、五种配置预览与原版同态对照待补。 |
| IMG-FILE-01 | PASS | Rust 实写备份后覆盖，备份字节与原文件逐字节一致，结果重开得到目标尺寸。 |
| IMG-FILE-02 | PASS | 两同名转换目标碰撞后无污染，独立图片成功写入。 |
| IMG-FILE-03 | PASS | JPEG、PNG、WebP、AVIF、GIF、TIFF、HEIF 逐个预览编码、按导出标识保存，实际文件重开并解码到目标宽度。 |
| IMG-TRIAL-01 | PASS | 过期试用调用返回专用错误，目标目录无输出。首次试用及重开由覆盖测试验证。 |
| IMG-ENC-01 | PASS | PNG 调色板能改变色表颜色数并真实写出 Indexed 文件。 |
| IMG-LIMIT-01 | PASS | 纵横比极端的单轴扩大和过大的双轴请求被拒绝。 |
| IMG-PIXEL-01 | PASS | 圆角、边框与透明度的成品像素通过。 |

[原版批量空态](original-batch-1200-zh-light.png) · [Rust 批量空态](rust-batch-1200-zh-light.png) · [Rust 批量混合文件](rust-batch-files-1200-zh-light.png)。原版和 Rust 均为 1200×800 中文浅色。空态可对照，原版表格位置、图标和选择框仍有差异。

- `cargo test --offline --locked -p flyenv-tools` 退出 0，29 项通过。重测因预览导出契约、编码、像素预算和路径改动。
- `python3 scripts/check-wire.py --write --self-test` 退出 0，81 个 DTO/枚举与 553 个方法匹配，生成的 TypeScript 已更新。重测因预览导出改由后端持有产物。样本还用真实好坏 PNG 通过应用入口扫描、批处理与导出。
- `nsh check` 退出 0。移除项目 NSH 类型不支持的 Text 属性后重测。最终追加配置滚动容器的测试定位符。
- `python3 scripts/check-architecture.py --runtime` 和 `--self-test` 分别通过。重测因 Tools 的生产操作与许可依赖变动。
- `python3 tests/ui/verify-tools-image-compress.py --smoke-only` 退出 0，正式入口 IMG-UI-01 可独立复跑。
- `FLYENV_IMAGE_RECORD=1 python3 tests/ui/verify-tools-image-compress.py` 新增断言覆盖 AppKit 面板及实际输出。两次前台尝试在侧栏滚动后定位不到工具箱，测试配置收窄侧栏后正常打开。后续后台和前台尝试均通过 IMG-UI-01 与宽度字段操作，并在取消 Open 面板时停止。实际会话报告 `CGSSessionScreenIsLocked=Yes`。解锁后只需重测面板依赖项与缺失的视觉断言。
- `python3 scripts/check-migration.py --self-test` 退出 0，10 项检查器测试通过。

## 2026-12-20 复验（覆盖上方历史状态）

起点 02a390c64bd92565437a294c6b824e906692a15c，macOS 15.0.1 arm64，先执行 `export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`。系统默认 rustc 1.86 不能构建现有依赖，使用 rustup stable 1.100.1。

- IMG-UI-01～04 PASS。正式 App.tsx，隔离 HOME 和 FLYENV_POC_HOME。首轮 attach 被 Rust 源码重建打断，固定实现后复测。以 64×32 PNG 和损坏 PNG 拖入、输入宽度 32，取消 Open、确认 Open、取消 Save、确认 Save、混合批次另存和备份覆盖。输出头 32×16，坏项无文件，另存保留源字节，覆盖前备份逐字节一致。导出解码另见 IMG-FILE-03。
- IMG-UI-05 PASS。同一数据目录重启 800×720 英文深色，基础页宽度仍为 32，磁盘配置一致。窄窗选图第一次因后台宿主无法从 Finder 取得焦点失败，改前台并拆出 --narrow-only。单独窄窗用例用预置配置，不代替重启断言。
- IMG-REF-01 通过 `python3 -B tests/ui/verify-tools-image-compress.py --compare <3840x2160.png> <3298x1082.png>` 复拍。两份文件复制进独立目录，含用户桌面的图片仅临时查看，不入库。基础 2048 自动高、WebP，实得 2048×1152。原版 imageBaseTest 对输入输出再执行 Sharp.toBuffer，本实现按磁盘和实际导出流计数，故基础样本原大小 1774.49 KB 与原版 1437.48 KB 不同。压缩预览按所选编码独立运行，图内滑块原位 50%，拖动 180 点后分界与手柄一起右移。小图增长显示正号与红色，大图缩减显示负号与绿色。
- IMG-RUST-01 PASS。`cargo test --locked -p flyenv-tools image_compress -- --include-ignored` 18/18。覆盖七种导出解码、路径别名与重定向、重试、碰撞、限额、试用、顺序、元数据、缩放、色彩、纹理和水印。JPEG ICC 首试失败，改为从 1 开始编号 APP2 后读回通过。复审发现像素字符串和居中偏移错误，增加 32×24 画布中 8×6 不透明区域逐像素断言。
- L2。`python3 scripts/check-wire.py --write --self-test` 通过 81 个 DTO/枚举和 555 个模块方法。新增 imageCompressList 与 imageCompressProgress，保持原 scan/batch 接口。宿主增加含 SVG 的素材选择。根与 runner 两份锁同步。架构、迁移检查通过。
- 质量记录。ohmyrust doctor、deps 退出 0，audit 退出 2。目标中的 PROD_UNWRAP 指向 tests.rs 测试辅助函数，另有布尔参数与 clone 密度警告。严格 Clippy 最初报告新编码器定长分块警告，修复后仅剩 converters.rs 和 json_converter.rs 六个目标外问题。未跑全工作区 gate。
- IMG-UI-06 PASS。首次 --narrow-only 直接预填私有文件被目录保护拒绝，已删除该预置。使用空目录进入正式窗口，逐页启用水印和纹理，分别选择合法 PNG，效果、水印、纹理三次都出现左右对比。见 [效果](effects-preview-800-en-dark.png)、[水印](watermark-preview-800-en-dark.png)、[纹理](texture-preview-800-en-dark.png)。窄窗脚本的基础页截图和真实重启截图独立保存。
- 冻结生产代码 c37c3a339f2d0b37d7fa9b3b0f4924d2ef850bb7。新测试和文档不改变运行代码。正式应用通过 NSH macOS 宿主运行，使用当前工作区的共享外框和主题，未打发行包。nsh check 通过（修复 SVG 资源类型后）。默认 JPEG 质量 80，第二轮用原版窗口的质量 90，原图 108.61 KB，输出 75.50 KB，节省 33.11 KB（−30.48%）。原版 Sharp 输出 86.16 KB。新版预览与批量共用本地编码器，不额外强制原版预览的 trellisQuantisation、overshootDeringing。WebP 81.13 KB，原版 80.56 KB。双图真实对比只用临时副本。
- IMG-UI-05 补验 PASS。首次窄窗独立测试误用了重启截图名，已分开保存。最终 `FLYENV_IMAGE_RECORD=1 python3 -B tests/ui/verify-tools-image-compress.py --restart-only` 从中文浅色 1448×1055 填 32 和 PNG，再以同一临时目录启动英文深色 800×720，宿主端口 54388 → 54409。断言磁盘字段与界面选中 PNG，独立目视 [重启截图](restart-800-en-dark.png) 两项均正确。此前独立窄窗的目录冲突没有计入成功。
- IMG-TRIAL-02 PASS。`cargo test --locked -p flyenv-tools image_compress::tests::settings_reopen` 1/1，坏配置拒绝读写且字节不变，过期后授权 provider 返回 true 可恢复使用，重开保留设置。使用模拟授权来源，未变更真实许可证。
- 分项复跑入口为 `FLYENV_IMAGE_RECORD=1 python3 -B tests/ui/verify-tools-image-compress.py`。01～04 取前台混合批次执行，05 取 --restart-only，06 取 --narrow-only。各次独立执行，不宣称同一次从头跑通。截图中临时路径会变化，普通截图仅用测试 PNG。
- 命令口径。批量及保存的退出 0 记录取增加重启段前的完整脚本。扩展版第一次执行通过 01～05 后在 06 的后台面板停止，按影响分别补验。宽屏 basic-result、jpeg-result、jpeg-drag 为渐变和标签箭头微调前的测试样本。最后版本的渐变和对比手柄通过 --compare 私有样本核对。保留失败记录但不入库私有图片。

### 2026-12-20 图片查看与选色增量

macOS 15 arm64，中文浅色，1448 × 1055，生产 App.tsx 的工具箱入口及临时数据根。起点 1efe5f1f，生产提交 e7c0b87d。用户截图指出原证据没有覆盖大图打开、色盘展开及手柄内部居中。仅替换这些受影响的视觉和交互断言，编码、批量、导出与许可证的历史结果沿用。

- V1、V2。执行 `python3 -B tests/ui/verify-tools-image-compress.py --compare <3840x2160.png> <3298x1082.png>`。两个本地文件的隔离副本通过系统选图面板导入。原图和效果图点击、居中遮罩、缩放、平移、左右旋转、尺寸切换、X 和 Esc 关闭通过。压缩页手柄右拖 180 点后位移大于 150 点，再点击效果侧成功打开。用户桌面截图及含原图的结果未入库。
- V3–V5。最终选色清空语义调整后单独执行 `python3 -B tests/ui/verify-tools-image-compress.py --controls-only`。拖选红色后确定，第二次改色用 Esc 取消，检查保存文件仍为红色。清空字色存 null，文字清空存空串。[选色弹层](watermark-color.png)与[纹理参数](texture-ok.png)使用隔离配置。显式透明仍可通过 alpha 调整。
- 公共组件与清单检查通过。执行 `nsh check`、`nsh test tests/Gate0.test.tsx --target macos`、`nsh test tests/ui/EditorCommands.test.tsx --target macos`、`python3 scripts/check-architecture.py`、`python3 scripts/check-migration.py`。Windows、Linux 未运行。鼠标滚轮和键盘上下键缩放未单独实测。
- 补验素材清除。切换图片水印，手动填入临时路径并点击清除，持久化 imagePath 为空串。

### IMG-UI-07 同目录另存，macOS arm64

9d709b5b 的旧断言将同目录另存列为失败。用户报告触发复验，新增回归先复现 Image destinations overlap，11d0f754 已修正。

- `python3 -B tests/ui/verify-tools-image-compress.py --same-directory` 通过。[窗口](same-directory.png)中覆盖关闭，选择源目录，两份 64×32 PNG 均另存为 32×16，逐字节核对原图，损坏行独立报错且无输出。
- `cargo test --locked -p flyenv-tools image_compress` 19 通过，显式追加 `image_compress::codec::tests::avif_lossless_pixel_roundtrip -- --ignored` 1 通过。含已有副本、重复运行、换格式、备份及多源冲突。
- nsh check、架构与迁移检查通过。flyenv-tools 全目标 Clippy 普通模式通过，严格模式被 converters.rs 与 json_converter.rs 六条诊断阻断。ohmyrust doctor 和 deps 成功，仓库 audit 报 387 错误、214 警告。Windows 和 Linux 未运行。
