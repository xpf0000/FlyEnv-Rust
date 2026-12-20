# 环境变量 · tool.SystemEnv

**COMPLETE — 环境变量工具 macOS V1**。6 项 VERIFIED，16/16 PASSED。CLOSED 0、DELTA 0、NEW 6，全部关闭。无活动工作包或下一动作。只在证据受影响时按[索引](../evidence/macos/system-env/README.md)选例重测。

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 572ac32b49062b6bc543415c27cbd41f1f9eb490，冻结实现 a90e6447967b45a081d1ae7a1ae6f9b4b56161f6。原版 master 干净，新版 main 领先 44 个提交且已有 Tools 外框等变更。仅提交目标增量。

入口 /tools#SystemEnv，Development 中 JSON Parse 之后。页面拥有扫描与读取代次，卸载或后一次读取使旧响应失效。抽屉持有草稿，关闭释放。确认后提交不可变快照，串行文件事务在 Rust 返回时释放锁，关闭不撤销已提交的保存。失败保留草稿，冲突需重开读取，不自动覆盖。Finder 子进程由平台层管理，10 秒超时。无登录、提权、服务管理、PATH 自动生效或配置脚本执行。Windows 的 Index.win.vue、setup.ts 和 Linux 不属本次验证。

[行为清单](../migration/system-env.json) · [前审](../reviews/system-env-pre.md) · [后审](../reviews/system-env-post.md) · [平台证据与限制](../evidence/macos/system-env/README.md)
