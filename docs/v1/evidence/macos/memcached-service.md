# Memcached 在 macOS 的普通服务

macOS arm64、普通用户、Homebrew Memcached 1.6.42。原版为 `c39c72d`，产品为 `5b8ef71` 与 `148da56`。服务、选项、日志全部在临时应用根和回环端口上验证。

| 入口 | 实际结果 |
| --- | --- |
| 正式 AppContext | 无选择时仍可读可信安装的元数据。配置默认 11211，改变端口保存后通过真实 TCP VERSION 和 STATS（PID 与主管一致）。ASCII SET / GET 验证实际值，保存一个被外来监听占用的端口后，restartSaved 返回失败，原 PID、generation、原值及原生 Memcached TCP 服务保持可用。恢复端口后重启，缓存为空。停止、退出及重开后原选项文件仍可用。 |
| 文件及诊断 | 两日志最初为缺失，-vv 运行后实际 stderr 含 `get probe`。清空后继续追加并读回新的 `delete probe`。旧配置修订、错误停止目标、安装文件替换、外链日志和非法参数被拒。本次退出诊断只附带本次启动以后的 stderr，原先历史日志仍保存在文件。 |
| 正常 AppKit | 从侧栏进入并选中真实安装，编辑启动选项后保存和检查，行启动、读取两份日志，再停止。外部 ASCII 客户端通过同一回环端口写入 `2026`、读回该值。新窗口保留已选安装和端口，重启后先前缓存键不存在。退出后端口释放。 |
| 固定原版界面 | 在固定源码上实际挂载 Memcached/Index.vue、共享 ServiceManager，传入同一规范 bin、版本、PATH 和运行/选择行。比较 1200×800pt 下的表头、路径/版本、停止和重启图标。原版捕获保留侧栏空间并仅绘制内容区；原生图包含完整窗口、选中行底色和 PID 状态栏。首段的启动选项和两份输出是新增页签，原版 Versions 内容仍待交付。 |

[原版服务面板](memcached/original-memcached-service.png) · [正常 AppKit 服务面板](memcached/memcached-service.png) · [启动选项](memcached/memcached-options.png) · [诊断日志](memcached/memcached-diagnostic.png) · [两图的安装记录](memcached/memcached-row.json)

```sh
cargo test --locked -p flyenv-memcached
FLYENV_MEMCACHED_BIN=/opt/homebrew/opt/memcached/bin/memcached \
  cargo test --locked -p flyenv-application --test memcached_service -- --ignored --nocapture
python3 tests/ui/verify-memcached.py --bin /opt/homebrew/opt/memcached/bin/memcached \
  --screenshots-dir /tmp/flyenv-memcached-window
python3 tests/parity/verify-original-renderer.py --views memcached --original-checkout ../FlyEnv \
  --memcached-fixture /tmp/flyenv-memcached-window/memcached-row.json --screenshots-dir /tmp/flyenv-memcached-original
```

两项 crate 回归和一项真实 AppContext 回归通过。正常窗口测试完成两次启动。架构 runtime、Wire 实例/漂移负例、TypeScript、Memcached crate Clippy 及 ohmyrust 局部审计通过。
