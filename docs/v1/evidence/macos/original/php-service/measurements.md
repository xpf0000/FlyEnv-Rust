# PHP 与 PHP-FPM 原版 macOS 实拍

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64。运行 `python3 -B tests/parity/original-renderer/php-service-probe.py --screenshots-dir "$(mktemp -d /tmp/flyenv-php-service-original.XXXXXXXX)"`。输出 original-{en,zh}-php-*.png 为 2 倍截图。php-service-renderer.log 行首为状态名，数组依次记录元素首个 class 或标签、前 48 字、x、y、宽、高、字号、行高和前景色。下文均为 CSS 像素。

## 入口及状态

- 9f8dd196 拆分两个入口。实跑 src/render/core/Module.ts 的 AppModuleSetup 和 components/PHP/Index.vue、PHPFPM/Index.vue。PHP 标签依次为 PHP Projects、Service、Version、Composer、New Project，FPM 仅 Service、Version。初始索引均为 0，按 php 和 php-fpm 在内存分别记忆。切换标签或两入口之间切换会重新挂载。当前 PHP 在 Version 时切到 FPM 默认 Service，FPM 选择 Version 回去时 PHP 仍在 Version，两个均使用 BrewStore.LibUse.php。
- PHP 的 ServiceManager/base.vue 挂载执行 fetchData，经 ServiceManager/setup.ts 调用 fetchInstalled(true)。两次挂载记录两次，PHP/List.vue 作为 FPM 页面没有额外挂载请求。注意 42dce943 后 core/Module/Module.ts 的 true 是允许重试数据目录，已有 installedFetched 时可能仍命中缓存。刷新图标会先清除该标志。
- 版本按 8.4.23 和 8.3.32 降序。首行 FlyEnv 管理 PATH，别名 php84，备注 CLI。第二行外部 PATH，FPM 已经运行。PHP 以蓝色显示首行版本和路径，第二行只有橙勾。FPM 两行均不高亮文字。启动首行时仅该行显示忙，第二行可点重启。分别结算后两行均出现停止及重启。点击首行停止仅派发给 8.4.23。
- VersionManager/index.vue 首次选 Static，随后选择 Homebrew，FPM 也显示 Homebrew。共同来源顺序为 Static、Homebrew、MacPorts，后接官网图标，刷新居右。Static 行高 59，第一行 y197。

## 英文浅色 1200 × 800

- 首个页签 (299,25)，高 28，间距 2。卡头 (307,93,858,30)，紧跟标题的加目录按钮和最右刷新各 30×30。表头 (295,138,882,53.2)，两行 y191.2 和 244.4，高 53.2。
- PHP 表头 Version、Path、Remark、Env、Alias、Action，宽 140、282、140、100、120、100。FPM 为 Version、Path、Env、Alias、Service、Action，宽 140、322、100、120、100、100。服务按钮 28×28，起点 x989，重启 x1029。行菜单按钮 28×28，首行 y204.5。
- 真实鼠标悬停首行，EXT/index.vue 在按钮左边显示菜单。PHP/VersionActions.vue 对应弹层 (926.16,204.5,173.84,249.16)，依次 Open、Edit php.ini、Disable Functions、Error Log、Extensions、Add To PATH、Set Alias。FPM 为 (927.16,204.5,173.84,355.94)，在 Error Log 后额外插入 php-fpm.conf、FPM Log、Slow Log。行高 35.59。macOS 无 FastCGI Workers。
- FPM 第三行注入无有效版本的路径，y297.6。原版仍绘制启动图标，但 ServiceManager/setup.ts 的 serviceDo 在缺少版本时直接返回。悬停错误路径，原版延时 600ms 在下方显示错误气泡 (407,343.5,203.02,48.4)。
- 选中首行按原版 AsyncComponentShow 打开 PHP/{Config,ErrorLog,FpmConfig,Logs}.vue。右侧抽屉 (300,0,900,800)，标题 55，内容 y55 高 685，底栏 y740 高 60。从 php.ini 源码切到常用设置显示三列卡片，可切回源码。php-fpm.conf 仅源码。FPM 文件读取 84/conf/php-fpm.conf 和 84/var/log/php-fpm{,-slow}.log。

## 中文深色 900 × 800

- 侧栏收起，首个页签 (84,25)，卡头 (72,93,793,30)，表头 x60 宽 817。路径列分别缩至 217 和 257，其他列宽不变。PHP 首行菜单 x641.04，FPM 为 x642.04，宽均为 158.96。抽屉 x225 宽 675，仍占全宽 75%，纵向尺寸一致。

## 夹具边界

共用隔离 Electron 会话、Vite 脚本和临时 HOME。原版样式、表格、菜单、配置和日志组件、Monaco 实际运行。编辑器沿用原版 ConfigManager 的 vs-dark、16、行高 2。左侧仅保留原版外壳占位。夹具用内存替换目录、安装数据、PATH、别名、备注、服务调用、包管理器、文件读写接口、日志监视器与 PHP IPC。第一标签的项目、Composer、新建项目、扩展、禁用函数内容不在本探针内。无实际软件安装、启停、配置变更、日志订阅、网络或系统操作，不能当作新版或后端验收。
