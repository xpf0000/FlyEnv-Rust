# PHP-FPM 与安装行

- 可扫描确认的 PHP-FPM 按完整程序身份拥有私有 ini、pool 配置、日志、PID 和 FastCGI socket。实际原版证据见 [前审](../reviews/php-fpm-pre.md)。
- 正常 PHP 与 PHP-FPM 入口共用安装表和服务，显式操作一行不会改变对其他安装的偏好和进程。
- 配置后端以实际 PHP-FPM 检查拒绝无效 pool，保存绑定文档 revision，异步重启只针对写入前的实际实例。真实 FastCGI 检查对应配置和运行身份。
- macOS 的成功启动和重启将当前池的私有 FastCGI 端点发布到 Nginx 通用 include，手写站点可直接引用。历史模板保留原有指令，自定义文件保留原字节。写入失败有错误回执，已运行的池仍可控制。[实测](../evidence/macos/php-goal-final/README.md#php-fpm-通用-nginx-include-实测)
- PHP 项目、邻接工具、站点连接、扩展、包管理及其他平台分别登记验收。

### Homebrew PHP 开发版扫描

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 Php/index.ts allInstalledVersions 与 util/Version.ts 读取 php-fpm -n -v 的数字版本，8c2ca88b 已接受连字符边界。Rust 起点 793c0b0c920765683e463c1531a9408cc0525482 的工作区已有包管理改动，扫描仍将整个 8.7.0-dev 交给数字校验。独立前审 phpdev 确认应显示 8.7.0。沿用成功退出、stdout 的 PHP FPM 标识及数字段校验，仅在 PHP 版本字段截取连字符之前的部分，扫描缓存规则升为 2。原版对其他输出的宽松匹配未引入，安装路径及配置归属不变。

macOS arm64 回归命令为 `cargo test --locked -p flyenv-application --test php_fpm`。scan_extracts_numeric_fpm_version_before_a_hyphen 修复前失败，覆盖 8.7.0-dev 和无效的 8.7.bad-dev。实机复测使用 Homebrew php@8.7/8.7.0_1 的 sbin/php-fpm，进入 PHP 与 PHP-FPM 服务表刷新，检查数字版本和原路径。未执行包写入。
