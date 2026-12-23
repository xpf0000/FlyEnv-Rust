# Nginx 控制、保存、日志 · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468。隔离根，AppKit App.tsx 开发窗口和 Rust 应用正式路由。以下均退出 0。

- 1ec6e6a9081a44e972528b22d418cd78b5c4579f。FLYENV_TEST_NGINX_BINS 指向两个既有 nginx-1.28.0/sbin/nginx、nginx-1.27.4/sbin/nginx 绝对路径，以冒号分隔。cargo test --locked -p flyenv-application --test nginx_mcp -- --ignored --nocapture。临时 HOME 和独立端口，正常 MCP HTTP 工具请求及单次审批。先核对两个版本的文件与日志路径。错误配置启动失败不改偏好，相同 bin 不重复启，切换完成后旧版本 stop 不影响新版本。第二次新增挂起代理连接，观察到 Waiting for active Nginx 和 stopping，偏好仍为 1.27.4。释放后停稳再启停，PID 文件已清理。未据此推断另一次窗口的 MCP 初始化错误已解决。
- 8fa449d520f2bad5ad055eae7415020858534a42。python3 -B -c 'import runpy; runpy.run_path("tests/ui/verify-config-restart.py")["run"]("nginx")' 经 mod+s 写盘、切页、两次 HTTP、实际文件与 PID 读回。node --experimental-transform-types tests/architecture/config-restarts.mjs 4/4 为调度 fixture。原版 restart 返回停止失败值，不触发 Promise.catch，Rust 普通失败未另加重试。对已失效的代次与显式停止保持保护。另见[应用与重启](../module.nginx.md)中的 config_restart、permission10 对应场景。
- fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010。python3 -B tests/ui/verify-log-files.py --screenshots-dir OUTPUT 读取真实缺失、空、增量与非 ASCII 行，点错误日志定位与刷新，先拒绝后确认清空，访问日志仍在。截图及尺寸见主记录。workflow 的 log_cursor_tracks_rotation_truncation_utf8_and_large_files 验证 reveal 对应路径、拒绝未知来源、轮转、截断及多链接拒绝。未取得 Finder 窗口截图。
- python3 -B tests/ui/verify-nginx-log-errors.py。普通账户权限拒绝后手动恢复 0600 再清空。切换到 error 后用失效外链替换 access，追加 error 后等待 1800 ms，跨过两个 850 ms 轮询，无旧页错误。LogView.cleanup 清除定时器和迟到结果。未使用 sudo。

PARITY module.nginx nginx.goal.mcp nginx.goal.mcp.forward 1ec6e6a9081a44e972528b22d418cd78b5c4579f 重复启动 1.28.0 保持 24035，切到 1.27.4 为 24046，重启后为 24056。

PARITY module.nginx nginx.goal.mcp nginx.goal.mcp.reverse 1ec6e6a9081a44e972528b22d418cd78b5c4579f 持有代理请求时停服超时，原 PID 与偏好保留，未启动另一版本。

PARITY module.nginx nginx.goal.save nginx.goal.save.forward 8fa449d520f2bad5ad055eae7415020858534a42 保存后离页 HTTP 从 before-save 切换至 after-save，PID 18534 变为 18754，全文一致。

PARITY module.nginx nginx.goal.save nginx.goal.save.reverse 8fa449d520f2bad5ad055eae7415020858534a42 虚拟时钟 799 ms 未重启，800 ms 触发，取消、停止或替换的请求未作用于新代次。

PARITY module.nginx nginx.goal.read-log nginx.goal.read-log.forward fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 缺失时禁操作，空文件就绪后可刷新，切页时仅展示所选日志的新增正文。

PARITY module.nginx nginx.goal.read-log nginx.goal.read-log.reverse fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 粘贴不能改写访问日志，离开后替换成失效链接未触发旧页错误，错误日志仍跟随追加。

PARITY module.nginx nginx.goal.clear-log nginx.goal.clear-log.forward fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 确认清空访问日志后长度为零，错误日志正文仍是 separate-error。

PARITY module.nginx nginx.goal.clear-log nginx.goal.clear-log.reverse fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 只读访问日志报 Permission denied，inode、0400 权限及正文均未变，未提权。
