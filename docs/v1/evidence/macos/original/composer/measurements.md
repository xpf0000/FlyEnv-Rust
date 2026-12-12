# Composer 与 Maven 原版组件对照

macOS，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，1200 × 800 CSS 像素，英文浅色，原版 ElAside 留空 280。探针在临时目录展开 git archive 并克隆依赖，用沙盒 HOME、TMPDIR 和私有 Electron 会话渲染原版 PHP/Index.vue 与 Java/Index.vue 第四页，沿用 VersionManager/all.vue、local、static、brew、ServiceManager/EXT 和原版 alias、aliasEdit 对话框。其他标签与 SDKMAN 内容未挂载。版本、路径、PHP 可执行路径、已安装状态均为内存夹具，动作只写内存，未验证真实软件来源、安装、启动、Finder、剪贴板或原生窗口外壳。完整尺寸取自 composer-renderer.log。

* 标签高 28，Composer 在 Version 与 New Project 之间。卡头 x307 y93 宽858 高30，依次模块名、加目录、官网、来源，最右刷新。Composer 的来源组从 x455.75 y97 开始，高22。Local、Static、Homebrew。Maven 再有 MacPorts、SDKMAN。SDKMAN 由 38783b11 引入，不能照搬到 Composer。
* Local 表头 x295 y138 宽882 高53.2，行高53.2。Version、Path、Remark、Env、Alias、Action 列宽 200、余宽172、140、100、120、150。夹具第一行 FlyEnv 管理的 Env 呈蓝勾，第二行已有 PATH 呈橙勾，版本和路径变蓝。更多菜单向左悬浮 150×71.2，仅 Add To PATH、Set Alias。
* Static 表头和行高59，Library（带链图标）、Version、Installed（绿勾）、Action（Uninstall 或 Install）。Homebrew 表头高53.2，列 Library、Available version、Installed、Action，宽156、150、170、406。都无搜索框。
* Alias 列表 x300 y120 宽600。Alias、PHP Version、Path、Action 列宽120、120、228、100。默认 PHP 行第二列沿用 prop=name 的原版别名文本回退，显式 PHP 版本链接点击可定位 CLI。
* Add/Edit 叠在列表上方，x300 y120 600×299.5。PHP Version 的可过滤选择框 x598 y216.5 256×32。初始占位 Select，第一项 Use default PHP version，显式项依次版本-phpBin、版本-path/bin/php，每行高34。别名输入 x346 y268.5 508×42，Cancel 与 OK 按钮靠右高32。
