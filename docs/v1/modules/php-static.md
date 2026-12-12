# macOS PHP 预编译发行

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。主审核对 fork/module/{Base/index.ts:715,Php/index.ts:494–665}、render/{util/Brew,core/Module/Module,core/Module/ModuleStaticItem}.ts、staticVersionDel、ManagedVersionDirectory 与 [原版两入口实拍](../evidence/macos/original/php-catalog/measurements.md)。比照 Composer 的 Versions、受管删除和 Nginx 的 API。以下仅适配原版预编译来源，不自行构建。

| ID | 输入、所有者与验收 |
|---|---|
| PHS1 | PHP 两入口共用 Static。POST https://api.one-env.com/api/version/fetch，app=php、os=mac、arch=arm 或 x86，30 秒，沿用现有网络设置。data 含 version、mVersion、url。非空列表按 PHP 与架构持久缓存一小时，命中仍重查行对应包和 FPM，不能以其他路径同版本替代。合并在途请求，按前三段数值降序。接口失败可重试，避免缓存空结果。 |
| PHS2 | Static 列名 PHP-版本、链接悬停和复制 FPM URL、进度、版本、已安装与操作。表头及行高 59 点，有加载和空结果。跨页保留任务，安装按钮禁重入，刷新沿用相同 URL、版本、bin 对应状态。沿用现有取消及关闭回收。 |
| PHS3 | 版本限定来自受信目录。FPM URL 只将 -fpm- 替换成 -cli- 取得 CLI。缓存 static-php-版本.tar.gz、static-php-版本-cli.tar.gz，前者对应原版 downloaded。双缓存成功才离线安装，缺失或坏包并行重取，进度取两路均值四舍五入。失败不发布，保留成功缓存。复用 Transfer 锁、取消与原子发布至模块私有 packages/static-php-版本/sbin/php-fpm 和 bin/php。原版吞解包错误且 IPC 正常返回即置已安装，改为真验双文件、同版本与可执行，记录来源摘要。 |
| PHS4 | 只扫描已发布可验证包，沿用 FPM -n -v 指纹缓存、CLI 选择、系列与路径隔离。验证 FastCGI、同号外部路径、停服、重装保留 ini 和站点。站点按系列、模板、错误日志、禁用函数和扩展是 PHT5 与站点独立消费者。双包缺 php-config 时只显示已装扩展，不引入编译。 |
| PHS5 | 首层 Finder 显示路径，仅受管包可二次精确输入 Force Delete。重验收据、真实目录和设备/inode、符号链接、二进制身份。与启动和安装互斥，按精确 bin 停服，失败保留。仅删除该受管目录，保留缓存、配置和站点。清理备注、选择并刷新安装与 Static。后处理失败单独报告，不重放删除。 |

历史 cbfdd104、a9fe07d5 后的 043533fa:scripts/version-manager-{online-cache,static-installed-sync}-test.ts 和 bin-version-cache-test.ts（885e2c2b 删除），当前 63e1377a 的 version-delete、version-delete-ui、9a80af44 的 homebrew-upgrade-php-stop、06df2f1e 与 84a1a1f5 的 php-loaded-extensions-test.ts。原版读取失败仍保持单行旧状态，其余行继续。实查 arm 接口返回 6 行，8.4.23 两条 dl.static-php.dev 链接均 HTTP 200，归档各只有一个文件。待验 Rust 真实入口。
