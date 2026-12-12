# macOS arm64 设置提交与恢复预检 a9130f5

2026-12-12 从提交 `a9130f5d62bd0d420507b44e50baf6ea82360254` 对应的干净 Git 树 `fbbad0143172f07c4301d0519879a64ef7dd78ea` 构建，使用 macOS 15.0.1 arm64、NSH 0.8.1 和 Rust 1.100.1。`nsh check`、App.tsx 及 macOS arm64 发行构建通过。三个锁文件与输入逐字节一致，资源构建继续报告三个 `@font-face` 警告。

| 产物 | 实测 |
| --- | --- |
| ZIP | `dist/v1-preflight-macos-a9130f5/FlyEnv-Native-PoC-macOS-arm64.zip`，21,739,695 字节，SHA-256 `f4a8c00712f1896c9929996506655c57c97b4252f54b9c42e0cab6d2c8001052`，全部 CRC 通过，附 621 个许可证文件。 |
| 应用 | `com.flyenv.native.poc`，0.1.0 build 1。arm64 Mach-O 44,327,328 字节，SHA-256 `e757aaaab053460d359e29d37e4ee710ca1d0a68a1bd2df34a2791abf990edfc`。解包后的本地 ad hoc 签名通过 `codesign --verify --deep --strict`。 |

从这一 ZIP 解包，正常窗口 `verify-packaged-onboarding.py` 带两项拒写与冷启动恢复检查退出 0。

- 英文设置保存处被同名目录阻塞时，真实设置窗口报告失败并保持英文，旧设置副本逐字节不变。恢复文件后重试，深色、绿色及简体中文写入并在正常退出后重开。
- 启动时设置 JSON 损坏，改强调色报告读取错误并保留原始坏字节。恢复私有的中文、深色和 Classic 托盘设置后，再改强调色，仅这一字段改变。原生设置页和退出使用中文，重开后四项与磁盘一致。
- 同包通过首启多选、写锁拒绝与重试、损坏显隐文件恢复、自定义入口与重开，以及按原版 macOS 清单核对 71 个全选键。

```sh
nsh check
nsh package --target macos --arch arm64 -o "$package_dir"
python3 scripts/archive-macos.py --dist "$package_dir"
python3 tests/ui/verify-packaged-onboarding.py --app "$app" \
  --check-language-write-rejection --check-appearance-load-recovery
node --experimental-transform-types tests/architecture/scheduling.mjs
cargo test --release --locked -p flyenv-application --test wire
```

确定性脚本复核语言失败后仍能保存其他设置、语言成功后合并托盘操作，以及取消的启动读取和冷启动恢复。源码隔离树的 release wire 测试 1/1 通过，架构与迁移清单负例检查通过。用 `ohmyrust audit` 对干净 `ce8e116`、`a9130f5` 复跑，两者均为 89 个错误、23 个警告，退出 2，112 条规范化发现逐项相同。

旧包 `9fcd5da` 的写入拒绝会先切换界面语言；启动时读到坏设置后更改强调色会覆盖坏文件，先恢复设置时也会将原中文、深色写回英文、系统主题。独立复核在同一签名包验证两个冷读恢复分支，并在一个真实进程中确认拒写后设置和 Modern 托盘继续使用英文，重试成功后 Modern 和 Classic 原生托盘均使用中文。原版完整语言目录及自定义语言包仍单独追踪。[旧包记录](packaged-onboarding-9fcd5da.md) · [原版与独立前审](../../reviews/settings-language-pre.md) · [独立包内后审](../../reviews/appearance-commit-post.md)
