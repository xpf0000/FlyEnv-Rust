# Redis Commander 的私有安装、SSO 与退出

macOS arm64，MacPorts Node 22.14.0 及其相邻 npm、Homebrew Redis 8.6.0、redis-commander 1.0.0。正常 AppContext 路由在带空格的新临时根运行，安装阶段使用从独立前审复制到本次根的 npm 内容缓存。npm 实际在空的 stage 安装，读现有包的再次启动跳过 npm。[原版实测与历史](../../reviews/redis-commander-pre.md)

| 实际动作 | 结果 |
| --- | --- |
| 启动已经配置 requirepass 的 Redis 后，缺少已选 Node、标记指向活着的其他 PID、两个请求并发打开 | 前两种分别返回 nodeSelection、ownership，原 PID 与进程保留。两次 open 共用一次私有安装、一个 Node PID，得到不同 60 秒签名 URL。两次以本机 TCP 请求实际 /sso 均返回 303。Redis 的 CLIENT LIST 中存在 redis-commander。 |
| 运行状态检验、清空并定位日志、单独 stop 与再次 open | 两个固定日志均存在。日志与真实 ps argv 均未包含测试用 Redis/HTTP 密码、SSO 密钥和已发令牌。清空后存在的原文件为零字节。私有凭据为 0600。面板单独停止后 Redis 原 PID 仍运行，再打开得到新 Node PID。 |
| 修改凭据、停止 Redis、意外终止 Redis、App shutdown | 活动凭据损坏时先收回旧 Node 再生成凭据，重新获得 303。正常 Redis stop 清除面板 PID 文件并关闭端口；直接结束本次 Redis 也使已启动面板自动退出。最后用活动 Redis 和 Commander 执行 App shutdown 并确认端口和标记消失。 |
| UI 强刷与同时打开的 Commander、停止尚未结束的私有安装 | 同一 Node bin 变更后制造缓慢探测，应用列表与两个面板调用共用一次实际版本命令，界面列表返回 ready。显式停止受控的阻塞 npm 后，两个请求均结束，npm 和其 sleep 子进程均退出，尚未发布的 node_modules 缺失，Redis 继续运行。 |

命令使用临时测试环境的 `FLYENV_TEST_NODE`、`FLYENV_TEST_REDIS_8` 和可选的 `FLYENV_TEST_NPM_CACHE`。运行 `cargo test --locked -p flyenv-application --test redis_commander -- --ignored --test-threads=1`。另运行 Redis library、真实 Redis 7/8 major 回归、Wire 正反例及 Rust Clippy。私有包的实际网络冷取已在独立原版前审执行。这里的冷装使用私有内容缓存，不改全局 npm、个人 Redis 或系统浏览器。

正式带认证的 Redis 在运行期间保留具有 0700 目录及 0600 权限的受管 Unix socket，Commander 用该 socket 读取 Redis，防止它重连到复用旧 TCP 端口的其它进程。无认证连接使用原版回环 TCP。面板 HTTP 仍监听 127.0.0.1:8081–8100，发送 Basic 凭据前同时比对受管 Node 进程组及这条已连接 TCP 套接字的两个端点。HTTP 服务证据不包含外部浏览器或窗口行为。Linux、Windows 和未归属的旧目录导入仍待验。

正式 App.tsx 的服务工具已实测。运行 `python3 tests/ui/verify-redis-commander.py --redis /opt/homebrew/bin/redis-server --screenshots-dir /tmp/flyenv-commander-ui-proof`，两段 AppKit 操作均通过。停止时工具隐藏，启动后外部 redis-cli 得到 PONG。未选择 Node 时点击出现中英文词典中的提示，按钮随请求完成恢复；停止 Redis 后工具消失且端口关闭。[缺少运行时的真实窗口](redis-commander-selection.png)

`nsh test tests/ui/RedisCommander.test.tsx --target macos` 通过 1/1。注入的浏览器接口验证冷安装通知、连点、非法目标、浏览器拒绝后的重试及注销后的迟到回复。真实 HTTP 已由上面的 SSO 测试覆盖；系统默认浏览器的实际跳转仍待验。
