# A8.2 模块已安装列表

应用级 application.installed 为激活、单模块与批量消费者提供同一列表。原来调用 <module>.scan 的客户端可继续使用现有协议。Nginx 与 Redis 激活读取 load，手动操作使用 refresh。每个注册条目的缓存只在所属数据根的 AppContext 中存活。列表状态及竞态处理见 [版本查询契约](VERSION-DISCOVERY-CONTRACT.md)。

在 macOS arm64 通过真实 AppContext route、可控 provider 和独立并发线程验证了空命中、失败保留旧行、未知模块与成功模块共存、只读零构造、安装 revision/目录失效、兼容路由更新同一 owner、取消等待者及迟到扫描无法回写或改写模块候选。64 模块 TS 入口仍只激活一个模块。可复跑命令及原始输出如下。

- cargo test -p flyenv-application --locked --lib --test installed_lists。[列表测试](evidence/A8.2/lists.log)
- python3 scripts/check-wire.py --write --self-test。取自生产 route 的未扫描和独立错误结果参与序列化验证。[协议](evidence/A8.2/wire.log)
- node --experimental-transform-types tests/architecture/scheduling.mjs。[调度](evidence/A8.2/scheduling.log)
- cargo clippy --locked -p flyenv-application --all-targets -- -D warnings 和 python3 scripts/check-architecture.py --runtime。[Clippy](evidence/A8.2/clippy.log) 与 [架构](evidence/A8.2/architecture.log)
- nsh check。[NSH](evidence/A8.2/nsh.log)

先前在临时目录试编时 PATH 解析到 rustc 1.86，低于锁定依赖的 MSRV；使用项目的稳定 Rust 工具链并将 ~/.cargo/bin 放在 PATH 首位完成验证。并发 fixture 首次编译因 channel Receiver 不能跨线程共享而失败，改为转移到对应线程后复跑。上述阶段测试覆盖 Rust/TS 契约与受控场景；真实包安装、跨进程探测次数与 GUI 行为分别由后续阶段记录。
