# macOS PHP 双入口、文件和运行池

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先查[两个入口](original/php-service/measurements.md)、[禁用函数](original/php-disable/measurements.md)和[常用设置](original/php-common/measurements.md)。环境为 arm64。FLYENV_TEST_FPM 和 FLYENV_TEST_FPM_2 分别为已有 8.3.32、8.4.23 的 sbin/php-fpm，旁边有对应 bin/php。使用新 HOME 和私有数据根。另用 cp -c 复制两组程序到临时目录完整复拍，退出后清除副本。

```sh
python3 -B tests/ui/verify-php-fpm.py --fpm "$FLYENV_TEST_FPM" "$FLYENV_TEST_FPM_2" --screenshots-dir "$output"
python3 -B tests/ui/verify-php-hide.py --fpm "$FLYENV_TEST_FPM" "$FLYENV_TEST_FPM_2"
cargo test --locked --offline -p flyenv-application --test php_fpm
cargo test --locked --offline -p flyenv-application --test wire --test php_packages --test mongodb_packages
node --experimental-transform-types tests/architecture/php-visibility.mjs
node --experimental-transform-types tests/architecture/php-ini.mjs
nsh test tests/ui/PhpService.test.tsx --target macos
nsh test tests/ui/PhpDisabled.test.tsx --target macos
```

- PHT1–6 真实 1200×800 窗口先选 8.3，再从 [FPM 双行](php-entry/php-fpm-running.png)启动两个独立 FastCGI 服务。[PHP 菜单](php-entry/php-menu.png)选择非当前 8.4 的 ini。保存后只有 8.4 的 PID 改变，实际返回 125M。独立隐藏测试中隐藏 PHP 保留两个 PID，恢复 PHP 再隐藏 PHP-FPM，两 PID 均退出，偏好落盘，PHP 两行仍可选。项目和扩展另验。[版本来源](php-versions.md)
- PHI1–2 [错误日志](php-entry/php-error.png)、FPM 和空慢日志已分别等待实际编辑器和可用操作，普通应用测试三项通过，含未配置、外部和跨行路径、符号链接、轮转后清空保护。真实 HTTP 和 TLS 另跑，见[运行记录](php-versions.md)。
- PHI3–4 初版嵌套返回丢失搜索和勾选，修复后[返回](php-entry/php-disable-return.png)保留 exec，保存只改变 8.4 的实际文件，两 PID 均不变。中英文独立组件 4/4 通过。[新增校验](php-entry/en-php-disable-invalid.png) · [中文深色](php-entry/zh-php-disable.png)。服务行组件 3/3 通过。[英文菜单](php-entry/cli-menu.png)和[中文菜单](php-entry/fpm-dark-menu.png)使用完整菜单样本，只验证布局。
- PHC1–4 停止 8.3 后从 [常用设置](php-entry/php-common.png)修改内存为 126M，立即保存，8.4 新进程返回 126M，8.3 保持停止，原 exec 保留。跨入口重开仍为常用模式，[FPM 文件](php-entry/php-fpm-conf.png)独立显示源码。检查 CA 与原版 macOS 模板逐字节一致，已有文件保留，软链接拒绝。原版模板截至 2021 年 10 月，只复制到私有 php/CA，不更改系统信任。NSH 原生单选文件可指定起始目录，未提供强制显示隐藏文件选项，系统面板操作待验。

`nsh test tests/ui/PhpCommon.test.tsx --target macos` 三项通过。与原版同样的两份配置，测试先通过实际 combobox 角色核对禁用状态，打开下拉并选择 Off，立即保存 240M。取消文件选择保持默认值，含空格的路径写入一层引号，导入或卸载后的旧选择不改变草稿。[英文](php-entry/en-php-common.png) · [选择](php-entry/en-php-common-select.png) · [中文](php-entry/zh-php-common.png) · [文件选择后](php-entry/zh-php-common-bottom.png)

本轮格式、架构自测与运行时、线协议自测、TypeScript、NSH 检查、core/ php/ application 三包全部目标 Clippy 严格检查通过。迁移脚本 7 项自测通过。全仓 ohmyrust audit 仍有 91 错误、69 警告，未通过，未通过修改生成宿主规避。
