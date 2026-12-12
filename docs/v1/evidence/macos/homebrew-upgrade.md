# macOS Homebrew 更新与旧版本清理

macOS arm64。固定原版 c39c72d，[行为清单](../../modules/homebrew-upgrade.md)与[原版测量及重放](original/homebrew-upgrade/measurements.md)。开发基线 265d6a9。仅真实管理器的读取及预览使用系统安装。所有命令写入、故障和停服实验使用临时数据与私有 Cellar。

## 真实软件与受控命令

- 真实 Homebrew 使用私有 HOME 和本机 API 缓存的写时复制副本。nginx.packageCatalog 与 nginx.brewUpdates 一致识别 1.27.5，目标 1.31.11。nginx.brewPrepare 查询已装依赖并返回 1 个目录，无受管服务。没有确认执行。
- 两个真实 PHP-FPM 8.4.23 池使用私有数据和各自的可执行副本。受控 brew 声明一个池是 nginx 的反向依赖，另一个不相关。跨 Cellar 清理选项会被另一个池阻止。无效终端尺寸、换代和重放均不触发更新。有效确认后，脚本在真实 PTY 内检查已停的目标 PID 与仍在运行的另一 PID，再读入 y。无自动重启。模块另测错 PID、错路径、同 PID 不同代次、失效根、旧 PID 文件及另一池 FastCGI 仍可用。
- 受控 Composer 测试覆盖指定管理器变化、跨模块、错误指纹和多余字段、未确认、重复收据、过期预览、清理时 Cellar 路径变化、最后一步取消和过期清理。清理仅重查选中配方，不做搜索或全量依赖查询。升级取消保留时检测到原有用户环境值 user-setting，手动清理得到 1。测试命令没有调用系统 brew 变更。

~~~sh
cargo test --locked --offline -p flyenv-application --test homebrew_upgrade installed_nginx_metadata -- --ignored --nocapture
cargo test --locked --offline -p flyenv-application --test homebrew_upgrade
FLYENV_TEST_PHP_FPM=FPM_BIN cargo test --locked --offline -p flyenv-application --test homebrew_upgrade_php -- --ignored --nocapture
FLYENV_TEST_PHP_FPM=FPM_BIN cargo test --locked --offline -p flyenv-php -- --include-ignored --test-threads=1
cargo test --locked --offline -p flyenv-core --lib package_manager::
cargo test --locked --offline -p flyenv-platform --lib catalog_output_limit
cargo test --locked --offline -p flyenv-terminal
node --experimental-transform-types tests/architecture/homebrew-updates.mjs
~~~

## 正常窗口

运行 python3 -B tests/ui/verify-homebrew-upgrade.py --screenshots-dir OUTPUT。1200×800 英文，正常 App.tsx → PHP → Composer → Homebrew。命令边界由 tests/fixtures/server-catalog/upgrade.py 提供两个已安装的版本，实际 NSH 界面、命令解析、目录、收据、守卫、终端与刷新均走生产实现。

1. [更新与清理](homebrew-upgrade/catalog.png)、[确认默认保留](homebrew-upgrade/preview.png)、[取消保留](homebrew-upgrade/automatic-cleanup.png)和[清理确认](homebrew-upgrade/cleanup.png)。两次取消均无提交。
2. 重开保留选项恢复默认。确认后进入[终端](homebrew-upgrade/terminal.png)，切到 Local 再[回到 Homebrew](homebrew-upgrade/reattached.png)。首次实测未收到键盘输入。修复页签按钮抢焦点后，真实 PTY 收到 y 和回车，升级一次。[成功](homebrew-upgrade/success.png)后，更新链接消失，仍可清理。
3. 清理运行中取消，返回表格。第二次清理[返回 7](homebrew-upgrade/failed.png)，显示结果并刷新。第三次成功，[仅剩 2.8.7](homebrew-upgrade/cleaned.png)。核对完整参数和环境，升级一次，清理三次。
4. 控制器回归覆盖先取消后收到终端 ID、一次 Ctrl+C、65536 字符尾部重挂、尺寸与键盘输入顺序、两个独立刷新及未取得结果禁止重放。

PHP 主页与 PHP-FPM 父页签、PHP 专属跨源冲突、扩展安装后复制和扩展清理另验。上面未实际写入本机软件目录，不能据此判定系统更新成功。

在[刷新状态](homebrew-upgrade/refreshing.png)断言取消不可用。另一次复测从 Composer 的成功终端切到首次打开的 Nginx 版本页。修订前关闭终端后显示 No matching packages，30 秒无查询。改为仅跳过任务所属模块的重复查询后，[Nginx 直接显示配方](homebrew-upgrade/nginx-first.png)。脚本断言 Composer 首次加载和退出后各一次基础查询、Nginx 一次。见[实际调用顺序](homebrew-upgrade/calls.log)和[实际提交](homebrew-upgrade/mutations.log)。

## 组件与边界

- macOS AppKit 运行 nsh test tests/ui/PackageCatalogUpgrade.test.tsx --target macos 10/10，BrewUpgradeDialog.test.tsx 5/5，原 PackageCatalog.test.tsx 5/5。复拍将两份测试的 screenshots 常量设为隔离输出目录。包括[英文](homebrew-upgrade/php-outdated.png)、[深色](homebrew-upgrade/php-outdated-zh-dark.png)、[来源异常与部分失败](homebrew-upgrade/php-identity.png)、[多版本清理](homebrew-upgrade/php-cleanup.png)及[中文清理](homebrew-upgrade/php-cleanup-zh-dark.png)。弹窗对照[默认](homebrew-upgrade/php-confirm.png)、[展开](homebrew-upgrade/php-expanded.png)和[深色展开](homebrew-upgrade/php-expanded-zh-dark.png)。以上 PHP 数据来自控件夹具，未把通用组件验收算作正式 PHP 主包。
- 核心测试 31 项、终端 15 项和平台输出上限 1 项通过。提前取消和预留命名空间曾分别复现错误进入执行闭包和同名终端抢占。现在即使桥接先送取消也能阻止进入，停服前预留真实终端和会话键，独立 shell 仍能使用。相同全名但依赖不同的重复记录由忽略第二项改为拒绝。工作线程丢失从可重试改为未知且继续互斥。
- 原始数据和用户环境互相隔离。审查与差异见[独立后审](../../reviews/homebrew-upgrade-post.md)。
