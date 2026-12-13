# 原版 PHP 新建项目

原版 FlyEnv 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。检查了 `ui-reference` 六张图，能参考公共外壳和分段标签，未见本页。以下用 macOS 隔离 Electron 渲染原版 PHP/Index.vue、PHP/CreateProject.vue、Host/CreateProject/{php.vue,phpCreate.vue,new.vue}、PhpProjectCreateController 和 XTerm。保留原版样式及标签几何，侧栏留空。独立窗口使用临时 HOME，禁止网络。版本、系统目录选择、网页跳转、项目文件写入、终端 IPC、目录移动响应及接收建站参数的组件均为受控边界。终端为原版控件，显示受控输出，未执行真实 Composer、写入站点或修改机器软件。

```sh
python3 -B tests/parity/original-renderer/php-create-probe.py --screenshots-dir OUTPUT
python3 -B tests/parity/original-renderer/php-create-regression.py
```

| 操作 | 1200×800 英文浅色 | 900×800 中文深色 |
|---|---|---|
| 第五标签 | [完整列表](original-en-php-create.png) | [完整列表](original-zh-php-create.png) |
| 输入 pHp | [联想](original-en-php-create-search.png) | [联想](original-zh-php-create-search.png) |
| 选择 Laravel | [初始表单](original-en-php-create-form.png) | [初始表单](original-zh-php-create-form.png) |
| 选择 PHP | [环境与安装版本](original-en-php-create-php.png) | [环境与安装版本](original-zh-php-create-php.png) |
| 选择框架 | [Laravel 版本](original-en-php-create-framework.png) | [Laravel 版本](original-zh-php-create-framework.png) |
| 启动 | [终端](original-en-php-create-running.png) | [终端](original-zh-php-create-running.png) |
| 关闭后重挂，合并冲突 | [报错](original-en-php-create-failed.png) | [报错](original-zh-php-create-failed.png) |
| 重试成功 | [建站入口](original-en-php-create-created.png) | [建站入口](original-zh-php-create-created.png) |
| 再打开站点侧选择器 | [共享查询](original-en-php-create-host.png) | [共享查询](original-zh-php-create-host.png) |

[原始 DOM、命令请求及建站回传参数](php-create-renderer.log)。尺寸以逻辑像素计。

- 面板左上角分别为 (294,78)、(59,78)，宽 884、819，高 702。搜索位于 (327,111)、(92,111)。第一组标题 y=192，高 49。首卡位于 (335,249)、(100,249)，宽 393、360.5，高 104。两列横纵间隔 16。折叠按首字母 C、L、S、T、W、Y，默认全展开。
- 水平居中表单 y=120，600×393.5。路径框距左 46，y=221.5，508×42。三个选择器距左 330，y=298.5、345.5、392.5，各 224×32。页脚按钮 y=465.5，高 32。运行时弹窗宽 900、675，高 600。失败或成功时宽 600，高 586.5。三种终端 y=181.5，高 456，按钮 y=658.5。站点侧选择器宽 600，高 582。
- 已实测卡片悬停外链拦截、折叠、双向包含搜索。输入 pHp 时联想先 ThinkPHP 后 CakePHP，列表顺序相反。输入 laravel 12 仍能匹配 Laravel。站点侧 new.vue 直接打开，继承 WordPress 搜索。
- 已实测原版新建对话框会列出带 enable=false 的 PHP 8.2.0，显式 phpBin 及回退路径均出现。Laravel 12 选择 PHP 8.4.23 和 Composer 2.8.7，运行时点标题关闭再打开同一框架，命令只发一次。目录合并收到冲突后仍可重试。成功后点击创建站点传 public 和重写。WordPress 6 使用环境版本并写入插件授权，跳过合并，回传 wordpress 子目录。仅指定 PHP 的 WordPress 任务取消后发 stop。仅指定 Composer 的 CodeIgniter 回传项目根目录和空重写，吻合 phpCreate.vue 中小写框架名与混合大小写条件不匹配的实际结果。

## 历史回归

- 在原版根目录用 Node 24.14.0 运行 `node_modules/.bin/tsx scripts/renderer-operation-boundaries-test.ts`。PHP 断言 482–536 通过，脚本随后在第 813 行的 plugins/ntp-server/render/aside.vue 独立断言失败。不能记作整套通过。
- `accccd29` 将创建任务移入独立控制器并增加目录冲突保护。原版脚本在 `885e2c2b` 删除。本次取 `043533fa:scripts/php-project-directory-test.ts`，仅去掉其他平台脚本调用和断言。使用固定 HEAD 的 src、package.json、tsconfig.json、node_modules 和 static/sh/macOS/project-new.sh，在临时根目录以隔离 HOME 运行 `node_modules/.bin/tsx scripts/php-project-directory-test.ts` 通过。覆盖点文件、符号链接、目录合并、同名文件冲突保留双方及旧脚本的假 Composer。当前正常入口走控制器和 ProjectDirMover，旧脚本只作历史回归。
- 独立回放控制器的 PHP 断言通过。另用临时空暂存目录调用原版 handleProjectDir，Laravel 缺 .env 时生成两行 APP_DEBUG=true 和 32 位十六进制 APP_KEY，再运行保留既有内容。另测得顶层同名目录合并时，若两侧已有 vendor/existing，内层 moveDirToDir 会覆盖原文件。该断言只用于证明原版缺陷，新版应避免数据丢失。
