# PHP-FPM 与安装行

- 可扫描确认的 PHP-FPM 按完整程序身份拥有私有 ini、pool 配置、日志、PID 和 FastCGI socket。实际原版证据见 [前审](../reviews/php-fpm-pre.md)。
- 正常 PHP 与 PHP-FPM 入口共用安装表和服务，显式操作一行不会改变对其他安装的偏好和进程。
- 配置后端以实际 PHP-FPM 检查拒绝无效 pool，保存绑定文档 revision，异步重启只针对写入前的实际实例。真实 FastCGI 检查对应配置和运行身份。
- PHP 项目、邻接工具、站点连接、扩展、包管理及其他平台分别登记验收。
