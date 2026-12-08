# A0 原有实现与改动边界

基准为 FlyEnv-Rust `679d43e`。它与发布 PoC 的业务源码相同，此后的开发说明和忽略规则未改变运行时。原版 FlyEnv 本机 `master` 为 `c39c72d`，工作树干净。重构使用独立本地分支 `refactor/architecture-foundation`。接手时目标仓库唯一未跟踪文件是用户提供的本轮任务书。

| 起点（基线文件） | 实际调用、所有者和待拆边界 |
|---|---|
| App.tsx → src/FlyEnv.tsx | 窗口与系统 quit 共用 requestExit。FlyEnv 同时组装设置、Nginx 五页和侧栏，用业务 ID 判定开关和退出；还拥有计时器、隐藏包会话、通知框。路由、注册与业务资源需要分开。 |
| navigation.ts、ui.tsx、i18n.ts、theme.json、preferences.ts | 71 个软件和工具条目、17 个分组。样式、控件和双语回退可复用。保留平台过滤、源顺序、折叠宽度和 testID。 |
| store.ts、NginxService.tsx | 模块级 signals 同时保存服务状态、已选路径和全应用通知。服务轮询用 revision 防止旧查询覆盖新操作；详情草稿和筛选归视图。 |
| Versions.tsx、bridge.ts | 视图负责注册快照监听、触发下载、安装完成刷新。静态 catalog、transfer 在 TS 模块中共享，操作中的 mutating 却随页面卸载。请求只传目录返回的 version。 |
| Files.tsx | 配置 revision 和 draft 是单例，离开标签仍可恢复。指令表单仅识别 http 直属指令；Editor 工具、搜索与日志视图可以由多个软件使用。日志单次 64 KiB，显示尾部有界。 |
| Terminal.tsx、crates/terminal | UI 自行构造 brew 标题和 action key，底层 PTY 同时保存 brew 安装互斥和登录环境。隐藏面板保留进程，close 才回收。 |
| ext/flyenv-native | request 将 JSON 移交工作线程，watchDownload 在 CallCx 内取得并发送变更。全局 Mutex 中保存 Nginx 实例，应用与模块偏好也都在扩展内。 |
| crates/nginx | scan 解析二进制版本并记住可信候选；service 管理本实例的前台进程及看护管道；download 将流传输、发布源校验、目录发布和模块规则混合；files/ archive 同时包含跨模块原语。Nginx::dispatch 第二次按字符串解释参数。 |

既有依赖为 flyenv-native → flyenv-nginx、flyenv-terminal；terminal 的 nsh-base 只参与测试 VT 渲染。完整依赖白名单检查将区分生产依赖与测试。业务边界现状与下一步职责详见[目标架构](TARGET-ARCHITECTURE.md)。

## 兼容清单

- settings.get/save 读写根下 settings.json 中的 locale/theme/accent；nginxPreferences.get/save 对应 nginx-preferences.json 的 dirs/notes/selected。两个文件独立、同目录临时文件替换。旧路径、序列化字段和权限语义需回归。
- nginx.scan/status/start/stop/restart/check 操作同一个隔离的 nginx 根。读取外部已安装程序只作二进制候选；管理的配置在 common/conf、日志在 common/logs、安装在 packages。根目录的标记、锁、链接和文件归属检查须覆盖打开与删除两端。
- nginx.catalog/download/downloadStatus/cancel/uninstall 区分传输、核验、安装和发布。卸载需确认，只删除属于本模块的安装；版本工作目录不会替代原 FlyEnv 数据。
- nginx.configRead/configSave/logs/logClear 保留 revision 冲突、BOM/换行和权限，read 游标保留文件身份、偏移及边界摘要。日志轮转和同 inode 截断均应可识别。
- terminal.open/read/write/resize/close/closeAll 通过 id 与 key 操作受管理会话；bytes 按游标读取，先 drain 再认定结束。普通 shell、查询、安装、卸载的选择和确认迁移到受信应用提供者。
