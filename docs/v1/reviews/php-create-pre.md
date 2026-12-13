# PHP 新建项目独立前审

php_new_pre 未读主清单时独立提取 c39c72df 的 PHP、Host、XTerm 和目录处理行为，核对历史与当前原版回归。[原版截图、实测记录和边界](../evidence/macos/original/php-create/measurements.md)覆盖两个入口、四种选择、关闭重挂、取消、移动失败与重试、成功建站参数。控制器与目录独立回归通过。完整 renderer-operation-boundaries-test.ts 另有 NTP 插件断言失败。

[PHPN1–6](../modules/php-create.md) 逐项复核通过。补明三个版本选择器都能过滤、两类选项标签与实际值的区别，并把清除按钮单列待验。继承实际 CodeIgniter 回传和版本组合，修正原版把可执行文件前置到 PATH、非零退出可能等待不结束、嵌套目录覆盖等问题。真实 Composer、站点和外部跳转另验，未将隔离 IPC 计为真实安装。
