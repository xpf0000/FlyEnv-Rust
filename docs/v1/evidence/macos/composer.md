# PHP → Composer，macOS arm64

基于 ab8bd1f。先核对[原版和测量](original/composer/measurements.md)，再在 App.tsx 的 1200×800 英文浅色窗口实测。使用私有 HOME、FLYENV_POC_HOME、FLYENV_DATA_ROOT 和 PHP 8.3.32、8.4.23 的临时副本。脚本固定外部 PHAR 摘要，未修改用户终端、服务和本机软件包。

~~~sh
python3 -B tests/ui/verify-composer.py --php PHP8332 PHP8423 \
  --phar PHAR287 PHAR279 --empty-start --release 2.11.4 --screenshots-dir OUTPUT
python3 -B tests/ui/verify-maven-installed.py --maven MVN3 MVN4 --java-home JDK21 --screenshots-dir OUTPUT
cargo test --locked --offline -p flyenv-application --test composer_discovery --test composer_alias
cargo test --locked --offline -p flyenv-composer --lib releases::tests -- --include-ignored --nocapture
~~~

- 空安装进入 Homebrew 后在外部放入两份 PHAR，切回 Local。修订前 30 秒仍为空，修订后约半秒两行出现。验证[蓝色受管勾与已有 PATH 的橙勾](composer/composer-local.png)、[菜单](composer/composer-menu.png)、空列表和过滤选择，脚本检查仅生成 composer 槽。Homebrew 是可控只读夹具，验证[目录行](composer/composer-brew.png)及切换保留，未执行包变更。
- [系统选项](composer/composer-alias-system.png)、[选择列表](composer/composer-alias-options.png)、[新增](composer/composer-alias-add.png)、[列表](composer/composer-alias-list.png)与[重开编辑](composer/composer-alias-edit.png)。执行 composer-default -V 得到 2.8.7 / PHP 8.3.32，composer84 为 2.8.7 / PHP 8.4.23，重开改回默认后为 8.3.32。权限改为 0644 的第二份 PHAR 仍可绑定 8.4.23，执行 composer-readable 确认为 2.7.9 / PHP 8.4.23。无解释器直接执行由 Rust 拒绝。另一次重开时测试误将已登记命令先移走再放回，旧修订提交被拒，编辑器仍在。正常重开保留外部文件的流程单独通过。
- 实际 POST 目录得到 10 行。[下载前](composer/composer-static.png)与[安装后](composer/composer-installed.png)核对 2.11.4。运行 composer -V 得到 2.11.4 / PHP 8.3.32，Local 出现私有安装。取消卸载仍在，确认 Force Delete 后消失，两外部文件仍在。Rust 联网测试组 3/3，含中止、重试、无效签名、缓存受损重下、归属及版本复核。下载 3846884 字节，SHA256 564e8ef1c09f08d3e3244b652e61379ee5153a8ea014debce0490ac9f81ec8de。签名以发行方 releases.pub 对应公钥做 RSA/SHA384 校验。没有执行安装脚本。共享归档及目录回归 26 项通过，独立 Qdrant 控制台联网项未跑。
- Maven 3.9.13 和 4.0.0-rc-5 使用 JDK 21，两个窗口复验选择保留和真实 MacPorts 只读目录。[Local](composer/maven-installed.png) · [MacPorts](composer/maven-macports.png)。SDKMAN 与 Static 另见 [Maven](maven-installed.md)。
- PHAR 权限、假冒受管链接、扫描缓存和命令锁见[后审](../../reviews/composer-post.md)。联机目录版本与临时路径不同于原版固定截图。保留独立确认和隔离配置提示。PHP 顶层标签、目录选择器、备注四元键、Finder 选中 CLI、代理及 BU1–8 和 CP9 均未在这里验收。
