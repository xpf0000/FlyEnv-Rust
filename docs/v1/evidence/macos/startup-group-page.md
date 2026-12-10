# 启动组原生页面与两个实际数据库

macOS arm64，正式 App.tsx 和包内 MongoDB、Redis 服务 owner。Rust 与 TS 分派包含 7228aeb。测试两次启动普通 AppKit 窗口，使用同一临时应用根；两个服务分配不同的非特权回环端口。版本偏好、组定义、数据和日志写在测试根，未安装软件。

| 用户操作 | 实际结果 |
| --- | --- |
| 打开新增，空名称点下一步，然后填写名称和说明 | 必填提示出现；设置颜色、失败继续开关和三步流程可见。[基本信息](startup-group-information.png) |
| 展开数据库分类和两个模块，选 Redis 7.2.1、MongoDB 7.0.34 | 候选来自已验证的安装表，显示完整安装路径，旧主版本与其他在机版本可区分。[选择服务](startup-group-candidates.png) |
| 将 MongoDB 拖到 Redis 之前，随后使用排序菜单前移/后移并保存 | 拖动后的第一行向辅助技术报告 MongoDB，菜单操作后的磁盘成员顺序为 MongoDB、Redis。所有成员有独立持久 ID。[启动顺序](startup-group-editor.png) |
| 离开组页面，将 MongoDB 当前选择改为 8.2.9、Redis 改为 8.6.0，再回组页面、设默认并启动 | 成员 7.0.34、7.2.1 分别达到运行，组卡显示两个 Started。Mongo 私有 PID 对应测试端口的 LISTEN；Redis INFO 的 process_id 等于私有 PID 文件。两个模块的 preferences.json 仍存各自的 8.x bin。[运行中的组卡](startup-group-running.png) |
| 单独关闭 Redis，从部分运行状态关闭整组 | 状态为 Partially running，Redis 端口关闭而原 Mongo PID 仍在监听；停止整组后 Mongo 私有端口关闭。 |
| 再点新增；编辑已有组后取消关闭并继续，随后确认放弃 | 第二组创建受许可限制。取消放弃保留编辑器，最终放弃后磁盘原名保留。 |
| 向退出后的私有根提供原格式的第二组，重开、调整组序、切至 860×640 暗色窗口，取消及确认删除 | 组序落盘，原默认 ID 保留。空组开关和默认设置禁用。取消时记录仍在，确认移出的仅为所选组。[窄窗与组序](startup-group-order-dark.png) |

复跑命令为 `python3 tests/ui/verify-startup-groups.py --redis REDIS_7 --selected-redis REDIS_8 --mongod MONGO_7 --selected-mongod MONGO_8 --screenshots-dir OUTPUT`。前置条件为真实两份 redis-server、两份 mongod，以及 redis-cli、macOS lsof。Redis 7 为此前从本机 inactive MacPorts 包隔离提取得到的可执行文件。完整 16 段系统窗口操作退出 0；此前一轮并发冷编译曾在测试驱动的 100 秒 attach 限时内未进入该操作，热缓存完整重跑通过。

卡片和编辑器的基础色使用主题；用户选择的组色单独显示。开关状态使用公共 Toggle，页面更新遵循实际命令结果。拖动只在释放时提交排序，保留键盘可达的前移/后移菜单。截图为新版同一套实际数据；原版语义和顺序另见[独立前审](../../reviews/startup-group-pre.md)。现代托盘、自动运行、系统授权、完整许可设置和 Windows/Linux UI 不在本次窗口实测内。
