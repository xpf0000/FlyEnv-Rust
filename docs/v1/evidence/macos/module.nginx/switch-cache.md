# 版本切换和缓存 · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。App.tsx 的开发宿主使用隔离根，生产与测试提交 27bdd1e18985cf173f92e2fb063da5217828358c。本节三个行为的命令均退出 0，窗口测试分别检查真实 PID、偏好或磁盘内容。

- python3 -B tests/ui/verify-nginx-switch.py --failure start 使用两份相同版本不同路径的真实 Nginx。保持 A 的代理请求 4 秒，注入 flyenv_unknown_directive，B 失败时已选 B，恢复配置再启动、停止和重开。该项先于仅影响停止超时的 monitor 修正。--failure timeout 持有上游跨过 8 秒，确认 Waiting for active Nginx 和 A 的 PID 及偏好。释放后原先 5 秒内未恢复，因 serviceInUse 不含 stopping，超时后无人轮询。修正仅限 Nginx 的 monitor，再验等待恢复、无 PID、偏好仍 A，随后手动重试并验证 B 和重开。两项均确认旧 PID 消失。
- 8f515938fd69c8908576806e2689950837228e77。cargo test --locked -p flyenv-application --test workflow live_install -- --ignored --nocapture 和 cargo test --locked -p flyenv-nginx cached_install。完整归档 1825696 字节，实际命中 0 字节。注入抓取回调计数 0，坏包与权限失败分别 1、0。计数仅指归档，目录查询保留。此后站点启动准备与停止轮询未改缓存代码。
- python3 -B tests/ui/verify-static-release.py --cache-only --screenshots-dir OUTPUT。1280×820 实窗三次打开。真实下载并执行两个版本 -v，核对收据和两份不同 XZ。重开取消卸载、确认卸载，第三次启动重装。未覆盖并发替换。此前默认脚本一次在点击取消后直接显示 Uninstall，未观察到 Retry。单独的缓存用例不计取消通过。

PARITY module.nginx nginx.goal.cache-hit nginx.goal.cache-hit.forward 8f515938fd69c8908576806e2689950837228e77 真实 1.28.0 缓存重装传输 0 字节，安装终态 100%。

PARITY module.nginx nginx.goal.cache-hit nginx.goal.cache-hit.reverse 8f515938fd69c8908576806e2689950837228e77 同一解包路径计数器证实命中时归档抓取 0 次，解包前 Installing 已为 100%。

PARITY module.nginx nginx.goal.cache-retain nginx.goal.cache-retain.forward 27bdd1e18985cf173f92e2fb063da5217828358c 确认删除 1.28.0 仅移除该受管目录，1.27.4 可执行文件仍在。

PARITY module.nginx nginx.goal.cache-retain nginx.goal.cache-retain.reverse 27bdd1e18985cf173f92e2fb063da5217828358c 卸载和重新安装后两个版本的独立 XZ 缓存各自 inode 与原始字节不变。

PARITY module.nginx nginx.goal.switch nginx.goal.switch.forward 27bdd1e18985cf173f92e2fb063da5217828358c A 退出后 B 校验失败保留 B 偏好，修复配置重试后新 PID 和重开选择均为 B。

PARITY module.nginx nginx.goal.switch nginx.goal.switch.reverse 27bdd1e18985cf173f92e2fb063da5217828358c 停止超时仍为 A，旧 PID 消失后也未擅自启动 B，原页重新点击才切换。
