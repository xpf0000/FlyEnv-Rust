# macOS arm64 旧版站点登记导入

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。运行以下命令前将 rustup 的 bin 目录放在 PATH 前，使用 stable 工具链。

```sh
python3 -B tests/parity/legacy-sites/run.py --original ../FlyEnv
cargo test --locked -p flyenv-hosts --lib
python3 scripts/check-wire.py --write --self-test
nsh check
python3 scripts/check-architecture.py
```

- 固定原版 fork 写入编码文件并生成等价明文副本。Rust 生产路由分别通过预览、取消、确认、重复预览及来源字节比较。两类 ID、Unicode 管理备注和原始 Cron 元数据保留，目录缺失的记录标记待复核。
- `cargo test --locked -p flyenv-hosts --lib` 在 stable macOS arm64 通过 31 项测试。包含预览和取消未创建目标、目标修订冲突、格式化结果超限拒写，以及自定义 rewrite 保留在登记中并标记待审核。
- 生产桥接夹具通过。`check-wire.py --write --self-test` 匹配 81 个 DTO／枚举与 537 个模块方法，附属隔离 wire 测试通过。`check-migration.py --self-test` 通过。
- 本次站点导入实测时，`check-architecture.py` 被主线已有的 `src/app/Onboarding/Index.tsx` 到 `src/modules/Setup/LegacyPreferences` 导入阻断。`nsh check` 已在前一轮 TSX 验证通过，本轮只改了 Rust 站点导入逻辑，没有重复运行。该目录边界后来已修复，并在[应用偏好导入](legacy-preferences/README.md)记录复跑。
- UI 验收脚本 `tests/ui/verify-legacy-site-import.py --original ../FlyEnv --screenshots-dir /tmp/flyenv-site-import-ui-20261219` 已从原版生成隔离备份，并通过侧栏导航及站点页入口检查。截图与完整日志留在 `/tmp/flyenv-site-import-ui-20261219/legacy-site-import-entry.png` 和 `full-run.log`。AppKit 文件面板助手在激活检查时读到前台 `com.apple.loginwindow` 并退出 18，故选择、预览、取消、确认和重开均未执行，也不计为通过。下一轮需在可交互的已解锁 macOS 桌面会话重跑该脚本。
- 正在运行的服务与 Apache、Nginx、rewrite 配置旁车恢复仍待验。当前不支持的 rewrite 会保留并进入待审核状态，不宣称其规则已生效。
