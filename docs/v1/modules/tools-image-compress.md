# 图片压缩 macOS arm64

状态 VERIFIED（macOS arm64）。原版基准 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `f73fff44a9978bf9c82796bd3943445866d6aa24`。原版运行 4.21.2，macOS 15.0.1 arm64。Rust 入口、业务及截图均属 NEW，复用 Tools 的目录、搜索、收藏和现有许可证。服务、版本安装、托盘及专属 MCP 入口 N/A，见独立前审。

- [独立前审](../reviews/tools-image-compress-pre.md)
- [原版运行截图](../evidence/macos/tools-image-compress/original-batch-1200-zh-light.png)

| 行为 ID | 迁移和验证 |
| --- | --- |
| image-compress.entry | 分类、图标、标题、收藏、六页与窄窗口，按原版可达入口适配 |
| image-compress.scan | 原生选择/拖放、递归去重、元数据、空与损坏文件、独立扫描问题 |
| image-compress.batch | 另存与备份覆盖、格式和路径、独立终态、目标碰撞、Finder、试用/许可证 |
| image-compress.settings | 基础、编码和效果设置，工具专属持久化及重开 |
| image-compress.effects | 变换、边框、圆角、纹理和水印，验证叠加顺序及像素 |
| image-compress.preview | 五种预览、真实统计、保存和取消、迟到结果、原生交互和视觉对照 |

配置数据由 Tools 私有文件持有。页面持有当前标签、选择和表单控件。模块实例持有文件表、目标目录、运行状态及预览请求。Rust 持有扫描、编码、备份和发布。开始时冻结配置、输入与目录。元数据和批量按项返回结果，单项失败保留其他项结果。重复运行由控制器拦截，离开与重入不释放正在执行的批次。预览按代次忽略旧结果。无服务或伴随进程，原版没有批量取消入口。验收覆盖重入、重复、错误重试和真实输出。

批量先检查目录、试用/许可证、相互冲突的目标与备份。每项先编码，覆盖时先保存源文件快照，随后同目录原子发布。输入读取、备份和目标写入分别是相关单项的必要依赖；打开 Finder 是附加动作。转换格式时保留原图，并让备份扩展名和原字节相符。原版同路径覆盖与备份后缀问题见独立前审。原生界面的运动沿用共享控件，任务期间显示处理中并在终态恢复交互。

## NOW

本轮 DELTA 6/6。Rust 起点 02a390c64bd92565437a294c6b824e906692a15c，冻结生产提交 c37c3a339f2d0b37d7fa9b3b0f4924d2ef850bb7。原版与工作区基线、各项运行条件和失败后复测见[证据](../evidence/macos/tools-image-compress/README.md)。[独立后审](../reviews/tools-image-compress-post.md)已复核。保留旧的扫描、编码与备份断言，补实窗 01～06 和实际同图比较。未改其他工具。日后按变更复测。

- 原版 Vue 转 NSH。数值框、单选、下拉、颜色、九宫格、图内滑块和弹窗放大均由原生控件承载。宽屏元数据两列，统计四列，窄屏分别一列和两列。JPEG 和 Lab 保留格式名，修正原中文“跳过”和“实验室”。
- 文件写入以目录描述符为根，拒绝重定向、软链接和冲突，覆盖前复核源身份。扫描和批量各最多两路，限制解码峰值。试用从有效输出请求开始，错误不提示为成功。真实激活使用原有许可服务，模拟 provider 只在测试内。
- 原版 Sharp 与本机编码器输出字节可不同。缩放使用分阶段缩小和不同插值核。CMYK、Lab、RGB 以系统色彩配置做软打样后返回 RGB，不产生可编辑的 CMYK 分色文件。JPEG、PNG、WebP 验证 EXIF/ICC，TIFF 写 ICC，有损 AVIF 写 EXIF，不承诺所有格式任意元数据无损往返。SVG 仅渲染本地矢量图形。HEIF 使用系统 sips，无损 AVIF 需 Homebrew 或 MacPorts 的 libavif（avifenc），缺失返回单项错误。
- 仅验 macOS 15.0.1 arm64 正式开发宿主。Windows、Linux、发行签名与公证未验。全局 Clippy 和 ohmyrust audit 非绿，详见证据，未修改无关代码。

### 2026-12-20 公共组件与样式增量

从 1efe5f1f 到 e7c0b87d。settings、effects、preview 的 V1–V5 [复验记录](../evidence/macos/tools-image-compress/README.md)覆盖选色、清空、大图和图内拖动。公共 ImageViewer 按源尺寸布局已有预览，沿用单图 1 MiB 传输上限。公共 ColorPicker 组合 NSH 的色域、色相、透明度和文本输入，确认时提交。其他工具未接入。

### IMG-UI-07 同目录另存

11d0f754 修正 image-compress.batch。关闭覆盖且输出路径与该图自身重合时，自动另存为 `名称-compressed.扩展名`，已有文件继续用 `-compressed-2` 等编号。覆盖模式仍要求独立备份，多个来源争用同一目标仍拒绝。见[实窗结果](../evidence/macos/tools-image-compress/same-directory.png)。
