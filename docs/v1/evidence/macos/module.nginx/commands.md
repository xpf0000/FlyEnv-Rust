# 安装来源、终端环境与别名 · macOS arm64

- 65740e41。cargo test --locked -p flyenv-nginx --test discovery nginx_discovery -- --nocapture 在独立进程隔离 PATH 和 HOME。四个临时程序只接受一个 -v 参数。读回探测名单 bad、first、other、second 各一次。first 同时经搜索目录、PATH 和软链接可达。first 和 second 在环境内，只有 first 在应用 PATH 中命中首个命令。Custom 来源的 other 不在两者中。bad 只在 issues 中，保留原始诊断。[生产窗口](selection.md)覆盖同版本不同路径选择、错误项无启动操作、刷新、移除不删程序。仅沿用[旧后端测量](../nginx-installed-fd793df/README.md)同条件的扫描性能，偏好读取入口已变化。
- a271d5ed。python3 -B tests/ui/verify-nginx-commands.py 使用 App.tsx，HOME 与 ZDOTDIR 指向 flyenv-profile- 前缀临时目录，程序是 nginx 实际副本。无 FLYENV_POC_HOME 覆盖。两次实窗验证取消、确认、重开、移除。两个 shell 的配置保留开头，托管块各一份。以 /usr/bin:/bin 为初始 PATH 读取各自临时配置，分别检查 command -v nginx、command -v webtest、webtest -v 及管理记录。退出 0。
- cargo test --locked -p flyenv-application --test command_env 3/3。双版本同名程序切换、别名改名和重开分别检查。路径换向后两种 shell 的 nginx --which 仍指向第二份，web-old --which 仍指向第一份。未验证的安装行和非登记别名不能授权操作，部分写入失败后修复保留已提交路径。原版入口不等同于本地配置覆盖授权。沿用起点已有的终端配置确认、修订和归属保护。全程未改真实用户环境。

PARITY module.nginx nginx.goal.scan nginx.goal.scan.forward a271d5ede91d88feca35353e45b024a651a87322 有效项按 9.10.0、9.9.0、8.1.0 降序，路径交叠和别名没有增加探测，四个程序各执行一次 -v。

PARITY module.nginx nginx.goal.scan nginx.goal.scan.reverse a271d5ede91d88feca35353e45b024a651a87322 无效项保留 version 错误及 nginx/invalid，真实窗口中无法识别的文件无启动按钮，移除目录未删除程序。

PARITY module.nginx nginx.goal.path nginx.goal.path.forward a271d5ede91d88feca35353e45b024a651a87322 AppKit 确认后受管链接解析至被选 Nginx，bash 与 zsh 读取私有配置均命中同一程序。

PARITY module.nginx nginx.goal.path nginx.goal.path.reverse a271d5ede91d88feca35353e45b024a651a87322 取消时无链接且两个文件保持原文，重开后经菜单移除链接，两个配置中均已移除该路径，原程序仍在。

PARITY module.nginx nginx.goal.alias nginx.goal.alias.forward a271d5ede91d88feca35353e45b024a651a87322 webtest 指向选中二进制，两个独立 shell 运行 webtest -v 均得到 nginx version，重开后仍可编辑。

PARITY module.nginx nginx.goal.alias nginx.goal.alias.reverse a271d5ede91d88feca35353e45b024a651a87322 取消保存时编辑器保留 webtest 且未生成命令，取消删除后文件仍在，确认删除后文件消失。
