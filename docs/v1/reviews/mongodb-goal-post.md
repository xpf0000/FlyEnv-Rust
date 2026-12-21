# MongoDB macOS arm64 独立后审

审查者 /root/post。依据[增量前审](mongodb-goal-pre.md)、FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c（master 干净）、Rust aefb6185 至 20cd66c8 和后续验证脚本。核对[验收记录](../evidence/macos/mongodb-goal/README.md)和实际脚本、输出。未重跑实施者的用例。范围排除并行的升级和工具改动，当前窗口包含本机已有的共享样式与版本表改动。

## 发现与处置

1. 组内换版原先始终使用绑定命令，绕过服务表选择更新。原版 Module.ts 的 onItemStart 在前置停止成功后更新选择。修订后 StartupTargets 仅对显式支持切换的模块、已有不同 PID 所属版本时复用表格路径，成功才更新。冷启动沿用[启动组实机约定](../evidence/macos/startup-group-page.md)，允许组成员与持久偏好不同。停止仍绑定成员。其他模块维持拒绝跨版本。
2. 同系列重启最初跳过数据归属检查。service.rs 停止前现先校验旧 PID 收据和数据根标记，避免遍历写入中的数据树。新系列已有目录仍预检，实际启动再完整检查。非法配置、外部端口与失效归属应在停止面板及数据库前拒绝。MCP lifecycle 有独立的先停再启流程，桌面预检结论不外推至该入口。
3. 服务行停止最初走忽略 bin 的 stop。窗口状态滞后于外部切换时可能误停新实例。18fd19c0 启用 bindRowStop 后调用 stopVersion。真实 Rust 回归验证旧 bin 无法停止新实例，AppKit 正常行停止通过。

4. 启动组进入另一版本日志时需要重新绑定编辑器。20cd66c8 以 ServerLog 组件在条件分支中挂载，复核换版后的组卡、选中行、端口、配置及实际启动日志截图。

## 同状态对照

逐对查看[原版](../evidence/macos/original/mongodb-goal/)和[正式 App.tsx](../evidence/macos/mongodb-goal/)的 1200×800 英文浅色、800×600 中文深色窗口。7.0 选中、8.2 在上，七列顺序、四页切换、配置五个操作、单日志三个操作和 MacPorts 6.0.7 安装行相符。原版探针留空侧栏、固定 isInEnv 返回 false、编辑器强制 vs-dark。新版有真实侧栏和环境标记，编辑器随主题，折叠标记及语法色有差异。未把原版夹具视为系统运行证据。

## 逐项复核

- mongodb.installed-and-service。原版 Mongodb/index.ts 与 Config、Logs 使用 major.minor 分文件。Rust 附加 bin、版本及 revision，VersionDocuments 的 fileCard 和重载提示按需启用。轮转后过期清空被拒绝。旧版不允许操作另一行的截图不沿用。通过。实机 switch 回归 4/4，包括标记篡改、目标端口占用、同端口切换和旧行拒绝。AppKit 复开保留独立备注、双版本数据及日志，清空取消保留原文，确认后文件为空。
- mongodb.managed-yaml。原版将配置直接传入 mongod，Rust 只序列化已校验字段，保留私有 Unix 套接字与进程路径。核对 80347f51 两版真实 mongosh 的 getCmdLineOpts、未认证读取错误 13、复制集名称和无效写入保持原文。通过。未测试建用户或初始化集群。
- mongodb.package-sources。原版 brew 搜索 community 和 enterprise，Port 按 mongodb 加数字并判断 bin/sbin 是否存在。版本页选用相应存在性策略。通过。初次包用例因登录 shell 重排 PATH 未通过，隔离 HOME、ZDOTDIR 和 Cellar 后注册动作回归 1/1，AppKit controlled 与 system 均通过。受控夹具只证明交互及命令，系统只读查询看到 MacPorts 6.0.7 和 Homebrew 未信任 tap 的诊断。未对系统执行安装或卸载。
- mongodb.dbgate。原版 Index.vue 的运行中插槽接模块级控制器。按钮卸载只终止自身 Node 状态回填，模块释放作废结果，打开前再次比对数据库 PID。单日志页面保留服务器日志，三种面板日志继续由独立接口提供。组件探针的离页、单请求、手动关闭、迟到结果和释放通过，AppKit 外来 PID 拒绝且不改写通过。在线首测常驻提示覆盖顶部标签，等待配置编辑器超时，复测通过。关闭通知后切到配置再返回，按钮仍禁用，通知不重现。实际 DbGate PID 48034 在 3000 监听，未认证请求返回 401。停止数据库后面板 PID 文件消失且端口关闭。
- mongodb.consumers。MCPContextResolver.ts:809 固定默认端口。ServiceProvider 新增默认空的 TCP 查询，已有套接字逻辑优先。MongoDB 核对运行 bin、generation、PID 和子进程，使用启动快照。停止态沿用默认值。MCP 数据库原有两个测试通过。核对启动组 8.2 切 7.0 的 PID、端口释放、持久选择及页面断言，PATH 和别名操作、MCP 已保存未应用端口与停止默认、文件映射和隐藏后托盘停止实机记录。冷启动端口 52525，未应用编辑为 52601。热切换由 PID 38838 转到 40013，旧端口 52680 释放，新端口 52678。通过。

**APPROVED**。以上五项在 macOS arm64 本轮范围通过。三项归属与切换问题已关闭，无未解决的阻塞或高优先级发现。Windows、Linux 与发行集成未验。
