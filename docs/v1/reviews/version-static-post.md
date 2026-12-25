# Static 版本表独立后置审查

**静态表工作包通过（macOS arm64）**。对照原版 c39c72d、前置清单、公开工作树 diff、生产 Rust catalog 和 TSX StaticTable。我独立查看了生产窗口宽窄两张截图和夹具传输图，复跑了最新 AppKit 交互与 Rust 目录判定测试。

- **可见结构**。两个已安装的 Nginx 版本以软件名、链接图标、版本、勾和卸载动作呈现。宽窗保留无题进度列与 59 点行高；收窄后状态移入名称单元格，动作可见。表格虚拟化由 List 承担，实际进度按版本和可用 URL 匹配。表头官网与行内复制入口独立。参考图 1796914262 与生产图用相同两版已安装状态；另有 1024 × 630 点的复拍，参考原图的实际点数与 DPI 仍未证实。侧栏显隐不同。[参考尺寸复拍](../evidence/macos/static-reference-size.png) [宽窗](../evidence/macos/static-wide.png) · [窄窗](../evidence/macos/static-narrow.png)
- **后审修复**。初次实现以“有托管收据且有可执行文件”判定安装，导致原版安装迁移留下的有效可执行文件显示可安装。我向实施者反馈后复核了新分支：标准目录中完整可执行文件独立产生勾，缺少托管收据显示“未托管”并解释原因。仅有收据而程序损坏可卸载清理。macOS 的目录、收据及可执行文件类型和可执行权限均参与相应判定。
- **操作实证**。独立运行 `nsh test tests/ui/StaticVersions.test.tsx --target macos`，1 项通过。生产组件使用夹具验证实际剪贴板、长版本、100% 校验阶段、取消重试、卸载确认和同版本不同 URL 定位。独立运行 `cargo test --locked -p flyenv-nginx receipt_without_the_platform_executable_is_only_removable`，目录判定测试通过。另查验实施者在完整 App.tsx 入口的两轮 AppKit 日志、安装后的两个二进制与收据核对、重启及保留另一份安装的检查。Nginx 后端拒绝同版本歧义目录，其他提供者复用表格时须提供可区分的任务标识。[生产验收](../evidence/macos/static-table.md)
- **边界**。上述实测覆盖静态版本表及 Nginx 正常入口。其他包源、全壳层、系统主题和其余平台依相应工作包验收。完整 UI 基线尚需与原版在同一逻辑尺寸、主题和模块显隐下复拍。

记录关联：行为 `version.static-table`，独立 reviewer `visual`。结论限于本文实际核对的范围。

## Nginx 直接消费增量 · macOS arm64

post-nginx-independent 复核 version.static-table。对照 c39c72df 的 static/index.vue、setup.ts 和 def1b833 后的实际变动。新标记仅流向 CatalogOperations 和 MacPorts 行，VersionManager/Index.tsx 仍向 StaticTable 单独传入 provider.static。StaticController 没有改用 MacPorts 的安装结果、命令或路径。保留前述 visual 原有结论。

- version.static-table.forward。核对[直接消费证据](../evidence/macos/module.nginx/static-consumer.md)、static7 和主记录的完整命令，使用 1fd389ca 的稳定行 ID，保留复制发行 URL、另一行禁用、取消和等待 Retry 的断言。三段通过。复看宽窄图，1.28.0 在 1.27.4 之上，两个已安装勾和卸载动作均在对应行。此前按标签取消未见 Retry 的失败保留，不推断所有网络时序都可取消。
- version.static-table.reverse。核对 StaticVersions 实测索引与夹具对未托管、同版本异 URL、100% 未发布、取消重试的断言。static7 验证卸载取消、确认只移除选定目录、两版缓存字节与 inode 保留、重装后分别执行 -v。代码核查静态复制仅进入剪贴板。
- 独立增测使用 tests/ui/native_window.py 的 live_window 打开 App.tsx 1200×800，隔离根初始化后复制本机 1.28.0 到 nginx/packages/nginx-1.28.0/sbin/nginx，不创建收据。静态表显示 Installed 和 Unmanaged，切至 MacPorts 等待 change-port-nginx，再回静态表，仍无 package-1.28.0 操作，1.27.4 仍显示 Install。读回 1.28.0 字节未变、收据仍不存在。首次命中 MacPorts rustc 1.86 无法启动，按 README 将 rustup 置于 PATH 前后两段通过。

本次只签结 Nginx 的静态表直接消费，未签 MacPorts 安装卸载或全模块验收。

PARITY module.nginx version.static-table post-nginx-independent APPROVED ee54eab108bdb29d79bead5bdf815a921ac2772299f12c16c16c536be54da33d

## 32d035eb 的 Nginx 消费复核

原版按 app/nginx-V/sbin/nginx 是否存在标记安装。macOS 的静态表按普通文件判定，启动扫描另验执行位，卸载另验受管收据和身份。dfinalunit 验无执行位、缺程序及共享缓存，d-legacy 实窗显示 Unmanaged 且未写入收据，d-removal 超时保留文件。静态表自身未改，原视觉结论继续适用。

dfe2ec11 相对 f5464dd6 仅撤销 Nginx 的固定 Homebrew 操作栏注册。复核版本来源仍保留 Static，控制器、卸载确认、包目录与表格逻辑未动。正常和缺失 Homebrew 两张实窗图均保留 Static 页签，既有静态表实测沿用。

## 9b6fae8d · 原版静态安装复核

post-nginx-independent 核对 c39c72df 的 static/index.vue、StaticTable、Nginx provider 及[实窗记录](../evidence/macos/module.nginx/original-installations.md)。本轮取代上文 Unmanaged 预期。已安装行显示卸载，外部且无权删除的条目禁用操作。标准原版包允许经确认卸载，缺程序但有有效收据的清理入口仍在。mreal 两版已安装，mlegacy 在隔离目录核实取消和确认后的动作。mstatic 两例通过，含外部行禁用、复制、取消重试、进度及空列表与失败的区别。七份 StaticVersions 回执均与当前探针匹配。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
