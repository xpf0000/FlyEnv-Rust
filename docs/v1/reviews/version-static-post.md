# Static 版本表独立后置审查

**静态表工作包通过（macOS arm64）**。对照原版 c39c72d、前置清单、公开工作树 diff、生产 Rust catalog 和 TSX StaticTable。我独立查看了生产窗口宽窄两张截图和夹具传输图，复跑了最新 AppKit 交互与 Rust 目录判定测试。

- **可见结构**。两个已安装的 Nginx 版本以软件名、链接图标、版本、勾和卸载动作呈现。宽窗保留无题进度列与 59 点行高；收窄后状态移入名称单元格，动作可见。表格虚拟化由 List 承担，实际进度按版本和可用 URL 匹配。表头官网与行内复制入口独立。参考图 1796914262 与生产图用相同两版已安装状态；另有 1024 × 630 点的复拍，参考原图的实际点数与 DPI 仍未证实。侧栏显隐不同。[参考尺寸复拍](../evidence/macos/static-reference-size.png) [宽窗](../evidence/macos/static-wide.png) · [窄窗](../evidence/macos/static-narrow.png)
- **后审修复**。初次实现以“有托管收据且有可执行文件”判定安装，导致原版安装迁移留下的有效可执行文件显示可安装。我向实施者反馈后复核了新分支：标准目录中完整可执行文件独立产生勾，缺少托管收据显示“未托管”并解释原因。仅有收据而程序损坏可卸载清理。macOS 的目录、收据及可执行文件类型和可执行权限均参与相应判定。
- **操作实证**。独立运行 `nsh test tests/ui/StaticVersions.test.tsx --target macos`，1 项通过。生产组件使用夹具验证实际剪贴板、长版本、100% 校验阶段、取消重试、卸载确认和同版本不同 URL 定位。独立运行 `cargo test --locked -p flyenv-nginx receipt_without_the_platform_executable_is_only_removable`，目录判定测试通过。另查验实施者在完整 App.tsx 入口的两轮 AppKit 日志、安装后的两个二进制与收据核对、重启及保留另一份安装的检查。Nginx 后端拒绝同版本歧义目录，其他提供者复用表格时须提供可区分的任务标识。[生产验收](../evidence/macos/static-table.md)
- **边界**。上述实测覆盖静态版本表及 Nginx 正常入口。其他包源、全壳层、系统主题和其余平台依相应工作包验收。完整 UI 基线尚需与原版在同一逻辑尺寸、主题和模块显隐下复拍。

记录关联：行为 `version.static-table`，独立 reviewer `visual`。结论限于本文实际核对的范围。
