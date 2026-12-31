# Linux arm64 旧版 etcd 成员与 Temporal 面板

2026-12-31。Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加服务治理工作区，原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。本轮补验 [etcd.server-lifecycle 和 TM6](../macos/service-governance/legacy.md)。正式窗口、安装和卸载另见 [GTK 记录](service-governance.md)。

## 环境与复现

macOS arm64 上用 vfkit 启动 Debian 13，内核 `6.12.117+deb13-cloud-arm64`，2 个虚拟 CPU，2560 MiB 内存。来宾只启用回环，不挂载宿主目录。全新内存文件系统里以 UID 1000 使用默认桌面根 `/home/fly/.config/FlyEnv`，没有自定义运行根或隔离资料变量。

准备 [通用来宾的 PACKAGES](../../../../tests/parity/verify-governance-linux.py) 对应的 arm64 或 all 软件包，按包名保存为 `$DEBS/<包名>.deb`。内核 deb 单独传入。构建使用 GNU 目标及对应的链接器和 OpenSSL 开发文件。把 Cargo 输出的三个测试可执行文件按下表的测试名放入同一目录 `$BIN`，去掉文件名末尾的构建摘要。

```sh
cargo test --offline --locked --target aarch64-unknown-linux-gnu -p flyenv-etcd --lib --test legacy_linux --no-run
cargo test --offline --locked --target aarch64-unknown-linux-gnu -p flyenv-temporal --test legacy_panel_linux --no-run
python3 -B tests/parity/verify-governance-legacy-linux.py --vfkit "$VFKIT" --packages "$DEBS" --kernel-deb "$KERNEL" --binaries "$BIN" --dist "$DIST"
```

| 测试名 | 本轮执行的条件 |
| --- | --- |
| `flyenv_etcd` | 旧成员识别、登记、存储完整性反例及两个版本的只读预检 |
| [legacy_linux](../../../../crates/modules/etcd/tests/legacy_linux.rs) | 实例扫描、WAL 加锁、启动、真实 KV 读取、停止、日志清空后重建模块 |
| [legacy_panel_linux](../../../../crates/modules/temporal/tests/legacy_panel_linux.rs) | 启动原版 Server、隐式 CLI 创建命名空间、两次调用 openPanel、服务回收 |

[来宾脚本](../../../../tests/parity/verify-governance-legacy-linux.py)按官方发布页提供的 SHA-256 校验 `$DIST` 中的五个文件。仅将指定的程序文件带入来宾。

| 官方归档 | SHA-256 |
| --- | --- |
| [etcd-v3.7.1-linux-arm64.tar.gz](https://github.com/etcd-io/etcd/releases/tag/v3.7.1) | `d7e25e08f694b6ed7792fc7b7a891fe2c3f3d3dccfe2f3bfdb1547b0eb75b6da` |
| [etcd-v3.6.14-linux-arm64.tar.gz](https://github.com/etcd-io/etcd/releases/tag/v3.6.14) | `fa1b80565ee6fc2df1ae6f57a508b221f3ecc7d591c317c581cd8281b0842b3e` |
| [temporal_1.31.2_linux_arm64.tar.gz](https://github.com/temporalio/temporal/releases/tag/v1.31.2) | `662a79276ce97fac71637a76727278b28849078caa4dda25f3b7ba0567109e8b` |
| [temporal_cli_1.8.1_linux_arm64.tar.gz](https://github.com/temporalio/cli/releases/tag/v1.8.1) | `f622eba969aa58fdbe8a7b58feba7578b3fc935305079eb071d34bac12ffa5bb` |
| [ui-server_2.52.1_linux_arm64.tar.gz](https://github.com/temporalio/ui-server/releases/tag/v2.52.1) | `78a3541ced4575b1de74c3cc7d16bd7383449dd46f4240e08c612c28deb2c8c7` |

## 系统结果

- 来宾最小包集合最初缺少 libzstd，补库后又因缺少 lsof 无法核对监听归属。复用已有服务治理来宾的完整包集合后通过。宿主与产品的启动判据保持不变。
- 每个版本均由原程序在安装目录运行，使用原版默认成员名、标准输出和错误日志。etcdctl 在存储中写入 `/governance/reopen`，随后正常停服。5 个补充单测、1 个双版本只读预检通过。用 `flock --fcntl` 单独占用对应 WAL 时，两版均返回 `inUse` 且未写回执。
- 释放锁后 3.7.1 的两次 PID 为 214、238，3.6.14 为 269、293。首次启动生成回执，停止后清空启动输出再创建模块。共四次读回 `retained`，默认成员、数据库与 WAL 目录的 inode 一直未变。
- Temporal Server 1.31.2 的 PID 为 329。CLI 1.8.1 建立 default 命名空间后，连续两次调用正式 `openPanel` 均返回 `http://127.0.0.1:8233/`，UI 2.52.1 的 PID 均为 371。两轮都核对了进程的实际程序路径，首页与 `/api/v1/namespaces/default/workflows` 均为 HTTP 200。停止后面板 PID 记录消失，ui-server 的 inode 和版本文件内容保持不变。
- 来宾以 `GOVERNANCE_GUEST_DONE rc=0` 结束。这里验证 Linux 模块和 HTTP 响应。浏览器实际渲染与缺包 403 的中文、英文交互见 [macOS 回归](../macos/service-governance/legacy.md)。Windows 的交叉编译结果不代表系统实测。
