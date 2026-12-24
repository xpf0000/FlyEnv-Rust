# Tomcat 原生面板的共享入口影响

仅核对 ext/flyenv-native/src/lib.rs 增量。相对 75bc79e8，删除 mod tomcat 声明及注册 TomcatPanel 两行后与起点逐字节相同。逐项比较登记的其他实现文件，均与起点相同。独立原生方法只接收站点 ID、revision 和显示网址，保存目标由系统面板返回。原 FlyEnv 的方法、共享导出实现、既有调用时序与权限均不变。

以下为已有实机观测与本次源码差异的配对。修订号是原观测的实际生产修订。未在本次 Tomcat 工作中重复执行旧工具的系统写入。原回执、命令、限制和历史评审仍保留。未将旧索引缺失项计为 CLOSED。仅对照原有操作，不扩大到各工具整体签收。

## B64F4

[原实测](base64-file-converter/README.md)。Base64FileConverter.tsx → export_base64_file → export_media_snapshot → reveal_path。隔离受管目录拒写、取消覆盖及失败不定位。

PARITY tool.base64-file-converter B64F4 B64F4.1 16927b2a5f19a569d63e2ce2caa245e7081f6f19 52634 提交 data URL，磁盘读回 00 ff fe 80，Finder 选中结果
PARITY tool.base64-file-converter B64F4 B64F4.3 16927b2a5f19a569d63e2ce2caa245e7081f6f19 52806 受管根拒绝替换，原 protected 文件保留

## B64F5

[原实测](base64-file-converter/README.md)。Base64FileConverter.tsx → import_base64_file；单选、拖放首项、取消和路径读取失败。

PARITY tool.base64-file-converter B64F5 B64F5.1 16927b2a5f19a569d63e2ce2caa245e7081f6f19 52457 选择 FlyEnv-Input.bin 得 data:application/octet-stream;base64,AP/+gA==，再取消结果未变
PARITY tool.base64-file-converter B64F5 B64F5.2 ec40b12da2715a12be4e4b0e0dfaad7071b78974 52247 拖入多文件读取首项，缺失路径保留原结果，重试空文件

## tool.SSLMake.SSL2

[原实测](sslmake/README.md)。SSLMake.tsx → choose_certificate_path(rootCA) 和 choose_project_directory。分开验证两种面板及空值提交无生成动作。

PARITY tool.SSLMake tool.SSLMake.SSL2 SSL2.3 fde13b0aec5d8e5996d2f4dbe2f2be82f92fd541 根证书和目录面板各自取消保持字段，选择后分别填回文件和目录
PARITY tool.SSLMake tool.SSLMake.SSL2 SSL2.2 4246bd4f0d22bf24e5bc1e266e80f0df4a8b24d4 空提交出现红框，编辑后恢复，空提交未签发

## tool.SSLMake.SSL5

[原实测](sslmake/README.md)。SSLMake.tsx → reveal_ssl_root，核对所选外部根、关闭提示、旧失败提示恢复及无自动导入。

PARITY tool.SSLMake tool.SSLMake.SSL5 SSL5.2 fde13b0aec5d8e5996d2f4dbe2f2be82f92fd541 确认后 Finder AX 选中外部根证书，没有安装根证书
PARITY tool.SSLMake tool.SSLMake.SSL5 SSL5.1 4246bd4f0d22bf24e5bc1e266e80f0df4a8b24d4 失败重试成功后旧错误消失，关闭成功提示，没有自动安装

## image-compress.preview

[原实测](tools-image-compress/README.md)。BasePreview、CompressPreview、EffectsPreview → Preview.tsx → Controller.ts 的 choose_image_compress_paths(false)、choose_save_path、imageCompressExport、show_image_compress_output。只查预览，不扩展到批量。

PARITY tool.ImageCompress image-compress.preview IMG-FILE-03 c37c3a339f2d0b37d7fa9b3b0f4924d2ef850bb7 按预览标识导出 JPEG、PNG、WebP、AVIF、GIF、TIFF、HEIF，重开解码为目标宽度
PARITY tool.ImageCompress image-compress.preview IMG-UI-02 c37c3a339f2d0b37d7fa9b3b0f4924d2ef850bb7 初轮面板阻塞由后续 AppKit 复验覆盖，取消 Open、确认 Open、取消 Save、确认 Save，输出宽 32

## QR4

[原实测](tools-qr/README.md)。QRCodeGenerator.tsx → save_tool_qr → tools.ext.generateQr → export_qr，核对默认名、尺寸、内容、受管根及失败不定位，同 Tomcat 站点图隔离。

PARITY tool.qr-code-generator QR4 QR4.2 85beec632e4cf53fb80230cca7c0fa51ee0bf67a 工具默认名 qr-code.png，PNG 为 1024²，Vision 解码飞行测试-123
PARITY tool.qr-code-generator QR4 QR4.5 85beec632e4cf53fb80230cca7c0fa51ee0bf67a 受管目录拒写，没有 qr-code.png，系统新建目录后重试成功并解码
