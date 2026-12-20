# Capturer · macOS 15.0.1 arm64

原版 c39c72df，Rust 自 2a50faab 开始。开发机 PATH 前置 $HOME/.cargo/bin，CARGO_TARGET_DIR=$PWD/target。业务 d0a1d70e 和试用确认修复 7a63fb10。临时 FLYENV_POC_HOME。设置 UI 复用工作树已有工具箱和主题改动，未纳入本次提交。以下验证只针对本工具。

- C1.a 原版 python3 tests/parity/original-renderer/capturer-probe.py --screenshots-dir /tmp/cap-orig，修正测试适配器转义后退出 0。原 Vue 选区替换与光标位置。C1.b nsh test tests/ui/Capturer.test.tsx --target macos 1/1 通过，注入 API，清空、取消/选择、保存、两启动、连续插入。首次失败因 focus 折叠选择，改为先记范围，插入前恢复。C1.c python3 -B tests/ui/verify-tools-capturer.py light dark 两段各通过，真实 App.tsx 导航、收藏、重启、默认命名。原版仅保留工具页上下文。对照 original-tools-capturer-{1200,800}.png 与 rust-{1200,800}.png，英文浅色/中文深色，窄窗新版星已选。卡片和表单布局、操作行位置与圆角相符，系统字体字重、提示透明度、按钮文字宽度、文件夹底色略异，外侧实际导航与隔离原版样本不同。
- C3.a / C7.a cargo test --locked -p flyenv-tools capturer，许可边界与规则通过。C2.a 首次持久化测试 /var 临时路径触发 outsideRoot，夹具取 canonicalize 后 cargo test --locked -p flyenv-tools roundtrip_and_failure 1/1，通过重开、冲突、路径和坏 JSON 保留。首次编译使用 MacPorts 1.86，切回项目 1.100.1。
- C5.a / C6.a clang -fobjc-arc -Wall -Wextra -Werror -framework AppKit -framework QuartzCore -framework CoreGraphics tests/ui/capturer-editor.m -o /tmp/capturer-editor && /tmp/capturer-editor 退出 0，修正测试夹具 tag 名冲突。内存 2× 方向和像素、八柄反转、移动、七类标注、双模式、双向标签、逐步撤销复原、两出口及取消。未验证真实输入法。
- 工程检查 python3 scripts/check-wire.py --write --self-test 首次缺 cc 锁更新，补两份锁后通过 81 DTO、556 方法。python3 scripts/check-architecture.py 通过。ohmyrust doctor/deps 0，audit 2，本目标三条 raw bool 建议，分别为许可、语言和替换标识。cargo clippy --locked -p flyenv-tools --all-targets -- -D warnings 修正本工具嵌套 if 后，仅 converters.rs 与 json_converter.rs 六处原有诊断，退出 101。无全工作区测试。

## 实机与补验

驱动为 4c09c267 中 tests/ui/verify-tools-capturer.py，命令前缀 python3 -B tests/ui/verify-tools-capturer.py。按位置参数分段，依赖前序状态时使用同一临时根。驱动备份还原剪贴板，测试 PNG 仅在私有目录临时存在。截图权限、辅助功能在本机可用，无授权设置改动。运行中未热替换代码。开发宿主 target/debug/nsh-app-flyenv-native-macos-host 的 SHA-256 如下。

| 生产版本 / 宿主 | 断言与实际结果 |
| --- | --- |
| d0a1d70e / 1ee40c3e332b6d9421c7f34fe0c30132deaa1f04841c4a0204fea9621b6e98ab | C1.c light dark 各步骤成功。随后 start 失败。首次在模态框之后才安排回车，手动驱动后仍为 0，再用并发确认和读取 UI 诊断。原生比较值装箱为数字，Rust 未收到 true。 |
| 7a63fb10 / f44e8092e368d9e9c2af04e8de9abfb9c1c8c56f62021d8667fa3176bc9edaa5 | start as hide record restart 退出 0。C3.b 显式布尔修复后确认开始试用，时间 1797743362，重启不变。C4.a PID 98310 主屏 1920×1080 @2x，层级 1000，拖选 540×340、工具栏矩形、完成。C7.b 保存 1.png 共 118116 字节，宽 1080，剪贴板 PNG 逐字节相等。C4.b PID 98994 隐藏后主窗不在可见窗列表，Esc 退出。C2.b PID 99594 重启未进工具页，Shift+Control+Alt+S 唤起，Esc 后无面板。旧 as 未证明剪贴板新写，已被下行替换。 |
| 3fac6357 / 70581ccdcb3d7c0a62efc893e809e568837782bcf9f5e37f699553a2e1104864 | window as record clear folder expired 退出 0。单独启动最初因私有夹具未标记 initialized 被目录保护拒绝，补测试标记后复测。C5.b PID 900 单击真实主窗得到 2400×1600，剪贴板一致。C7.c PID 1171 先清剪贴板，再从工具栏打开系统另存面板，AX 确认取消，剪贴板新 PNG，无新增文件。C2.c PID 1464/1729 复测末键更改，录入、保存、重开清除，热键不再唤起。C1.d PID 2008 系统目录精确选中，第二次取消值不变。C3.c PID 2411 过期时间 1，两入口点击均无面板。C7.d 独立 export 退出 0，PID 2736 原生 Save 面板确认私有目标目录，默认秒名 PNG 和剪贴板一致。 |

3fac6357 只影响快捷键录制收尾、锁态复验和取窗失败，沿用已通过的矩形路径、隐藏、重启与布局。4c09c267 只加测试及实拍。C1.b 在保存等待末键后重测 1/1。C3.d cargo test --locked -p flyenv-tools license_changes_are_observed_without_resetting_trial 1/1，注入 false→true→false，保留试用时钟。未申请真实许可证，未验证付费激活、系统拒绝录屏、签名发行应用或非 macOS 平台。未做自动导入 Electron localForage 或改写旧库，保持独立数据根。

C2.d / C4.c / C5.c 原生夹具修正非空事件参数后退出 0，覆盖轮询后停止仍返回末键、无效绑定不破坏旧键、清除重试、关闭后迟到结果无效、窗口取图失败禁止以桌面代替及重新框选。C6.b 同状态 800×600 @2x 浅色合成底图、520×300 选区、矩形选中和二层栏，原版真实 Vue、新版 AppKit 离屏，见 original-overlay.png 和 rust-overlay.png。两者主栏宽 390，按钮顺序和主栏位置一致，系统图标和色泽、尺寸标签宽度、二级栏指示箭头有差异。命令如下。

```sh
clang -fobjc-arc -Werror -Wno-deprecated-declarations -framework AppKit -framework CoreGraphics -framework ScreenCaptureKit -framework QuartzCore -framework Carbon tests/ui/capturer-failure.m -o /tmp/capfailure && /tmp/capfailure
python3 tests/parity/original-renderer/capturer-overlay.py --screenshots-dir /tmp/cap-overlay
clang -fobjc-arc -Wall -Wextra -Werror -framework AppKit -framework QuartzCore -framework CoreGraphics tests/ui/capturer-overlay.m -o /tmp/flyoverlay && /tmp/flyoverlay /tmp/overlay.png
```

nsh check、../FlyEnv/node_modules/.bin/tsc -p tsconfig.json、rustfmt --check --edition 2024 对新增 Rust 文件及架构 --self-test 通过。L2 复用 ImageCompress 许可闭包，桥接样本同时走原压缩设置、批量、预览、导出和 Tools 收藏。交互实测涉及悬停、点击、焦点、快捷键、拖动及系统弹窗，原生即时反馈，未单独量化按压动效或测试语音辅助。

## C6 纯色遮罩增量

2026-12-20，起点 940ab0b8，macOS 15.0.1 arm64。用户指定替换像素化，旧 C6.a/b 中关于像素化的预期失效。原图标来自 c39c72df 的 src/render/svg/masaike.svg，AppKit 按同一路径坐标绘制。对照 [原版框选](original-overlay-mask.png)、[新版框选](rust-mask-preview.png)、[松手填充](rust-mask-filled.png)。

- C6.a 运行本页前述 capturer-editor.m 命令，原先零高度仍建标注的断言失败。改为松手时提交有效交集，修正测试取样从屏幕坐标到选区内 2× 坐标后通过。覆盖反向拖动、越界、重叠覆盖和撤销、手绘纯色、原七工具回归。
- C6.b 运行 python3 tests/parity/original-renderer/capturer-overlay.py --mask --screenshots-dir /tmp/cap-mask-original，原版隔离 Vue 通过。用上文 clang 编译的 /tmp/flyoverlay /tmp/previewmask.png /tmp/donemask.png 验证 16 点模板图标、六个色键、框内保留原图、松手后填充，退出 0。
- python3 -B tests/ui/verify-tools-capturer.py mask 退出 0。宿主 SHA-256 2e5f97961f0407e403fb00683e79f0e2313a6e05d5e05e163ce3ad3d43c961e2，PID 20656。工具箱真实截图，选择第五个工具和绿色，逆向拖动完成。1080×680 PNG 中 520×320 遮罩的全部样本均为不透明 RGB(103,194,58)，剪贴板与文件一致。未保存真实桌面到仓库。
- 失败处置：双实例两次在编辑器前取屏失败，第二次 AX 确认 Failed to capture screenshot。独立 ScreenCaptureKit 探针可取屏，关闭旧调试实例后单实例成功，未确定双实例根因。最初检测将无标记 PNG 经 Generic RGB 转换成 sRGB 引入色差，增加采样诊断后直接验证全部原始通道，未放宽色差容限。
