# Redis 当前版本的持久化边界

版本管理器只读来源的 Redis 消费端，macOS arm64。原版固定 c39c72d。Redis/Index.vue 在挂载时用 AppModuleSetup.checkVersion 读取 appStore.serverCurrent；没有当前选择则打开 Version。Module/Module.ts 区分扫描结果、current 与实际运行对象。部分扫描路径可调用 resetCurrentVersion 填入首个可用项；历史 4f02b8aa 为包更新等后台刷新增加保留用户选择的路径。这里把初次发现的候选和用户已确认的偏好分开，侧栏与配置保存后的重启以真实模块 owner 为准。

Rust 在现有 `redisPreferences.get`、`redisPreferences.save` 路由接入 VersionPreferencesProvider。首次 get 返回 `{"dirs":[],"notes":{},"selected":""}`；只有显式 save 会触及受管的 `redis/preferences.json`。文件复用共享原子写入，保留绝对扫描目录和按二进制路径索引的备注。新选项只允许本实例最新发现并通过 Redis 版本探测的二进制。读取偏好不会填充可信二进制集合；实际检查与启动仍单独要求有效扫描和实时的版本输出。已移除版本的旧偏好可供显示，改备注或扫描目录不会擅自换选。空字符串可以清除原选择。

从项目根使用热 `target/`、新临时数据根验证。路由用例先在原实现得到 unsupported_capability，接入 provider 后通过。

| 检查 | 实际结果 |
| --- | --- |
| `cargo test --locked -p flyenv-application --test redis_preferences` | 1/1。新根发现可执行夹具仍没有 current，显式选择后关闭旧 session，晚到请求收到 closed；重新打开读回目录、备注、选择。未重新扫描时拒绝真正的 start。相对目录和非候选被拒，重新扫描时已改变的版本输出不能变成可执行行；原偏好保留。替换偏好文件为指向其他路径的链接后 get/save 拒绝并保留原文件，恢复后可清空。独立 Nginx 偏好未受影响。 |
| `cargo test --locked -p flyenv-redis --test discovery --test instance` | 自定义目录、去重、失效与模块私有文件回归通过。 |
| `cargo test --locked -p flyenv-redis --test instance real_redis_restarts_only -- --ignored --nocapture` | 1/1。实际已安装的 redis-server 在单独实例和回环端口运行，既有进程重启、端口占用保护及关停通过。 |
| `python3 scripts/check-architecture.py`、`--runtime`、`--self-test`；`python3 scripts/check-wire.py --self-test` | 当前架构、运行注册和负例通过，24 项桥类型及 2 项模块 method 相符。沿用现有完整版本偏好 DTO 的 get/save 形状。 |
| `cargo clippy --locked -p flyenv-redis --all-targets -- -D warnings`；ohmyrust doctor/audit/gate/deps | Redis Clippy、doctor、deps 通过。严格 gate 的 fmt、Clippy、全仓测试、deny、machete 通过；静态 audit 仍命中其他文件，包括 package_manager/catalog/tests.rs 的测试 unwrap 及 .nsh 生成的 allow 属性，未命中本次 provider/回归。 |

本页仅为 Rust 和已存在受管实例的证据。正常 UI 的无偏好落点、点击选择、真正的首次入口与重进、异步会话交替由来源 UI 和独立后审分别取证。Redis 正式注册、major 配置/数据持久化、Commander、托盘以及 Windows/Linux 实机属于相应工作包。
