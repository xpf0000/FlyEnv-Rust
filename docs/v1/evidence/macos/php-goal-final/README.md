# PHP macOS arm64 本轮实测

日期 2026-12-24。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，运行比较起点 e022165d4d9f7b7a7f7141b7c4220cb66206e7ff。项目实窗复跑覆盖本提交 TSX 和 PHP 变更，使用 NSH 开发宿主和 Rust 1.100.1。两套运行时为 8.3.32 与 8.4.23。命令中的 FPM_A、FPM_B 分别为两套真实 `sbin/php-fpm`。实测用独立应用目录。

| 范围 | 命令与结果 |
| --- | --- |
| PHT2–5 · FPM 实窗与配置 | `python3 -B tests/ui/verify-php-fpm.py --fpm FPM_A FPM_B --screenshots-dir docs/v1/evidence/macos/php-goal-final` 退出 0。两套池用私有套接字响应 FastCGI。保存 8.4 行 ini 后只重启该行。见 [运行窗](php-fpm-running.png) 和 [PHP 操作菜单](php-menu.png)。 |
| PHT4 · 显隐隔离 | `python3 -B tests/ui/verify-php-hide.py --fpm FPM_A FPM_B` 退出 0。隐藏 PHP 保留两个 FPM PID。隐藏 PHP-FPM 回收两池，PHP 表仍可访问原行。 |
| PHT7 · 项目实窗和 HTTP | `python3 -B tests/ui/verify-php-projects.py --fpm FPM_A FPM_B --screenshots-dir docs/v1/evidence/macos/php-goal-final/projects` 退出 0。行内路由改动后重测普通服务的启动、读取、重开、换版本与回收。8.4.23 重开后换 PID，切 8.3.32 后同端口响应并回读 CLI、cwd 与环境。见 [运行](projects/running.png)、[切换版本](projects/switched.png) 和 [日志](projects/logs.png)。 |
| PHT7 · 项目桥接与授权边界 | `FLYENV_TEST_FPMS=FPM_A:FPM_B cargo test --locked --offline -p flyenv-application --test php_projects -- --ignored --nocapture --test-threads=1` 退出 0，项目测试 1 项。改动后 `cargo test --locked --offline -p flyenv-php --lib` 退出 0，36 通过、4 跳过。仅捕获 Terminal 派发命令。后台拒绝后状态为 error 且无 PID。 |
| PHT7 · 交互路由 | `nsh test tests/ui/PhpProjects.test.tsx --target macos` 退出 0，中英 2 项。复跑以代理收到目标 ID 和修订为断言。首轮场景未挂载通知，随后调整代理观察位置与断言顺序。真实授权及调用结果仍待验。 |
| 公共组件和静态检查 | [10 项探针](../module.php-probes.json) 均退出 0。PHP 服务、常用配置、禁用函数、扩展、扩展表、端口终端和创建的 AppKit 测试均通过。架构运行及自检、wire 自检、迁移脚本自检、`nsh check App.tsx` 均通过。改动 Rust 文件 rustfmt 通过。工作区全量 fmt 有无关文件既有格式差异。 |

共享探针只证明实际执行的公共场景。真实 Terminal 授权、实际系统包写入、托盘、文件面板、旧数据及其他目标门禁缺项见 [PHP 目标记录](../../../modules/module.php.md)。未验 Windows 和 Linux。
