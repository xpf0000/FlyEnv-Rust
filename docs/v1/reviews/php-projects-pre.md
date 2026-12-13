# PHP 项目独立前审

php_projects_pre 在未见主清单时从 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 追到实际项目、进程、侧栏和目录授权入口，运行三项回归并拍摄[原版十图](../evidence/macos/original/php-projects/measurements.md)。[PHPJ1–5](../modules/php-projects.md) 复审通过。

- PHPJ1–3 首次核对通过。绑定只取启用的 CLI，系统模式仍可选，快编和完整编辑共享端口及目录规则。
- PHPJ4 补充在终端运行服务和打开项目目录的区别，项目环境、复制路径、存在配置时可打开文件。普通模式用本次启动返回的 PID，交互终端不能用旧 PID 猜测运行状态。
- PHPJ5 核对 Aside/Index.vue、LanguageProjects/ASide.vue、StartupGroupRuntime 与 StartupGroupRunner，修正侧栏及托盘聚合与启动组逐项运行之间的区别。按 ID 与目录复核启动组成员，保留顺序和失败策略。
- 复审只确认实现边界和验收输入。新版程序与系统行为另验。
