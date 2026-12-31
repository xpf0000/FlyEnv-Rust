# 服务治理 · Linux arm64

2026-12-31。Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加工作区。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围见 [GP01–GP21](../../reviews/governance-platform-pre.md)。本页仅覆盖实际执行的场景。

## 正式入口

macOS 上以 Apple Virtualization 和 vfkit 启动全新 Debian 来宾，内核 `6.12.117+deb13-cloud-arm64`。没有宿主磁盘挂载、外网网卡或用户服务，只有回环。每行重建一次内存文件系统。GTK4 在 Xvfb 1200×800 上以普通用户 1000 运行，GDK_SCALE=1。测试脚本用 xdotool 操作可见窗口并验证焦点。英文为浅色，中文为深色。启动时取消无关的 hosts 提权提示，日志会记录缺少帮助程序。

测试预置对应版本的原版程序文件、模块初始标记、偏好和离线版本列表。进入服务、配置、版本，验证实际生成非空配置。服务由侧栏开关启动。两份 PID、`/proc/<pid>/exe`、lsof 监听者必须一致。带网页的四项由真实 GTK 发送两次请求给来宾临时 HTTP 默认应用。该应用只接受精确的回环 URL，再用独立连接读取状态行。从服务表停服后等到进程、登记和监听均消失。此测试验证了系统 URL 分发与响应，未渲染第三方网页。

| 官方版本 | 语言 | 主 PID | TCP | 网页及实际监听者 | 行内停止 | 窗口 |
|---|---|---|---|---|---|---|
| Consul 2.1.1 | en | 400 | 8500 | `http://127.0.0.1:8500/ui/` 两次 HTTP 200，PID 400 | 已释放 | [运行](service-governance/consul-en-running.png) |
| Consul 2.1.1 | zh | 402 | 8500 | `http://127.0.0.1:8500/ui/` 两次 HTTP 200，PID 402 | 已释放 | [运行](service-governance/consul-zh-running.png) |
| etcd 3.7.5 | en | 398 | 2379 | 无网页入口 | 已释放 | [运行](service-governance/etcd-en-running.png) |
| etcd 3.7.5 | zh | 395 | 2379 | 无网页入口 | 已释放 | [运行](service-governance/etcd-zh-running.png) |
| R-Nacos 0.8.10 | en | 404 | 8848 | `http://127.0.0.1:10848/rnacos/` 两次 HTTP 302，PID 404 | 已释放 | [运行](service-governance/rnacos-en-running.png) |
| R-Nacos 0.8.10 | zh | 394 | 8848 | `http://127.0.0.1:10848/rnacos/` 两次 HTTP 302，PID 394 | 已释放 | [运行](service-governance/rnacos-zh-running.png) |
| Temporal 1.33.0 | en | 406 | 7233 | `http://127.0.0.1:8233/` 两次 HTTP 200，PID 447 | 已释放 | [运行](service-governance/temporal-en-running.png) · [打开](service-governance/temporal-en-opened.png) |
| Temporal 1.33.0 | zh | 399 | 7233 | `http://127.0.0.1:8233/` 两次 HTTP 200，PID 439 | 已释放 | [运行](service-governance/temporal-zh-running.png) · [打开](service-governance/temporal-zh-opened.png) |
| Temporal CLI 1.11.0 | en | 404 | 7233 | `http://127.0.0.1:8233/` 两次 HTTP 200，PID 404 | 已释放 | [运行](service-governance/temporal-cli-en-running.png) |
| Temporal CLI 1.11.0 | zh | 403 | 7233 | `http://127.0.0.1:8233/` 两次 HTTP 200，PID 403 | 已释放 | [运行](service-governance/temporal-cli-zh-running.png) |

两轮分开运行。基础轮不点网页，10 个窗口均完成。加入网页操作后发现后台 shell 使 Temporal UI 继承忽略 SIGINT。两个请求都返回 200，随后超时，父服务保持运行。原样复现的 SigIgn 尾位为 2，单独恢复 runner 的 INT 即可正常停服。修复只作用于 Linux 前台子进程，exec 前恢复该信号。上表为修复后运行，两种语言的 UI 均为 `SigIgn=0000000000000000`。英文 Consul 的一次来宾日志不完整，在释放构建空间后按同参数重跑通过。

## 复现

桌面 runner 来自 `.nsh/rust/linux-app/Cargo.toml`，NSH 0.8.1，Rust 1.100.1。目标 `aarch64-unknown-linux-gnu`，Zig GNU 链接和 Debian GTK 开发库 sysroot。关闭默认 features，使用 `js,editor,highlight,term,svg,websocket,net,zlib,crypto,rich-editor`。bare 继承 release，opt-level=s，8 个 codegen units，lto、增量、调试关闭，gtk4 单独设为 0 和 64。编译结果放入 `$BUNDLE/FlyEnv`，从仓库根用 `nsh build App.tsx --out "$BUNDLE/frontend"` 生成前端。

```sh
python3 -B tests/parity/verify-governance-linux-desktop.py --packages "$GTK_DEBS" --vfkit "$VFKIT" --kernel-deb "$KERNEL" --binaries "$BUNDLE" --dist "$DIST" --screenshots-dir "$SHOTS" --web
```

可附加 `--module temporal --language en` 单独复现。GTK_DEBS 为脚本及其导入的 helper 来宾脚本所列 Debian arm64 包的目录。下列摘要仅用于对照测试输入。

```text
840225c152a83729d373d54ad579d61969014893471d0b31349c3fb356c80830  FlyEnv
00be17cfe825e7cec137407081a5f4bb1d76798141627162c1784ab717c27492  frontend/bundle.nshc
9cd72f44d1bbaad083f84f2cb99fa96d00bc53bfc8a84c45b5b963a776a2ef56  consul-2.1.1.zip
f213bf7cad661ff125d07dae8f9453425861a214e27946eab7d71babba20b9db  etcd-3.7.5.zip
be82ce8284c4d26d65b91bb6d22574cb38e8f50e817f47ca44ed09e02c259326  rnacos-0.8.10.tgz
9a786c4a3a590ba7b487f15a94a1a51769f253e541d941779e4912c526c8e887  temporal-1.33.0.tar.gz
5d95ec183531597b140f330c6b0ad8be711936fec8e83cc0b4334f4a454f7bd3  temporal-cli-1.11.0.tar.gz
f7ee73af4dfa3bc75fe9e5b5b5a0e745ef8f156b2c0b4ea2e98bb13defe99c08  ui-server_2.61.0_linux_arm64.tar.gz
```

## 离线集成

Rust 集成使用独立的测试可执行文件，在来宾中运行。先按下列命令编译，将输出的可执行文件以测试目标名放入 BIN，去掉 Cargo 的文件名后缀。DEBS 指向 `verify-governance-linux.py` 中的包集合。

```sh
cargo test --locked --offline --no-run --message-format json --target aarch64-unknown-linux-gnu -p flyenv-application --test service_governance
cargo test --locked --offline --no-run --message-format json --target aarch64-unknown-linux-gnu -p flyenv-core -p flyenv-consul -p flyenv-etcd -p flyenv-rnacos -p flyenv-temporal --lib
python3 -B tests/parity/verify-governance-linux.py --packages "$DEBS" --vfkit "$VFKIT" --kernel-deb "$KERNEL" --binaries "$BIN" --dist "$DIST" --panel "$DIST/ui-server_2.61.0_linux_arm64.tar.gz"
```

本次离线测试逐套结果如下，内部重新拉起的测试进程会分别输出结果。

```text
test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.13s
test result: ok. 2 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 0.30s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 75 filtered out; finished in 0.09s
consul-2.1.1.zip: row cancelled, no publication or staging, cached bytes retained
consul: actual service 300 started, both status and PID checked, stopped
consul-2.1.1.zip: cached install, official binary probe and identity-bound removal passed
etcd-3.7.5.zip: row cancelled, no publication or staging, cached bytes retained
etcd: actual service 663 started, both status and PID checked, stopped
etcd-3.7.5.zip: cached install, official binary probe and identity-bound removal passed
rnacos-0.8.10.tgz: row cancelled, no publication or staging, cached bytes retained
rnacos: actual service 686 started, both status and PID checked, stopped
rnacos-0.8.10.tgz: cached install, official binary probe and identity-bound removal passed
temporal-1.33.0.tar.gz: row cancelled, no publication or staging, cached bytes retained
temporal: actual service 730 started, both status and PID checked, stopped
temporal-1.33.0.tar.gz: cached install, official binary probe and identity-bound removal passed
temporal-cli-1.11.0.tar.gz: row cancelled, no publication or staging, cached bytes retained
temporal-cli: actual service 770 started, both status and PID checked, stopped
temporal-cli-1.11.0.tar.gz: cached install, official binary probe and identity-bound removal passed
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 22.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 22.06s
Server 806, panel 826 reused, namespace read via unvisited CLI, both SQLite files exist
Panel stop timeout retained server 806 and UI 826, reopened UI 873
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 17.87s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 17.88s
GOVERNANCE_GUEST_DONE rc=0
```

来宾实测不涵盖 x86_64、Wayland、用户真实 PATH、系统托盘、Homebrew 写入、在线包源、辅助程序或浏览器内部页面。版本来源可见性和菜单另有跨平台模拟测试。macOS 的完整验收见[记录](../macos/service-governance/README.md)。

### 后审后的离线复测

上方桌面截图和二进制摘要对应首次验收。补齐空白 PID、相对 SQLite 路径和解压处理后，重新编译全部六个测试程序，在新的普通用户来宾重复离线安装、取消、校验、启停和删除。四个模块库依次通过 6、12、7、9 项，命令环境通过 15 项。应用集成默认通过 2 项，另显式启用官方包和独立 UI 两个场景。父测试和隔离子进程的重复打印只计一次。

启动前在模块 PID 和共享 PID 写入空白内容，分别得到 Consul 303、etcd 550、R-Nacos 572、Temporal 614 和 CLI 675。两份记录均与真实进程一致，停止后同时消失。Temporal 和 CLI 先以默认绝对路径启动，再相对引用相同文件。通过 `/proc/<pid>/cwd`、`fd` 的实际路径和 inode 确认旧库被打开，安装目录没有新库。UI 的活 PID 反例拒绝启动，空白记录则成功登记。此轮覆盖后端与正式桥接，GTK 窗口未重新截图。

```text
temporal: PID 633 reopened ["default.db", "visibility.db"] with relative paths and unchanged inodes
temporal-cli: PID 697 reopened ["dev.db"] with relative paths and unchanged inodes
Server 732, panel 753 reused, namespace read via unvisited CLI, both SQLite files exist
Panel stop timeout retained server 732 and UI 753, reopened UI 799
GOVERNANCE_GUEST_DONE rc=0
```
