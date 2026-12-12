# 应用日志实机验收

2026-12-11，macOS arm64，正常 App.tsx 后台窗口，独立数据根。最终同数据原版/原生对照使用真实 Redis PID 16979 和临时回环端口 58463。AppKit 在服务页启动 Redis 后，用 redis-cli INFO server 独立核对 PID，再在标题栏打开 App Log。宽图中的启动请求和运行回执写于抽屉关闭期间。停止后重开应用，窄图保留原来的启动与停止记录。[原生宽图](app-log-wide.png) · [原版宽图](original/original-app-log-wide.png) · [原生窄图](app-log-narrow.png) · [原版窄图](original/original-app-log-narrow.png)

- 两端均为右侧 75% 抽屉。原版用 c39c72df 的 log.vue、真实 AppLogStore 与 Monaco，读取原生实机记录的原始字节。复现原版的文件定位调用指向该夹具的 app.log，追加在一秒延迟后落盘，点击清空取消待写并清为零字节。原版图的背景来自独立组件挂载，原生图的背景为完整侧栏及应用。原生编辑器沿用共享日志的原生控件，关闭图标和底部按钮的尺寸存在差异。[原版执行记录](original/app-log-renderer.log)
- 新数据根没有 app.log，抽屉可打开，定位和清空禁用。服务动作写入后可用；编辑器显示真实成功 PID。退出再开后仍能读到它。测试在根内轮换日志文件，确认旧文本消失，清空后旧文件完整，当前文件零字节，下一条外部追加再次出现。正常流程退出 0。Finder 打开的实际选中窗口不在此次断言内；Rust 已复核其目标路径。
- Rust 测试通过真实 Redis provider 拒绝未验证路径的错误消息，验证日志仅含固定错误码，不包含传入路径的标记。并发写入保留每行，私有文件 0600，符号链接和硬链接拒绝读取、定位和清空。文件被占用时，日志写入让出，服务操作仍返回自己的结果。有效文件身份变化时拒绝使用旧游标清空。超过 64KiB 的历史逐块读回，中文跨块完整，既有记录不自动删除或备份。
- 另在正常窗口写入 160 行可编号的长日志，通过原生编辑器概览选择旧行、在磁盘连续追加两批各 40 行。对截图裁剪后使用 Tesseract 读取首个完整行号，五次依次为 142、3、3、182、222，确认打开显示尾部、阅读旧行时保持位置、返回底部后继续跟随。测试驱动最初错误地等待不可见的尾行，后改为直接检查可见像素；系统滚轮的超长合成输入改为通过实际概览定位。
- 保持原有服务日志的清空确认、刷新、搜索和工具栏；独立 AppKit LogReader 两项均通过。实现使用 Rust 立即追加，与原版延迟一秒重写整文件存在差异。用户清空 App Log 直接作用于当前已确认身份的文件，后台写入与清空在同一文件上串行。

可复跑以下命令。原版复现依赖相邻的固定 FlyEnv 和已安装的 Electron/Vue 依赖，NSH 测试仅操作私有根。窗口截图与数据的存放位置由参数控制。

```sh
cargo test --locked -p flyenv-application --test app_log
cargo test --locked -p flyenv-core files::tests
nsh test tests/ui/LogReader.test.tsx --target macos
python3 tests/ui/verify-app-log-follow.py  # ImageMagick 与 Tesseract
python3 tests/ui/verify-app-log.py --redis /opt/homebrew/bin/redis-server --screenshots-dir /tmp/flyenv-applog-proof
python3 tests/parity/verify-original-renderer.py --views app-log --original-checkout ../FlyEnv --app-log-fixtures /tmp/flyenv-applog-proof --screenshots-dir /tmp/flyenv-applog-proof/original
```

TypeScript、NSH check、架构静态/负例、wire 自测（31 类声明、33 项模块方法）通过。变更的 Rust 三个 crate 使用 Clippy 全目标、警告即错误通过。并行工作树曾复用到另一版 core 编译产物；单独区分本工作树相关 crate 的编译 fingerprint、继续复用同一热 target 后，Rust 三项和 Clippy 均通过。

后审还复现了等待独占锁期间的外部轮转。macOS 的 F_GETPATH 确认写入线程确实已经打开旧 inode，随后轮转并释放锁。修复前归档包含新增事件；修复后归档逐字节不变，当前替换文件仅追加一次。锁等待期间新增硬链接会拒绝写入，两条目录项的内容均保留。两项回归可用 `cargo test --locked -p flyenv-core --test log_rotation` 复跑。

第二项独立后审复现了同一 inode 清空后产生相同长度、相同尾部 32 字节的历史。旧实现返回 reset=false，另一窗口一直保留旧首行。正式清空现在在当前日志的独占锁内原子写入私有 16 字节 app.log.generation，再截断当前日志；应用日志读取持共享锁，并把文件身份与已保存代次一并写入游标。程序在更新代次后退出、或者最终截断失败时，既有读者至多重新读取完整的旧内容。缺少该文件时可以读取历史旧版日志。普通追加仍使用现有增量锚，无须每次计算全文件摘要。

`cargo test --locked -p flyenv-application --test app_log` 验证同一进程的两个 AppContext 与另一个实际进程清空时，旧游标都重新接收新首行，旧身份被拒绝清空，普通追加只返回新增文本。标记是符号链接或长度错误时读取/清空报错，原内容和链接目标保留。这里的代次由应用的正式清空操作更新；外部工具原地改写任意数据时仍使用文件身份、长度及尾锚判断。

2026-12-12，用签名校验后的 `eae1a62` 包启动已有的 Homebrew Nginx，实际 HTTP 200，回环端口 52721。正常退出并重开后，核对应用日志中包含对应的启动 PID 42970。在标题栏打开应用日志，使用定位工具，Finder 的新窗口通过唯一夹具标记确认目录，并选中 `app.log`。关闭测试 Finder 窗口与应用抽屉，日志字节和定位前相同，脚本退出 0。[包内复跑命令](release-preflight-eae1a62.md)
