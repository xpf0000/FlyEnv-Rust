# Nginx 命名启动组

macOS arm64。python3 -B tests/ui/verify-nginx-group.py 从 AppKit 创建真实命名组，按成员路径检查 ps、PID 文件、偏好和停止，9 段成功。此前导航虚拟化未滚到目标、一次会话断开、编辑器未挂载，分别补滚动、在无构建变动时观察与等待控件。node --experimental-transform-types tests/architecture/nginx-groups.mjs 以真实 GroupModel 和 serviceTargets、隔离控制器和失败成员补验重复 start 与失败分支，退出 0。678 为模型值。托盘与全局开关不在这两条命名组断言内，另见 aside。

PARITY module.nginx nginx.goal.group nginx.goal.group.forward fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 组首成员抛错，允许继续时 Nginx 仍启动，结果分别为 failed、started。

PARITY module.nginx nginx.goal.group nginx.goal.group.reverse fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 再次请求组启动仍返回整体失败，成员结果 failed、skipped，未回滚已启动的 Nginx。

PARITY module.nginx nginx.goal.group-selection nginx.goal.group-selection.forward fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 实窗从偏好 A 冷启 B 得 25477，直接切 A 得 25540，按组切 B 得 25585，停后偏好为 B。

PARITY module.nginx nginx.goal.group-selection nginx.goal.group-selection.reverse fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 同一成员重复启动走 skipped，控制器只调用一次 start，测试 PID 678 不变。
