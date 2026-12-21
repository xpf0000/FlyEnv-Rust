# Qdrant

原版 macOS 基准 c39c72d。以下为迁移验收范围，未标为已完成。

1. 数据库第 13 项，qdrant 路由、服务侧栏、托盘、组控和具名版本动作复用已有入口。五个顶级页签依次为服务、版本管理、配置文件、日志、错误日志。无选择时进入版本管理，保留模块会话内的页签。版本文字本身无独立动作。仅运行时显示绿色 Web，原版地址为 http://127.0.0.1:6333/dashboard 。核对自定义端口及实际目标。
2. 复用目录批次、真实路径去重、成功探测缓存和偏好。系统、环境、应用、Cellar 及自定义目录查找 qdrant，--version 解析 小写 qdrant 加空格及 2 至 5 段数字，合查 stdout、stderr，数字降序，区分同版本不同程序。保留失败行和刷新、替换失效、无效选择回退、路径、备注、环境及别名。
3. 原版仅在启动时按安装目录的 config/config.yaml 和 config/config.default.yaml 分别补缺，模板 static/tmpl/All/qdrant-config.yaml。配置页缺失时禁用，不提前创建。原版禁止编辑 /etc、/private/etc 及 /opt/local 的外部文件。仅 YAML 源码和配置文档链接。核对导入、默认、保存与重启、另存、定位、跨页和冲突。配置、storage、snapshots 随安装隔离。测试仅使用私有程序副本和新数据。旧目录有内容须核对来源，不允许静默改写或以新空库掩盖旧数据。
4. 原版服务 cwd 为程序父目录，无参数。原版默认监听 0.0.0.0，HTTP 6333、gRPC 6334，关闭集群，实测显式限定回环并关闭遥测。核对 4ce79270 的 spawn、3 秒存活、无启动脚本、SIGINT 和 10 秒退出。PID 为 qdrant/qdrant.pid。沿用 OwnedService，验证实际 HTTP、gRPC、写入向量、查询、停止和重开，检查两版切换、数据独立、失败恢复、过期意图、关机和端口释放。双日志按完整版本映射 qdrant-<version>-start-{out,error}.log，核对轮换、增量、清空与离页释放。按 c9264299，MCP 服务、安装及文件查询单列实测。两份配置和两份日志带存在标记。
5. 3c11196e 实现安装及启动时检查 static/index.html，缺失时补齐固定 v0.2.13 的 dist-qdrant.zip，将 dist 发布为 static，缓存 qdrant-web-ui-v0.2.13.zip。传入 QDRANT__SERVICE__STATIC_CONTENT_DIR，资源失败须保留服务启动结果，独立报告且可重试。清临时目录，不删除未知文件。043533fa 的 scripts/qdrant-test.ts 断言版本、静态目录、启动补齐和缓存名称，service-spawn-smoke.ts 验证第 4 条的存活、无脚本及停止，另需实际使用浏览器资源验证。
6. 原版只提供 Static，主页指向 GitHub releases，FlyEnv 目录 app=qdrant，macOS 预编译 qdrant-<version>.tar.gz。核对真实 URL、缓存、发布方摘要、版本、安装后可执行、下载取消、失败重试、跨页终态和安装刷新。删除的确认、身份复核、停服、备注和选择回退复用公共流程，保留数据库。无 Homebrew 或 MacPorts 入口。

## 本轮状态

[独立前审](../reviews/qdrant-pre.md)后，已接入五页、[服务后端](../evidence/macos/qdrant-backend.md)、[受管安装](../evidence/macos/qdrant-static.md)与[普通窗口](../evidence/macos/qdrant-window.md)。服务与传输分别由模块和公共 Transfer 持有，前者按世代和程序身份处理换代及回收，后者按受管根、版本和下载任务跟踪终态。已初始化的库不自动移除，未登记的旧数据尚不能接管。继续核对共有交互、旧数据、客户端完整下载和外部消费者。

## 单目标增量

起点 a95ca47a，原版 c39c72df。两条行为均为 DELTA。沿用 5697a397 的双版本服务与缓存安装证据。增量前审见 [Q1–8](../reviews/qdrant-delta-pre.md)。先补 Q3 完整下载和 Q8，再补 Q6 旧库登记及 Q1/2/5/7 消费者。登记由 QdrantModule 在 operation 和 files 锁内完成，确认绑定程序、配置、peer 和目录身份。离页销毁确认，不代用户启动。失败无覆盖，重试重新预览。
