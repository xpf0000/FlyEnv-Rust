# Apache 双安装服务验收

2026-12-11，macOS arm64。Homebrew 的 httpd 2.4.66 与 Apple 的 /usr/sbin/httpd 2.4.59 分别使用自己的二进制和动态模块。两个临时根的真实 HTTP、控制回执及日志均经本机操作系统核对。[服务表](apache-service.png) · [真实访问日志](apache-access-log.png)

| 命令 | 已观察结果 |
| --- | --- |
| `python3 tests/ui/verify-apache.py --httpd /opt/homebrew/bin/httpd --httpd /usr/sbin/httpd --screenshots-dir docs/v1/evidence/macos` | 退出 0。正常 App.tsx 分别显式选择两套安装，在配置页编辑并保存独立监听端口及 LogLevel，启动并获得私有首页和 404。错误日志页显示 Apache 启动，访问日志页含请求。Homebrew PID 59025、端口 49868，点行内停止后消失；Apple PID 59192、端口 49888，点击退出并确认后在外部消失。 |
| `FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd cargo test --locked -p flyenv-application --test apache_service -- --ignored --nocapture` | 退出 0。Homebrew 49970、59736→59786；Apple 49979、59825→59896。确认真正切换版本、独立文档修订、旧文档拒绝写、Apache -t、启动冲突、正常 200 和 404、两种日志、错版本停用被拒、真实重启和关闭回收。运行中另一个 TCP listener 占用新端口时，按保存前的代次请求重启失败，旧 PID、服务代次及 HTTP 均保留。 |
| `cargo test --locked -p flyenv-application --test apache_service` | 退出 0，缓存回归通过。版本由真实探测输出决定；同进程复扫与重开命中磁盘缓存，替换二进制会使旧身份失效，再扫描得到新版本。两引擎用例在上一行另行实跑。 |
| `cargo test --locked -p flyenv-apache`、`cargo clippy --locked -p flyenv-apache --all-targets -- -D warnings` | 均退出 0。覆盖版本/文件身份、回环高端口、重复指令及配置错误。 |
| `nsh check App.tsx`、`tsc --noEmit --skipLibCheck -p tsconfig.json`、`nsh test tests/architecture/Registry.test.tsx --target macos` | 均退出 0，复核正式注册和原有 Web Server 组内顺序。 |
| `python3 scripts/check-architecture.py --runtime`、`python3 scripts/check-architecture.py --self-test`、`python3 scripts/check-wire.py --self-test` | 均退出 0。本段复用标准接口，基线共验证 31 个 DTO/枚举、43 项模块专属方法。 |

独立前核发现 Apache 语法检查在端口已被占用时也返回 Syntax OK。启动新监听前现在会预占候选回环端口，已有实例继续使用自己原来的端口，新的端口保留到实际交给 httpd 之前。最终绑定由 httpd 完成。就绪还需自有启动回执及 Apache PID 一致，且本次随机的私有文档能够返回准确正文；该请求会出现在访问日志。退出夹具首次没有确认系统对话框，最终确认后直接验证 PID 与监听都消失。历史受管配置、外部 vhost/PHP、正式低端口、Windows 与其它安装布局请见[模块范围](../../modules/apache.md)和[前审](../../reviews/apache-service-pre.md)。

独立前核用两个真实 httpd 复现 Syntax OK 与实际端口被占用的差异，并复跑了修订后的生产 Rust 路由。[独立核验](../../reviews/apache-service-independent-pre.md)
