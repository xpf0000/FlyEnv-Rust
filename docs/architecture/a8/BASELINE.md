# A8.0 版本查询实机基线

实施前 FlyEnv-Rust 是 main 的 `b1120addd7738d4a38a7bac81f7640d8bc43efa9`，有三份未跟踪的用户任务书，原版 master 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作树干净。机器为 Apple M1 Mac mini，8 GB，macOS 15.0.1 arm64。命令使用 rustup stable rustc/cargo 1.100.1、NSH 0.8.1。实际软件为 Homebrew Nginx 1.27.5 和 Redis 8.6.0。

## 真实调用与次数

从 A7 SHA 的临时源码归档按仓库 dev profile 编译。计时客户端经过 `AppContext::open → nginx.scan / redis.scan → application.shutdown`，启用原有 Redis opt-in。每进程各扫描两次，每轮先用空数据根启动，再用相同数据根启动第二个进程。主目录与旧数据发现目录都指向隔离目录。Unix 命令监督器在执行原命令后附记可执行路径、第一个参数和退出状态。没有运行服务、安装软件或访问用户配置。命令为 `PATH="$HOME/.cargo/bin:$PATH" python3 scripts/measure-version-discovery.py --revision b1120ad --output /tmp/a7.jsonl`，退出 0。

五轮、十个独立进程均返回真实 Homebrew Cellar 中的两个可执行文件。Nginx 识别为 Homebrew 并标记 inPath，Redis 在 A7 识别为 PATH。每进程实际执行一次 `nginx -v`、一次 `redis-server --version`、两次 `brew --cellar`，退出码均为 0。同进程重复刷新没有再次执行版本命令，同根重启后两个都重新执行。首次与重启因此各为 10 次实际版本探测、10 次目录查询。[逐次 PID、路径、返回行、计时与命令](evidence/A8.0/baseline-sessions.jsonl)

| 毫秒，中位值（5 轮） | 新数据根启动 | 同根重启 |
|---|---:|---:|
| Python 发起进程到收到首份 Nginx 列表 | 84.2 | 79.0 |
| 第一次 Nginx 扫描 | 79.4 | 74.1 |
| 第一次 Redis 扫描 | 20.9 | 20.3 |
| 进程内重复 Nginx 扫描 | 54.2 | 55.8 |
| 进程内重复 Redis 扫描 | 0.8 | 0.7 |

“冷”指数据根无缓存，操作系统页缓存未清空。首轮冷启动为 416.9 ms，保留在原始结果中。首份列表时间包含加载测量可执行文件和写出 JSON；窗口通过另一组原生 release bundle 测量。首窗用既有 `scripts/measure-launch.swift` 和本机 `dist/a7` bundle 取得 364.9、215.6、216.3 ms；bundle 为留存发行产物，本次未独立重建。空闲数据在启动后等待两秒，通过 `scripts/measure-process.py` 取 5 次。[首窗](evidence/A8.0/baseline-window.csv) · [空闲 CPU/RSS](evidence/A8.0/baseline-idle.csv)

本地保留 A7 ZIP。复跑需要原解包路径时，执行 `ditto -x -k dist/a7/FlyEnv-Native-PoC-macOS-arm64.zip dist/a7`。移除重复解包副本前，已从 ZIP 解包逐文件比对应用并重新验证签名。

## 并发、替换和预算

在同 SHA 的独立源码目录运行 `cargo test --locked -p flyenv-platform scan::tests`，退出 0。两项测试覆盖两个许可、旧代失效、过期检查、同文件并行 miss 合并、指纹或解析规则变更、失败重试以及探测中替换文件。A7 的 `crates/platform/src/scan.rs` 在排队前设置预算，Nginx 的 brew 枚举与版本探测分别传入固定 8 秒、5 秒上限；源码缺少将剩余扫描时间传入命令的路径。本阶段未测量 30 秒超时的墙钟上界。[测试记录](evidence/A8.0/baseline-structure.log)
