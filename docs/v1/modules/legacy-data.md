# 旧版用户数据副本迁移

**状态**　原版目录识别及部分既有格式已复验。完整副本导入待接入。[原版路径、权限和实测](../reviews/legacy-data-pre.md)

llama.cpp 的独立副本已在生产原生窗口验证。[插件旧数据](../evidence/macos/llama-legacy/README.md) LPREF01–03 的应用偏好导入保留首次引导入口。早期验收同时覆盖设置页，此次对齐后通用页不再显示导入。已验证语言、主题、编辑器、模块显隐、回滚和并存。[应用偏好实窗](../evidence/macos/legacy-preferences/README.md) · [前审](../reviews/legacy-application-preferences-pre.md) · [后审](../reviews/legacy-application-preferences-post.md)

LVER01–03 早期验收使用 **设置 → 导入旧版软件版本设置**。通用页按原版对齐后这个入口已移除，当前[隔离夹具](../../../tests/ui/LegacyImportCapture.tsx)保留原组件和真实文件选择器，不能据此认定正常窗口仍可导入。扫描目录与选中项来自旧 `user.json`，备注由 macOS ZIP 的 `Migration Tools/llama.cpp/Version Notes.md` 指引从已退出的 Electron 资料副本导出。预览后确认才保存目录、探测安装并恢复匹配的选择和备注。先提交通过确认的规范目录，再走普通模块的版本列表和缓存。现有版本选择和同安装的备注保留。扫描失败时保留独立提交的目录，结果逐模块报告。[前审](../reviews/legacy-version-preferences-pre.md) · [真实备份、失败回归与窗口证据](../evidence/macos/legacy-versions/README.md)

LHOST01–03 从 **站点 → 更多 → 导入旧版站点** 选择副本，支持 `host.json` 编码和 `hosts-custom.json` 明文。生产桥接已验证在现有 Sites 所有者下确认目标修订、取消、保留源文件和重复预览。缺少目录、证书或当前引擎不支持的自定义 rewrite 的条目由用户编辑确认。原版 Apache、Nginx 和 rewrite 配置旁车尚未恢复，正常窗口和服务消费者仍待验。[前审](../reviews/legacy-site-registry-pre.md) · [实测](../evidence/macos/legacy-sites.md)

- 允许用户分别选取旧设置与服务根，预览将迁移的内容、目标与已有冲突。先按实际文件身份和权限验证输入。
- 使用独立目标验证第一次导入、重复执行、同名冲突、部分失败及回滚。校验源副本中的数据、配置和凭证在流程前后逐字节一致。
- 用正常窗口打开已迁移的站点、设置、安装选择和适用数据库，验证配置、数据与进程归属。真实原版、其 Helper 和系统资源与新版保持可独立使用。
- 记录不同系统的应用数据、运行根与便携布局。区分源路径辨认、格式夹具、原生导入与实际服务的验收结果。
