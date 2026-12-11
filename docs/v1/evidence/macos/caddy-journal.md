# Caddy 活动日志与归档

macOS arm64，Caddy 2.8.4 与 2.11.2。原版固定全局日志为 1gb、5 个归档、720h。两套引擎都将其解析为 954MiB、5、30 天。正式编辑器保存这些值；此前已保存的配置如果没有全局日志块，运行时会使用相同默认值。[原生 writer 清空的实际失败](../../reviews/caddy-journal-pre.md)

两个引擎分别在回环端口 64808、65418 运行，验收时在真实文档中把滚动门槛调为 1MiB。每套引擎接收 600 个测试请求并生成至少六个归档，最终各保留五个有效 gzip 文件。读取取得活动文件的新身份。确认清空后，新请求出现在读取的首个块以及磁盘文件起始处，清空前的内容没有重现。服务保持运行，归档继续保留。

主日志的所有者接收当前 Caddy 的日志流与启动诊断，按 Caddy 适配后的大小、数量、年龄及压缩设置管理文件。Caddy 发出的真实端口竞争错误可以从正式日志读到。每个数据根的活动 writer 有独占声明；运行时读取和清空共享写锁，退出时收尽已排队的输出。后台压缩响应取消，在发布 gzip 与移除原文之间中断可以从原始字节恢复。校验阶段使用临时文件，实际次级日志由引擎自己的 writer 输出至受管 logs 目录。

| 场景 | 结果 |
| --- | --- |
| 用户选择的项目目录 | 两套引擎均能从私有 Caddy 数据根之外、本次测试另建的实际项目目录读取并提供首页。已登记的次级日志含实际请求。 |
| 启动诊断与运行期写入失败 | 候选迟发 bind 失败保留真实错误。运行中活动路径意外变为目录时返回日志错误，停止所属进程并释放监听；恢复原文件后已完成的日志仍可读。 |
| 档案中断、期限与邻居 | 单测用 30 天的年龄清理到期归档；同一归档同时存有原文与中断的 gzip 时，用完整原文补写正确归档。独立邻居文件保持原样。 |
| 风险与范围 | 面板固定管理 caddy.log；额外原生文件 writer 可写模块的 logs/*.log。用户编辑的项目文档根仍可指向其选定的项目。任意 Caddyfile import、第三方插件及更广的外部写授权仍需单独验收。现有外部日志工具创建的归档不会纳入新保留策略。 |

```sh
FLYENV_TEST_CADDY_BINS="/opt/homebrew/bin/caddy:$HOME/Library/PhpWebStudy/env/caddy/caddy" cargo test --locked -p flyenv-application --test caddy_service -- --ignored --nocapture --test-threads=1
cargo test --locked -p flyenv-caddy
cargo clippy --locked -p flyenv-caddy --all-targets -- -D warnings
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
```

以上命令均退出 0。正式路由三项和归档恢复单测均通过。本次后端变更未追加 AppKit 复跑；初始服务/日志窗口及后续独立复核分别登记。
