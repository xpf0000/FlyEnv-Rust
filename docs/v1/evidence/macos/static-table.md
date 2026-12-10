# 静态版本表验证

macOS arm64，rustup stable 1.100.1，Native Shell 0.8.1。原版基准与行级断言见 [独立前审](../../reviews/version-static-pre.md)。命令从仓库根运行，PATH 中 rustup 位于 MacPorts 之前。

## 生产实现与回归

- Nginx 目录提供原版的 `Nginx-<完整版本>` 显示名。公共虚拟列表使用版本与 URL 标识行，点击名称复制同一行 tooltip 显示的命令，默认值为原 URL。宽窗口保留 59 点行高和 200/120/120 点列宽；窄窗口压缩列宽，将进度置于名称下方。滚出可见区的活动任务仍有取消入口。官网、Homebrew 及 MacPorts 来源流程分别验收。
- 安装发布前的验证和解包均不显示安装勾。实际可执行文件决定安装勾（Unix 的 sbin/nginx、Windows 的 nginx.exe）；本地受管收据另行决定卸载权限。已有可执行文件但无收据时展示安装勾和“未托管”，避免错误安装或误删。收据存在而文件丢失时仍提供确认卸载，让用户能清理残缺安装。未更改 Windows 归档解包后的新版目录布局。原版 Windows 归档内多一层版本目录，由原版判定逻辑处理。
- Nginx 下载后端按版本准入，目录返回同版本两个发行物时会报告身份歧义；支持独立 URL 身份的其他 provider 可分别对同版本的多个来源呈现进度并执行动作。Nginx 数值版本排序不截断展示文本，自定义 provider 的顺序由调用方控制。
- `nsh test tests/ui/StaticVersions.test.tsx --target macos` 通过。真实 AppKit 窗口挂载生产 VersionManager，测试 provider 提供已装、未装、长版本与同版两个来源。真实控件触发复制、校验进度、取消、重试与卸载，核对所选 URL、剪贴板、安装勾及第二来源的任务身份。验证取消和确认两个卸载选择。
- `nsh test tests/architecture/StaticController.test.tsx --target macos` 和 `nsh test tests/architecture/BusinessProviders.test.tsx --target macos` 通过。覆盖跨页所有权、迟到回调、取消恢复、发布成功但目录读取失败、不可变卸载目标与切换 provider 后的操作路由。
- `cargo test --locked -p flyenv-nginx receipt_without_the_platform_executable_is_only_removable` 通过。在临时目录调用生产 catalog_rows，验证缺收据、收据存在但缺文件、Unix 无执行位、完整可执行包、重复版本和四段排序。`python3 scripts/check-wire.py --write --self-test` 验证新增 managed 字段的生产 Serde 和 TS 契约，通过。Windows 与 Linux 分支未实机运行。
- `nsh check`、TypeScript 项目检查、`python3 scripts/check-architecture.py` 和 `--self-test` 通过。ohmyrust audit 报告 0 个错误、42 个警告；doctor 报告可选工具缺失。

## 正常入口与磁盘效果

2026-12-11，Darwin arm64，英文、浅色。执行 `python3 tests/ui/verify-static-release.py --screenshots-dir docs/v1/evidence/macos`，退出码 0。第一次在临时空数据根从 App.tsx 的 Nginx → Version → Static 页面安装 1.28.0 和 1.27.4。对两项分别核实 .flyenv-install.json 的版本与 SHA-256 字段，并直接运行各自的 sbin/nginx -v 取得匹配版本。第二次打开同一数据根，先取消卸载，再确认移除 1.28.0。检查该包目录已不存在，1.27.4 的可执行文件仍在。临时数据根在脚本结束时回收。

- [已安装两项的原生窗口](static-wide.png)实际像素 2400 × 1600，默认窗口 1200 × 800 点。源标签、库名、勾与卸载列均可见。
- [窄窗](static-narrow.png)实际像素 1720 × 1280，860 × 640 点。侧栏随窄窗折叠，两个包的操作仍可触及。
- 上述三项 AppKit 回归、Rust 目录回归、契约和架构门禁退出码均为 0。AppKit 输出系统字体样式和平台 token 的已知提示。

已在新的临时根再次运行上述脚本，退出码 0。这次从生产行复制 1.28.0 的发行 URL；下载期间实际取消，出现 Retry 后重试完成。通过两次真实导入、退出重开与确认卸载，核对磁盘上的文件与收据。网络使用本机已有的 HTTPS 代理。首段 AppKit 用时 23.2 秒，重开并卸载 8.9 秒。[参照尺寸截图](static-reference-size.png) 为 1024 × 630 点，导出 2048 × 1260 像素。用户原图高 1259 像素，实际系统缩放及截图方式未知。
