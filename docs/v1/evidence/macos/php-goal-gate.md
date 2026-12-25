# PHP module gate observations
来源为 macOS arm64 正式 App.tsx、真实 FPM、真实 Nginx、真实 Homebrew 和已登记回归。
PHP_GATE 1a077799 core.entry 正式 App.tsx 从 PHP 侧栏进入后显示五个 PHP 标签，首次进入不点击版本行，服务表回读真实安装对象。
PHP_GATE 1a077799 core.failure 失效 php-fpm 探测返回退出码 9，失败行保留目录入口并隐藏启动和详情，移除程序后提示刷新列表。
PHP_GATE 1a077799 core.scope PHP 与 PHP-FPM 使用独立入口和共享服务表，项目、FPM、版本、Composer 与新建项目在正式入口分开回读。
PHP_GATE 1a077799 ui.frame PHP 侧栏在 800 折叠、1200 展开和深浅主题下通过整窗核对，PHP 与 PHP-FPM 图标实测墨迹框为 44x28 px。
PHP_GATE 1a077799 ui.controls 正式服务表显示 Version、Path、Remark、Env、Alias、Action，FPM 行可访问配置、日志、启动和停止控件。
PHP_GATE 1a077799 ui.extras PHP 主入口显示 Service、Version、Composer、New Project 五个标签，PHP-FPM 入口不显示 Composer 标签。
PHP_GATE 1a077799 interaction.nested 新建项目向导两次取消保持目录和草稿，选择含空格目录后保存并重开读回同一路径。
PHP_GATE 1a077799 files.write FPM 私有 ini 与 pool 保存后由真实 FastCGI 回读，项目目录选择保存后原目录哨兵字节保持。
PHP_GATE 1a077799 files.collision 旧 revision、错误 socket、非法 pool 和占位 socket 均拒绝写入，原文件和运行实例保持。
PHP_GATE 1a077799 panels.native PHP 项目和新建项目均从正式入口打开原生目录面板，取消不写入，选择含空格目录后回读。
PHP_GATE 1a077799 service.direct 正式 PHP-FPM 行启动两套真实 FPM，分别创建私有 PID、pool、socket，并通过 FastCGI 回读版本。
PHP_GATE 1a077799 service.transition 定向重启只改变所点 FPM PID，停止一条释放对应 socket，另一条继续响应 HTTP 和 HTTPS。
PHP_GATE 1a077799 service.consumers PHP、PHP-FPM、经典托盘和现代托盘均能定位同一 PHP 运行对象，项目和服务停止后端口释放。
PHP_GATE 1a077799 messages.error 后台拒绝和失败安装行在正式窗口显示一次错误状态，失败后没有伪造 PID 或成功入口。
PHP_GATE 1a077799 messages.lifetime 取消创建和终端任务关闭后没有发布项目或重复副作用，重开入口可继续读取已有状态。
PHP_GATE 1a077799 installations.first 首次打开安装表未点击版本行，等待扫描后才读取版本和可用操作。
PHP_GATE 1a077799 installations.coexist PHP 8.3.32 与 8.4.23 共存并行运行，两个真实 FPM 使用不同程序、PID、ini 和 socket。
PHP_GATE 1a077799 installations.path 安装行展示完整程序路径和版本，FPM 探测按实际 bin 执行 -n -v，不以宿主 PATH 代替目标程序。
PHP_GATE 1a077799 installations.rows PHP 和 PHP-FPM 表头、两行顺序、运行状态、PID、版本和操作列在展开与折叠窗口中可见。
PHP_GATE 1a077799 versions.catalog PHP Core、shivammathur/php、MacPorts 和 Static 来源按正式版本页展示，冲突行禁用安装并保留来源提示。
PHP_GATE 1a077799 versions.change PHP 8.4.29 真实 Homebrew 安装返回 Exited (0)，CLI 回读 PHP 8.4.29，随后公式清理完成。
PHP_GATE 1a077799 static.initial 静态 PHP 包下载首帧以已收字节显示，未把未知总量直接显示为完成。
PHP_GATE 1a077799 static.partial 静态包受控传输中显示部分进度和对应填充，完成后才显示完整安装结果。
PHP_GATE 1a077799 static.cancel 静态包移除确认可取消，取消后包目录和缓存文件继续存在，确认后才删除目录。
PHP_GATE 1a077799 packages.partial PHP 包查询保留可读行，未知配方不开放安装，失败来源与可用 Core 行分开显示。
PHP_GATE 1a077799 packages.trust Homebrew 单配方信任、内嵌终端安装确认和退出状态均有实际回执，未信任配方失败保持可重试。
PHP_GATE 1a077799 upgrade.preview PHP Homebrew 升级对话框显示稳定版本和依赖预览，取消后没有写入公式或产生 mutations。
PHP_GATE 1a077799 project.runtime PHP 项目真实创建 Laravel 12，四种 PHP 与 Composer 组合均回读 PHP_BINARY、Composer 路径、vendor/autoload.php 和 artisan。
PHP_GATE 1a077799 drawer.overlay PHP 配置和日志抽屉从行内入口打开，返回服务表后所选版本、运行状态和行操作保持。
PHP_GATE 1a077799 config.persist 保存 PHP-FPM ini 的 memory_limit=125M 后重启指定实例，FastCGI 回读新值，另一实例配置和 PID 保持。
PHP_GATE 1a077799 config.effective FPM -t、私有 ini、pool、PID 和 socket 由同一安装绑定，非法配置和错误 socket 写入被拒绝。
PHP_GATE 1a077799 logs.rotate PHP-FPM 行可读取真实日志，空日志与错误日志状态分开显示，冒用日志目标被拒绝。
PHP_GATE 1a077799 tasks.owner 双 FPM、PHP 项目和 Nginx include 使用独立资源，停止一项、迟到结果和应用退出不会影响其它实例。
PHP_GATE 1a077799 tasks.partial Nginx include 发布失败时已启动 PHP 仍继续响应 HTTP/TLS，已完成独立步骤保留。
PHP_GATE 1a077799 terminal.session Composer 和 PHP 项目使用交互式 PTY，关闭或取消不扫描 macOS 子进程身份，不发送额外 PID 信号。
PHP_GATE 1a077799 cache.restart 同根冷暖扫描和显式刷新重新读取 PHP 来源，配置变化触发重探，未变化场景复用已验证缓存。
PHP_GATE 1a077799 wire.contract wire 自检匹配 82 DTO/枚举和 613 模块方法，PHP 专属请求、旧客户端兼容和负例均通过。
