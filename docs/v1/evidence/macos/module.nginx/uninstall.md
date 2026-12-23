# Nginx 受管卸载 · macOS arm64

4b159b4d。原版 staticVersionDel → delDialog.vue → VersionDeleteOperation。Rust 复用 ManagedRemoval，正常确认走 Finder，强删要求精确 Force Delete。原有 VersionRemoval 与 ReleaseInfo 的可选字段，无新增类型。保留受管根与收据保护，未确认、旧请求和身份不符均不删除。独立后审点击确定，经 Finder target 核实打开的是私有安装目录并仅关闭匹配窗口。收据和残留目录未删。原版在父目录选中目标，Rust 延用宿主打开目标目录的行为。

- cargo test --locked -p flyenv-application --test workflow live_install -- --ignored --nocapture。真实 1.28.0、1825696 字节，HTTP 返回正文。将目录换成带收据副本的替代目录，旧请求报 ownership，标记未动，PID 88462 未变。换回原目录确认后停止并删除。缓存重装，旧确认拒绝，重新确认可删，归档保留。真实下载安装数 0 → 1 → 0。
- python3 -B tests/ui/verify-static-release.py --cache-only --screenshots-dir OUTPUT。1.28.0 与 1.27.4 三次 App.tsx，取消后仍可再次打开，空输入禁用，精确确认后另一安装不变，卸载重装前后两个缓存 inode 和字节不变。
- 后审复现收据有效但可执行文件已缺失时不能清理。移除对扫描行的依赖，改从已登记前缀定位，原生目录入口重新核验版本和收据。python3 -Bu tests/ui/verify-nginx-removal.py 首段与独立后审均确认缺文件残件可删，第二段因 PoC 唯一版本行 ID 用 poc-版本 而未启动。只重跑 --timeout-only，用本机 nginx 1.27.5 副本和受控收据，真实回环代理保持连接，等待 8 秒停止超时，看到 Waiting for active Nginx，文件和收据仍在。nsh check 和模块 Clippy 通过。

PARITY module.nginx nginx.goal.uninstall nginx.goal.uninstall.forward 4b159b4d4088e580e37e91c56c4eed3928188190 两版重开取消后仍可卸载，确认只删除指定安装，另一个可执行文件保留。

PARITY module.nginx nginx.goal.uninstall nginx.goal.uninstall.reverse 4b159b4d4088e580e37e91c56c4eed3928188190 连接未释放时停止超时，已确认卸载仍保留原始程序与收据，替换目录也未删除。
