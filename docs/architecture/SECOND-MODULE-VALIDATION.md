# 第二模块验证 · Redis

Redis 验收窗口使用正式 AppShell 和同一份导航定义，单独注册 Nginx、Redis 和设置。正式应用继续显示 Redis 占位页。验收进程显式设置 `FLYENV_ARCH_REDIS=1`，使用空临时数据根及 PATH 上已有的服务程序。

## 对照原版

| 原版源码 | 本轮验证范围 |
| --- | --- |
| `../FlyEnv/src/render/components/Redis/Module.ts`、`Index.vue`、`aside.vue` | Redis 属于缓存与队列，具备服务能力。独立 module definition 声明 service、config、logs 和 terminal。 |
| `../FlyEnv/src/render/components/Redis/Config.vue`、`Logs.vue` | 模块持有独立 DocumentController、配置 revision 和日志 kind。界面使用公共编辑器及日志组件。 |
| `../FlyEnv/src/fork/module/Redis/index.ts` | 扫描 redis-server、识别版本，依据专属配置启动进程，确认服务退出。测试根隔离了真实 Redis 的配置、日志和数据。 |
| `../FlyEnv/src/fork/module/Redis/RedisCommander.ts` | 原版的 Redis Commander、扩展配置项和系统包安装位于本切片之外。 |

## 复用与隔离

- [Redis 前端注册](../../src/modules/Redis/Module.tsx) 按能力提供 ServiceManager、InstalledController、Conf、LogView 和公共 Terminal。原版模块表、Sidebar、AppShell 及通用组件直接支持该注册。
- [验收入口](../../tests/architecture/redis/RedisHarness.tsx) 把两个实际服务注册到同一 AppModules。Redis Terminal 请求使用 `redis-shell` 及模块作用域 `redis`。全局 Shell 使用独立 session key。
- [联测脚本](../../scripts/verify-redis.py) 在真实 AppKit 窗口保存配置、启动两个服务、查询各自日志、隐藏和恢复 Redis Shell、停止服务，并从进程外分别验证 RESP PONG 和 HTTP 200。
- [注册表测试](../../tests/architecture/RegistryProbe.tsx) 可注册和移除第三个非服务工具，仅靠其定义决定可用能力。[服务和版本 provider 测试](../../tests/architecture/BusinessProviders.test.tsx) 验证只读 provider 不出现服务操作。

## 复现

先确认 `redis-server`、`nginx` 及 `nsh` 在 PATH 中。在项目根运行：

```sh
python3 scripts/verify-redis.py --screenshots-dir docs/architecture/evidence/A6/redis/screens
```

## 实机结果

在 macOS arm64 上验证 Redis 8.6.0 与 Nginx 1.27.5。两个 AppKit 用例均通过，完整工作流耗时 19.6 秒。Redis Editor 把 `timeout` 从 0 改为 23；独立 RESP 客户端收到 `+PONG`，并由 `CONFIG GET timeout` 读回 23。同一时刻，Nginx 回环请求返回 HTTP 200 和预期响应体。Redis 和 Nginx 端口分别为 63790、63811。Nginx 停止后 Redis 继续应答，最后两个端口均停止监听。文件内容以及两个 Shell 的独立屏幕历史也通过断言。[执行日志](evidence/A6/redis/appkit.log)

- [Redis 服务和 PID](evidence/A6/redis/screens/redis-service.png)
- [配置及检查结果](evidence/A6/redis/screens/redis-config.png)
- [真实服务日志](evidence/A6/redis/screens/redis-log.png)
- [可隐藏、恢复的模块 Shell](evidence/A6/redis/screens/redis-terminal.png)

脚本通过实际滚动虚拟化侧栏找到另一模块。首次尝试从 Redis 所在位置直接点击尚未显示的 Nginx 行时，驱动报告找不到按钮；后续完整运行使用同一原生侧栏及真实用户操作。
