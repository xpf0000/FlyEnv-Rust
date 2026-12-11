# 启动组成员失败与快照恢复

固定原版 c39c72d 的 `src/render/components/StartupGroup/class/StartupGroupRunner.ts` 在 `getItemState` 中把单个成员的解析或状态异常显示为失效，随后在 `run` 重新确定成员状态。开始失败按组内 `continueOnFailure` 决定是否继续，停止始终从后向前尝试剩余成员。原生标题栏使用持久化快照区分默认组和可见服务。

## 成员状态与执行

Node 22.23.3 直接调用生产 GroupModel 和 createGroupPower。两个测试成员分别模拟运行中的安装和一个独立数据库。测试中断第一个成员的扫描，确认上次的运行状态随即失效；如果独立数据库已运行，标题栏仍然选择停止。两者均停止或失效时，执行启动的结果如下。

| 条件 | 第一个成员 | 独立数据库 |
| --- | --- | --- |
| 开始，遇到失败停止 | 失败，有错误详情 | 未执行 |
| 开始，遇到失败继续 | 失败，有错误详情 | 已启动 |
| 停止 | 逆序最后报告失败 | 先停止 |
| 在设置中确认隐藏 | 持续扫描失败，阻止隐藏 | 停止已完成 |
| 已取得候选但读取其状态抛错 | 状态显示失效，执行时报告失败 | 按原有继续选项启动 |

命令为 `/opt/homebrew/opt/node@22/bin/node --experimental-transform-types tests/architecture/startup-groups.mjs`。原实现在成员扫描失败时错误地拒绝整组；加入状态异常用例后也复现了未捕获的异常。修复后两个生产控制器测试段均退出 0，同时覆盖交叠读取、候选不完整、可交互意图、损坏的可见快照和隐藏组绕过存储的行为。

## 正常原生窗口

在临时数据根创建包含 MongoDB 7.0.34 和 Redis 7.2.1 的默认组，两个模块页面分别偏好 8.x。通过正常入口启动默认组后，仅将该根内的组 JSON 改为无效内容，再点击标题栏。两项实际服务继续使用原 PID，分别由 MongoDB 的监听 socket 和 Redis INFO server 验明。旧组操作从页面移除，“新增”禁用，标题栏可重试。测试还断言损坏文件保留原字节。恢复同一份有效 JSON 后，直接在标题栏重试，两个成员及组均显示 Stopped，两个 PID 文件消失；再次开始可以使用原默认组。

复跑使用以下命令和已安装的 macOS NSH、redis-cli、lsof。首次测恢复时断言看到第一个成员的 Stopped 文本便检查第二个 PID；回归现在等待两名成员、整组和标题栏均完成再核对磁盘。第一窗口 20 段操作通过，其中包含设置显隐、成员操作和错误重试。第二窗口第一次 attach 在 100 秒编译限时内未完成，另一次启动等待共享 Cargo 锁超过 480 秒。最终在以主树 78029b1 为基线的 AppLog 工作树，对同一份回归给编译和宿主连接保留至多 1200 秒；所有产品操作仍按原等待时限。完整脚本退出 0，两次正常窗口验证了 22 段操作，包括重开、默认组、双组排序和删除。

```sh
python3 tests/ui/verify-startup-groups.py \
  --redis /tmp/flyenv-v1-redis-major-bins/v7/bin/redis-server \
  --selected-redis /opt/homebrew/bin/redis-server \
  --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod \
  --selected-mongod /opt/homebrew/opt/mongodb-community/bin/mongod
```

该独立工作树以 01d6f9d 为基线。TypeScript `tsc --noEmit -p tsconfig.json` 通过。`python3 scripts/check-architecture.py` 在此基线检测到 Python 已有 Rust manifest 但缺失对应 TSX 声明；启动组的两端能力列表均为空。运行平台为 macOS arm64。[同数据的原版编辑器与原生窗口](../../reviews/startup-group-ui-post.md)
