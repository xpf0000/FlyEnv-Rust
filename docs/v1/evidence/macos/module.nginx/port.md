# Nginx 的 MacPorts 查询 · macOS arm64

89344096e297ca7e7728626c49b406d035cb7eb1 用包名核对 /opt/local/sbin 下对应项。原版 src/fork/module/Nginx/index.ts。按正式注册的 packageCatalog 检查隔离管理器调用，先由 port installed 标记捕获旧行为，再验证标记不再产生。提取同一判断函数后仅重测受影响的注册与路径分支。以下命令均退出 0。

- cargo test --locked -p flyenv-application --test package_catalog failed_brew_probe。故障 Brew 不阻断 MacPorts，逐行与本机文件系统核对。
- cargo test --locked -p flyenv-nginx port_presence。隔离 sbin 及不可执行文件，不触及系统包目录。存在、前缀不匹配、有效链接和删除目标后的链接均实测。
- python3 -B tests/ui/verify-package-sources.py --module nginx --screenshots-dir OUTPUT。实际 MacPorts 1.28.0 行，系统目录无 nginx，安装操作及剪贴板命令匹配。见[窗口](catalog-nginx-port.png)。python3 -B tests/ui/verify-server-package-rows.py --modules nginx --mode controlled --screenshots-dir OUTPUT 以真实 PTY、私有管理器核对 clean 和 install。未在系统安装或卸载。正向存在性由上述临时目录测试覆盖。

PARITY module.nginx nginx.goal.port nginx.goal.port.forward 886cb9711b487ab7baf46d633e1e9faeb09cadbb nginx、nginx12 入表，描述不匹配的 nginx34 未入表。实窗 1.28.0 未安装，复制命令与系统剪贴板一致。

PARITY module.nginx nginx.goal.port nginx.goal.port.reverse 886cb9711b487ab7baf46d633e1e9faeb09cadbb 没有调用 port installed。临时目录中仅 nginx12 存在时 nginx 和 nginx1 均未命中，链接目标删除后状态恢复缺失。
