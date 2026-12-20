# SystemEnv 验收 · 2026-12-20

macOS 15.0.1 arm64，NSH 0.8.1 (98b97b1)，Rust 1.100.1，真实 AppKit 开发宿主 App.tsx。原版、起点和冻结 SHA 见 [NOW](../../modules/system-env.md)。d6055966 文件层，41234cba 界面，a90e6447 调整 Esc、保存提示及补测。测试期间拒绝 rebuild、reloading、build 2。未做发行包、其他平台或 L3。实测沿用入场未提交的共享界面，Module.tsx 与 lang.ts 工作树 blob 分别为 866fa30825b6fa8ba43dc12de5f770ecc068f13a 和 69509bec4918166f433b390e3fbc462be9b4cf69。未单独验证剥离用户改动后的外框。

## 真实入口

从仓库根设置 `export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=1.100.1`。按需运行 `python3 -B tests/ui/verify-system-env.py <case>`。以下各例独立退出 0，临时 HOME /tmp/flyenv-system-env-proof 独占创建，独立数据根，真实 nav-tools。只在该用户目录写测试配置。每例对比 /etc/paths 的字节、inode、mtime。测试截图使用本机标准六行路径，重拍对外分享前检查本机路径。

| case | 断言与实际结果 |
|---|---|
| wide、narrow | ENV01.1、02.1、03.1、04.1、06.1。侧栏和搜索卡片、标题无星、存在的三行、编辑与取消、只读提示、禁按钮与 Cmd+S。第二行编辑按钮 x=1073.5/668，y=233，24×24。|
| favorite | ENV01.2。目录收藏后从收藏分组重开。|
| scroll、finder | ENV03.2–3。九项在 900×600 滚到底打开 /etc/profile。点击路径后 Finder AX 在专用目录名窗口选中 .zshrc，未打开编辑器。|
| find、ime | ENV04.2–3。Cmd+F 实际替换 SAMPLE，编辑后 Esc 重开读回原文。NSH 模拟组合输入并取消，确认框 Esc 保留编辑器。未测第三方输入法。|
| save | ENV05.1–2。Cmd+S 取消磁盘不变，按钮确认写入中文，连续保存，重开读回。|
| conflict | ENV04.4、05.3。外部改写保留 external 和界面草稿，[冲突提示](app-1200-conflict.png)，重开读外部内容，删除后编辑提示且不重建。|

[原版复拍](original/README.md)与新版同尺寸、语言、主题、数据。原版行宽 85%，高 62，间隔 12，抽屉全高 75% 宽，导航高 55。NSH 编辑器按剩余高度布局，避免原版只读溢出。提示留在抽屉内，确认框原生控件间距和图标略异。

| 同状态 | 1200×800 en light | 800×800 zh dark |
|---|---|---|
| list | [原版](original/original-tools-system-env-1200-en-light-list.png) · [新版](app-1200-list.png) | [原版](original/original-tools-system-env-800-zh-dark-list.png) · [新版](app-800-list.png) |
| edit | [原版](original/original-tools-system-env-1200-en-light-edit.png) · [新版](app-1200-edit.png) | [原版](original/original-tools-system-env-800-zh-dark-edit.png) · [新版](app-800-edit.png) |
| confirm | [原版](original/original-tools-system-env-1200-en-light-confirm.png) · [新版](app-1200-confirm.png) | [原版](original/original-tools-system-env-800-zh-dark-confirm.png) · [新版](app-800-confirm.png) |
| readonly | [原版](original/original-tools-system-env-1200-en-light-readonly.png) · [新版](app-1200-readonly.png) | [原版](original/original-tools-system-env-800-zh-dark-readonly.png) · [新版](app-800-readonly.png) |

## L1 与 L2

- ENV02.2、06.2。运行 `cargo test --locked -p flyenv-tools --lib system_env` 4/4，后加 `actual_system_paths_are_read_only` 同包单独 1/1。真实临时文件顺序、未知路径、链接、替换、删除、无效编码、BOM/CRLF、权限位、空文本、相邻文件保真。系统写拒绝用只读 fixture，真实系统路径只读单测无写入。复用 core 的 8 MiB 限制、格式保留和身份/版本检查，拒绝链接及特殊文件，原子替换不承诺保留扩展属性或 ACL。
- `cargo test --locked -p flyenv-core --lib rechecks_the_selection_under_the_edit_lock_before_publishing` 1/1。command_env 仅公开共用锁的同步入口。现有 PATH 消费者无改动。Tools 新增四个私有操作，`python3 scripts/check-wire.py --write --self-test` 通过 81 个类型和 566 个方法，隔离 HOME 子进程走真实 list/read/save，非法路径及旧保存字段拒绝，正向 reveal 序列化为 fixture。
- `python3 scripts/check-architecture.py`、单独加 `--runtime`、`--self-test`，`nsh check`，`rustfmt +stable --edition 2024 --check crates/modules/tools/src/system_env.rs`，core 的 `cargo clippy --locked -p flyenv-core --lib --no-deps -- -D warnings`，ohmyrust doctor、deps 均退出 0。
- 既存限制。ohmyrust audit --cwd "$PWD" --json 退出 2，前后均 388 errors，按文件/规则/消息计数无新增。严格 Clippy 对 flyenv-tools --all-targets 退出 101，json_converter.rs 和 converters.rs 六项既有问题。额外 `nsh test tests/architecture/Registry.test.tsx --target macos` 退出 1，RegistryProbe.tsx 独立假模块的 web group order 失败，未导入 Tools，相关 navigation 和 AppModules 未改。不修改这些无关目标。

## 失效与复测

初次 nsh check 选中 1.86，切到 1.100.1 后通过，该工具链无 rustfmt，使用已装 stable。ENV01.1 首次 wide 截图写入仓库触发热重载，改为退出后复制，冻结重测通过。ENV04.2 初测编辑器截获 Esc，a90e6447 修正并补实际替换和 ime。ENV05 成功提示增加草稿比对，仅复测 save；等待中继续输入由代码复核。ENV03.3 首测 AXDocument 不可用，单独 open -R 对照确认 nil，改为目录标题和选中项重测通过。以上修订不影响布局、其他文件操作和原版截图。仅上述最终结果有效。
