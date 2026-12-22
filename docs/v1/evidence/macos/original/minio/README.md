# MinIO 原版组件复拍

macOS arm64，英文浅色，2×。原版固定于 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在 FlyEnv-Rust 根目录执行

```sh
python3 tests/parity/verify-original-renderer.py --views minio \
  --minio-binaries "$HOME"/Library/PhpWebStudy/app/minio-*/minio \
  --screenshots-dir docs/v1/evidence/macos/original/minio
```

原版 Minio/Index.vue 通过共享 service-renderer 加载，使用 ElContainer、留空的 ElAside、原样式和 ElConfigProvider 英文语言包。Electron 隐藏离屏窗口仅允许读取临时文件，阻断外网。按四个原版标签切换，DOM 实测值见 [minio-renderer.log](minio-renderer.log)。坐标及宽高以逻辑点计。

| 窗口 | 右侧卡片 x,y,w,h | 常用设置首卡 x,y,w,h | 每行列数 |
| --- | --- | --- | --- |
| 800 × 800 | 59,78,719,702 | 84,153,326.5,135 | 2 |
| 1200 × 800 | 294,78,884,702 | 319,153,267.33,135 | 3 |
| 1500 × 800 | 294,78,1184,702 | 319,153,271.5,135 | 4 |

- `original-minio-service.png` 在 1200 的运行态复拍。两个本机程序的真实 --version 输出标识 2026-06-18 和 2026-04-17，后者选中。安装路径、目录和运行状态由夹具提供。校验 HTTP 点击目标为回环 62826，停机后按钮隐藏。
- 其余各图均为停止态，文件名末尾为窗口宽度。`versions` 使用原版 Static 表和两条固定已安装记录，按本机包目录号 20260618000000.0.0 和 20260417000000.0.0 展示，表头及行高 59。校验来源为 Static、Homebrew。
- `raw` 展示回环 9000、9001，MINIO_BROWSER=on，两个 root 值均为字面占位符 `<stored-credential>`。`common` 和 `common-end` 展示 29 项展开后的顶部和滚动末端。检查五项勾选、两个地址和两个占位值。首轮切换宽度后等待原文超时，确认原版保留常用模式。复测在 800 和 1500 重新进入后断言常用模式，再点击原文和常用两个按钮。配置和日志底栏均在 y710，高 69。
- `logs` 为选中版本已存在的空 start-error 文件。检查 Monaco 空值及三个底栏按钮可用。

本组覆盖内容区，未覆盖真实侧栏、导航与托盘、深色中文、Homebrew 内容、在线获取、安装卸载、真实打开浏览器、配置写回、进程及日志追加和清空。未读取用户配置或日志。夹具提供的已安装与运行状态只用于视觉对照。
