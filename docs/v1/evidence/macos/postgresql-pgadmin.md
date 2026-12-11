# PostgreSQL 的 pgAdmin 实测

macOS arm64，真实 PostgreSQL 17.10、18.4 与 pgAdmin 9.17。固定原版业务、历史用例和两版原版回放见[独立前审](../../reviews/pgadmin-companion-pre.md)。产品实现自 `e0389a9` 冻结，IPv4 监听所有者的独立复测在 `69dcdc5`。

以产品 AppContext 路由创建私有数据库和面板。5050 被夹具占用时，两版都由自己的面板进程绑定 5051。17.10 数据库 PID 33921 与面板 PID 33990，18.4 数据库 PID 34147 与面板 PID 34195。实际 `/browser/` 页面响应。并发打开共享一次准备。尚未应用的磁盘端口和界面另一条所选安装均不改变正在连接的数据库。

单停面板后私有 SQL 仍返回 42。停数据库及应用退出回收面板和监听。同一个应用数据根重开会保留原 SQLite 登记与合成的已保存凭据，再精确更新运行端口。准备中取消与活面板登记变更覆盖在同一生产路由夹具内。全新兼容 Python 私有环境实际执行 ensurepip 与 pip，使用已校验的离线轮包安装 9.17，随后重开只调用已有部署。安装测试和取消等四个模块用例已经由实施者实跑。未读取原用户数据库文件。

后审先真实复现 PostgreSQL 仍通过 Unix socket 的就绪检查，却只有 IPv6 listener，IPv4 同号端口由夹具独立进程持有。修正后用系统进程接口查实际 postmaster 所有者，在开始安装和交付面板前核对。真实 2/2 回归通过，外部监听的接收队列为空，原 PostgreSQL 仍可执行只读查询。一次测试因本机磁盘满中断，清理旧调试文件后使用同一测试程序通过。普通 AppKit 的服务页、真实系统默认浏览器、线上软件源以及 Windows/Linux 分别继续验收。

```sh
FLYENV_TEST_PGADMIN_BINS=PG17_PG_CTL:PG18_PG_CTL \
FLYENV_TEST_PGADMIN_PYTHON=PYTHON_313 \
FLYENV_TEST_PGADMIN_LIB=LOCAL_PGADMIN_917_SITE_PACKAGES \
cargo test --locked -p flyenv-application --test postgresql_pgadmin -- --ignored --test-threads=1
```

宏变量指定已存在的程序与包文件。测试使用新建的根和仅允许回环与测试 Unix socket 的 macOS 沙盒。
