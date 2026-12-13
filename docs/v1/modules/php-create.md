# macOS PHP 新建项目

PHT8 独立工作包。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。已查 PHP/{Index,CreateProject}.vue、Host/{Index,Edit}.vue、Host/CreateProject/{new.vue,php.vue,phpCreate.vue,version.ts,project.ts,PhpProjectCreateController.ts}、fork/module/Project、NodePTY、accccd29、dc960fa0、043533fa 的目录回归和 renderer-operation-boundaries-test.ts。以[原版十八图和操作记录](../evidence/macos/original/php-create/measurements.md)为准。无建站、安装或软件构建副作用的原版测量独立复跑。仅在原版最小宽度以上比较。

| ID | 用户操作、边界与验收 |
|---|---|
| PHPN1 | PHP 第五标签 New Project / 新建项目和站点更多菜单 new.vue 的 PHP 页签共享搜索与折叠状态。前者占满卡片，后者 600×582。对齐 10 个框架 36 个版本，含 Contao 外链、Laravel 12 和 5.8.*。默认按首字母分组全展开，组及组内升序。输入才联想，按原始顺序，不分大小写双向包含。实测 pHp、laravel 12、折叠和悬停外链不触发卡片。清空按钮据源码另验。另三种语言按各自入口源码迁移，不挂空页。 |
| PHPN2 | 选择框架进入 600 宽对话框，标题、目录、PHP、Composer、框架版本、取消与确定。三个选择器均可过滤。前两项显示 version-bin，框架显示 name 并提交 version。初始三项显示 Select，无默认框架版本，目录和版本都选择才能提交。目录从原生选择器进入，支持含空格、创建目录和隐藏项。打开即请求安装表，复用版本缓存，环境选项和所有原版行都可见，含 enable=false。PHP 优先 phpBin，缺省用 bin/php。执行时核验实际程序及选择身份。 |
| PHPN3 | 单个跨入口创建控制器，防重复提交。运行态 75% 宽高，标题关闭只卸载，跨页和重挂同一任务恢复输出，不得切错框架。取消停止 PTY、等待在途操作、复位。失败保留终端、错误和可重试输入，成功或失败恢复 600 宽。区分非零、取消和目录处理失败。退出回收。本地发布和终端都结束后才释放任务，迟到结果不影响新任务。 |
| PHPN4 | 继承代理环境、目标 cwd、指定或系统 PHP 和 Composer 四组合。WordPress 先写入指定版本及插件允许配置，保护已有文件。macOS 统一先 self-update，成功后 WordPress 执行 update，其他执行 create-project --prefer-dist 包名 flyenv-create-project 版本。按参数调用，不拼接输入，正确前置 PHP 目录，测试版本后缀。验证真实 PTY、受控命令四组合、非零中断和取消。真实 Composer 用隔离副本，禁止更新用户程序。 |
| PHPN5 | handleProjectDir 按原版 200 进度、0 成功、错误释放监听语义处理。暂存不存在失败，含点文件和符号链接，合并同名目录，冲突双方都保留，已完成的独立操作保留。修复原版嵌套目录覆盖和跟随目标链接风险。仅成功后移除暂存。Laravel 仅缺失时补 .env，APP_DEBUG=true 和 32 位十六进制 APP_KEY。复测旧目录脚本及真实隔离文件系统。 |
| PHPN6 | 成功可确定关闭或创建站点，仅预填 root、nginx.rewrite。WordPress 指向 wordpress，Laravel、ThinkPHP、Symfony、Slim 指向 public，Yii2 指向 web，CakePHP 指向 webroot。逐一核实 rewrite。CodeIgniter 大小写条件未命中，依原版实际与 ClassicPress、Contao 一样回传根目录和空规则。不得自动建站、改系统 hosts 或把新目录登记到 PHP 项目服务。核验两入口、取消、正常编辑器保存和应用。 |
