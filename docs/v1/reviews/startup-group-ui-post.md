# 启动组原版编辑与原生窗口的同数据验收

macOS arm64。以 c39c72d 的 GroupEditor.vue、StartupGroup 和 StartupGroupCandidate 为原版，在后台 Electron 窗口装入由正常 App.tsx 实际登记的“Local data services”。登记成员为 MongoDB 7.0.34、Redis 7.2.1，保留实际安装路径、成员 ID、颜色与备注。原版使用真实 Element Plus 和 vuedraggable；夹具提供候选和内存保存回执。原生端使用隔离数据根、原生窗口和两个真实服务。此次只对照编辑器内容，原版图显示 Edit，原生图来自创建流程。[资料页](../evidence/macos/original/original-startup-group-information.png) · [原版顺序页](../evidence/macos/original/original-startup-group-order.png) · [原生顺序页](../evidence/macos/startup-group-editor.png)

- **成员、默认与关停通过。** 原生执行真实拖动及顺序菜单，验证最终磁盘顺序和稳定 ID。在原版页面触发 HTML5 DragEvent/DataTransfer，经过 Sortable 的实际处理和点击保存，写出的 ID 正好反序。后台 Electron 的宿主鼠标输入单独未触发 HTML5 拖动；已记录触发方式。两者均显示步骤、两个独立的可拖动成员、上一步和保存。原版有圆形编号和带线步骤，原生使用横向蓝线；原生背景遮罩更浅。此轮不判定像素一致。
- **原生标题栏和显隐通过。** 页面偏好 Redis、MongoDB 8.x 时，指定默认组仍操作 7.x。标题栏启停后验证两者 PID、MongoDB TCP 监听与 Redis PING。运行时于 Settings 取消隐藏，两个服务仍运行；确认后，两者退出、组从侧栏消失，标题栏改为操作可见服务。重新显示可继续使用原组。两次窗口验证了持久化、部分运行、成员停、编辑与删除取消、旧多组排序及未激活用户新增限制。
- **独立测试。** 真实 Rust startup_groups 的存储及两套数据库运行测试 2/2。固定原版 `node_modules/.bin/tsx scripts/startup-group-runner-test.ts` 和新原生模型的 `node --experimental-transform-types tests/architecture/startup-groups.mjs` 均通过，后者使用 Node 22.23.3。模型覆盖失败中断或继续、逆序停止、失效与并发互斥。第一次扩展原生脚本在重启后仍查询旧 PID；改为读取新 PID 后完整测试通过。自动启动、托盘、授权版创建第二组、其他系统仍需单独验收。

复跑先用 `tests/ui/verify-startup-groups.py` 的两个 Redis 和两个 MongoDB 二进制参数，并传 `--original-fixture /tmp/group.json`。再运行 `python3 tests/parity/verify-original-renderer.py --views startup-group --startup-fixture /tmp/group.json --original-checkout ../FlyEnv --screenshots-dir OUTPUT`。[原生实机参数和图](../evidence/macos/startup-group-page.md) · [原版保存回执](../evidence/macos/original/startup-group-renderer.log)
