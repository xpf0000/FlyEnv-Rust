# Ubuntu arm64 原生发行包预检

2026-12-12，从干净提交 `e89b50c6023f2013aca4704f4f1d4c73a2d70980` 的 Git 归档构建。预检通过了打包、解包、两次正常窗口启动、真实 Nginx 和关闭回收。V1 全量验收见发行清单。[候选验收](../../RELEASE-CHECKLIST.md)

| 配置 | 实际值 |
| --- | --- |
| 系统 | Ubuntu 24.04.5 LTS aarch64，Linux 6.15.10-200.fc42.aarch64，glibc 2.39 |
| 平台依赖 | GTK 4.14.5，WebKitGTK 6.0 2.52.6，Xvfb 1440×900×24，Openbox 和隔离 D-Bus 会话，应用窗口 1200×800 |
| 构建工具 | Rust 1.100.1，NSH 0.8.1 (`98b97b1`)，普通用户 UID 1000。NSH 官方 Linux arm64 归档 SHA-256 `abce29ca4316c14785978327860d378a9e44701bb3c91d1468073841166ba63e`。 |
| 窗口验收用的 NSH 归档 | 21,224,923 字节，SHA-256 `ec0828d7cfcc693731fc8cb42a221416c94e0aefbf1b30efb77ab86c5d905c2b` |
| 加入发行声明后保留的归档 | `dist/v1-preflight-linux-e89b50c/FlyEnv-Native-PoC-Linux-arm64.tar.gz`，21,401,302 字节，SHA-256 `ce404f03a012917010d8714f6e63cacc158471dff1e5205721c57061610ffda3` |

## 构建与解包

在符合 NSH v0.8.1 最低要求的 arm64 Linux 上，以普通用户执行。构建结束后同步文件，再校验和解包。[NSH Linux 打包与平台依赖](https://github.com/longbridge/nsh/blob/v0.8.1/website/docs/packaging.md#linux)

```sh
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
nsh check
nsh package --target linux -o /path/to/private/release
sync
gzip -t '/path/to/private/release/FlyEnv Native PoC.tar.gz'
sha256sum '/path/to/private/release/FlyEnv Native PoC.tar.gz'
tar -xzf '/path/to/private/release/FlyEnv Native PoC.tar.gz' -C /path/to/private/unpacked
```

`nsh check` 退出 0，冷运行 2 分 1 秒。三份锁文件的建前与建后 SHA-256 相同，分别为 `Cargo.lock`、`.nsh/rust/Cargo.lock` 和 `nsh.lock`。最终归档用同一配置和已下载的锁定依赖离线打包。构建器记录三个 `@font-face` 跳过警告。

首轮打包在 3 GiB 来宾内存触发 `nsh-base` OOM。保留源码和构建缓存，将测试来宾调整到 4.5 GiB，并为最终链接提供仅来宾可用的临时交换文件，完整使用 NSH 默认 `runner` 配置和 fat LTO。初次链接成功后宿主命令结束，来宾随之停止，重开后发现归档截断。保持来宾运行并重打包、同步后，来宾和宿主的 `gzip -t` 均通过，哈希相同。最终从该归档解包，`readelf` 确认 `FlyEnvNativePoC` 是 ELF64 AArch64。归档含 NSH 资源、字节码、应用配置、桌面入口和图标。

NSH 生成的归档未包含许可证目录。用同一份可执行文件和锁定 Linux 依赖图补入发行声明。

```sh
python3 scripts/archive-linux.py '/path/to/private/release/FlyEnv Native PoC.tar.gz' \
  --target aarch64-unknown-linux-gnu
gzip -t /path/to/private/release/FlyEnv-Native-PoC-Linux-arm64.tar.gz
```

补入后的归档通过 `gzip -t`。逐项对照原归档，129 个原条目的名称、类型、权限、UID/GID、修改时间和文件字节均相同，仅增加 `Licenses/`。其中包含与原版固定提交一致的 FlyEnv 文本、404 项 Rust 依赖索引和共 705 个文件。应用进程操作发生在补入前的解包副本上。

## 原生窗口与真实 Nginx

用 Ubuntu 签名包索引获得 `nginx` arm64 `1.24.0-2ubuntu7.21`，解包至私有目录并将其二进制目录加到应用的 PATH。启动解包后的 `FlyEnvNativePoC`，指定“应用数据根”和“旧数据根”两个新的私有目录。Xvfb 内用 X11 真实点击和键盘操作。另一个进程独立发 HTTP 和核对进程、日志与文件字节。

| 操作 | 实际结果 |
| --- | --- |
| 空根首启 | 窗口 PID 138 显示八组首启预设，使用默认 PHP 组点击 Apply and start。偏好写入，Nginx Service 发现 1.24.0 的精确安装。 [首启](desktop-e89b50c/onboarding.png) · [发现结果](desktop-e89b50c/service-ready.png) |
| 服务、HTTP 及日志 | 点击单条版本的 Run，Nginx master PID 223。`GET /flyenv-linux-package-proof` 返回 HTTP 200 与 `FlyEnv Native PoC`。实际访问日志和 Log 页面显示同一 URI 与状态。 [访问日志](desktop-e89b50c/access-log.png) |
| 修改配置 | 在 Configuration 的常用设置把 `keepalive_timeout` 从 60 改为 137 并保存。磁盘文件与只替换该指令的预期文件逐字节一致。受管 Nginx 换到 PID 275，`GET /flyenv-linux-after-config` 返回 HTTP 200。 |
| 取消与确认退出 | 先取消退出并核对 PID 275 保持、HTTP 仍为 200，再确认退出。应用退出码 0，PID 138、PID 275 和回环 18088 均释放。 [退出窗口](desktop-e89b50c/exit-dialog.png) |
| 重开 | 同一资料目录重开得到 PID 334，首启完成状态和常用配置模式恢复，已保存的 137 同时显示在真实窗口和配置文件。重开时端口未启动，第二次正常退出为 0。 [重开配置](desktop-e89b50c/config-reopened.png) |

范围为 Ubuntu arm64 的英语浅色真实 GTK 窗口、Nginx 基础路径和归档预检。Linux 桌面安装器、系统托盘、文件管理器、窗口性能与完整模块矩阵仍待验。独立视觉审查和 Windows 继续按迁移清单跟踪。Linux Rust 工作区及双版 Redis 有单独实测。[后端证据](arm64-workspace.md)

2026-12-12，用户确认 V1 仅覆盖 macOS，清理上表 Linux 本地归档及校验副本，保留历史实测证据。[本次任务边界](../../GOAL.md)
