# 保存反馈与全局 Toast

起点 d5284d110d6307f6e1fe0fa521a3e3749574e8e0，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。用户指出保存成功仍在右下角，并要求检查其余提示。原版 src/render/components/Conf/setup.ts 的 saveConfig 和 saveCustom 仅在写入成功后调用 MessageSuccess(base.success)，没有路径。

## 入口和边界

原有三处直接渲染 Toast。主窗按 key 和详情分流，导致 saved、copied 及普通 fail 等落在右下角。Node.js 包管理抽屉又镜像了本抽屉触发的反馈。当前只由 MessageLayer 渲染，每个窗口最内层已挂载的提示宿主负责显示。主窗和两个抽屉复用同一套样式、关闭按钮及进出动画。活动记录、表单校验、确认框、日志和内联任务状态仍保留原位置。

- Nginx 普通保存和另存使用同一个无详情的保存事件。Toast 按原版显示成功，活动记录保留保存语义。其他调用者显式提供的路径、任务输出和错误详情仍可选取。
- notify 与 pendingNotice 保留单项替换、事件身份、定时器与最多 60 条历史。独立任务的 messageError 和 messagePending 保留各自计时和关闭行为。并发任务与当前提示同层排列，关闭旧任务不会清掉替换后的消息。
- 原有 ToastMotion 负责退场与回收。普通成功 4 秒、普通错误 12 秒、任务错误 3 秒以及任务处理中保持到显式关闭的规则未改。未改保存、重启或文件访问权限。

## 2026-12-23 macOS arm64 验证

代码 99191fd4。前审 /root/pre 从固定原版核实普通保存与另存的反馈。修复前同一用例找不到顶部成功提示。修复后 [保存实测截图](save-toast.png) 显示顶部居中 Success，窗口右下方无消息。生产源码仅 MessageLayer 使用 Toast 控件。

- `nsh check`、`python3 scripts/check-architecture.py` 通过。`nsh test tests/core/Notification.test.tsx --target macos` 两例通过，覆盖替换、并发、独立关闭、错误详情、历史上限及语言切换。
- `python3 -Bu tests/ui/verify-nginx-common.py save2.png` 通过，包含无效输入、草稿、精确文件内容和顶部提示位置。实际窗口宽 1200，提示中心横坐标 600，纵向起点 16。
- `python3 -Bu tests/ui/verify-nginx-log-errors.py --motion` 通过，只读清空失败、重试、动画、自动退出和两份日志隔离均已验证。
- `python3 -Bu -c 'import runpy; runpy.run_path("tests/ui/verify-config-restart.py")["run"]("nginx")'` 通过。初次高频请求将验证记录挤出可见区，已等待服务可操作并将 Nginx 请求间隔调为 600 ms。快捷键保存后离开编辑器，进程从 27492 换到 27514，磁盘内容、HTTP 响应和日志中的验证请求均符合预期。
- `python3 -Bu tests/ui/verify-node-updates.py --screenshots-dir "$W/snode" --lang en` 与 `python3 -Bu tests/ui/verify-mysql.py "$W/smytoast" --scenario toast --mysql /opt/homebrew/opt/mysql@8.0/bin/mysqld` 通过。W 为临时输出目录。抽屉冲突和启动失败使用统一错误样式。未执行写入系统剪贴板的 Node.js 复制场景。
- 使用独立临时数据和 macOS 开发宿主。未重新打包，未验证 Windows 或 Linux。
