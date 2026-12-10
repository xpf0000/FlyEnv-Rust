# 启动组存储和成员执行

macOS arm64。Rust 的公开路由测试首先在缺少启动组注册时以 unknown_module 失败。注册后，临时数据根和两个真实 Redis、两个真实 MongoDB 安装验证通过。服务的当前选择和保存的组成员分别指向不同的可执行文件。

| 复跑 | 结果 |
| --- | --- |
| `cargo test --locked -p flyenv-application --test startup_groups -- --include-ignored --test-threads=1` | 2/2。设置 FLYENV_TEST_REDIS_7/8 与 FLYENV_TEST_MONGODB_7/8 为实际可执行文件。7.2.1 和 7.0.34 绑定两个隔离端口启动时，界面对应的持久化偏好仍为 Redis 8.6.0 和 MongoDB 8.2.9。错误版本停止被拒绝，两个 PID 和运行 generation 均保持。两个服务并存时 Redis 回应 PONG；MongoDB 的 OP_MSG 及私有套接字对端 PID 已通过监管器验证。逆序停止后两个端口可重新绑定。 |
| 相同路由测试的存储部分 | 空根建组、原版有序成员/ID、名称去空白、重复建组限制、修订冲突、完整重排、清空默认、删除、关应用与重开均通过。 |
| `node --experimental-transform-types tests/architecture/startup-groups.mjs` | 生产 runner 配合受控 owner，验证已换路径和已删除项目、启动失败后的跳过与继续策略、逆序停止、同一成员的互斥、执行中和取消隐藏、隔离回收。 |
| `python3 scripts/check-wire.py --self-test` | 26 个通用 DTO/枚举、22 个模块操作匹配。命名组五种操作使用真实路由返回样本。 |

注册比较第一次因多个 worktree 共用 Cargo target 取到了另一版本的依赖，编译报错。在独立 CARGO_TARGET_DIR 运行 `python3 scripts/check-architecture.py --runtime` 后五个业务模块注册吻合，列举元数据不会创建模块数据。真实窗口的编辑、组卡片、拖动及系统集成另行记录。
