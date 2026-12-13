# macOS PHP 新建项目实测

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[原版测量及历史回归](original/php-create/measurements.md) · [清单](../../modules/php-create.md) · [独立复核](../../reviews/php-create-post.md)

## 正常应用及站点

- App.tsx 使用私有 HOME、数据根、真实 PHP 8.3.32 和校验过的 Composer 2.8.7 副本。PHP 第五页签[列表](php-create/app-gallery.png) → 输入 laravel 12 → [初始表单](php-create/app-form.png) → [选择本地 PHP、Composer 和 Laravel 12](php-create/app-selected.png)。未选目录不能提交。点标题关闭，在[站点更多菜单](php-create/app-more.png)停留 720ms 后进入[站点选择器](php-create/app-picker.png)，保留查询与选项，取消后清空。检查 host.json 和项目表均无新增。
- 从成功回执夹具开始，PhpCreateHostProbe 使用正常创建站点按钮、首次懒加载的站点模块、真实 PHP 扫描和 Rust 保存。检查[站点草稿](php-create/app-handoff.png)只有项目目录追加 public 及 Laravel 规则，站点自行默认选择首个 PHP-FPM。保存后读回规则与 phpBin。再到站点入口，清空重写、改静态、拒绝确认，文件不变。确认后同端口仅增加静态站点。site-state.mjs 补读失败、已有草稿、旧扫描、显式静态、迟到确认、应用失败取消和单独重试 applySites、已保存待启动。
- 宿主测试用临时目录、真实 Nginx、FPM 和本地 HTTP，检查 7 个框架的 5 种规则、WordPress 301、同端口普通站点 404。另用 App.tsx 复测 Nginx 的 HTTP/证书校验 TLS、独立删除、Caddy 与 FrankenPHP HTTP 及冲突隔离、旧 PHP 83 和继承端口。所有服务均为测试专用，未写系统 hosts。
- 系统目录面板使用原生文件夹选择，仅原生回调能授权 Rust。实际面板选择、显示隐藏项与在面板里建目录尚未验证。未从窗口向公网提交创建或更新用户程序。

## 进程与文件

- php_create 使用隔离可执行替身和真实 PTY，覆盖指定或环境 PHP、Composer 四组合，目录含空格和 shell 字符，代理环境、前置 PHP 目录及 php84、命令顺序、交互取消、重挂、防重复、失效选择和 WordPress 清单保护。self-update 仅在任务副本修改指定 PHAR，环境命令通过符号链接命中带收据的已扫描 Composer 也走副本。环境中普通 composer 仍按原版调用。未接入应用内全局代理设置。
- php_create_real 以 PHP 8.3.32 与真实 Composer 2.8.7 离线运行 create-project 和自动加载器。使用本地路径仓库，laravel/laravel 12.0.1 是最小测试包，跳过 self-update。真实 Laravel 产品包、线上更新、WordPress 插件下载未验。
- 7 项发布回归含点文件、链接、目标替换、嵌套冲突、旧 .env、缺少暂存和并发创建。冲突不覆盖任一方，已合并的条目保留。移走冲突项后同一任务按原目录描述符继续，重发成功回执不再次运行 Composer。php-create.mjs 另验晚取消、写入失败、读断线、关闭回执丢失和 10 个框架的建站回传。
- 目录处理结果独立于命令退出码。收齐终端结果后等待清理。标题关闭保留未提交输入，切到其他框架仅清除不兼容版本。运行或合并失败时仍关联原任务，显式取消清理。CodeIgniter 按原版实际回传根和空规则。自定义旧规则保留，当前编辑器只展示及清空已知预设，任意片段编辑另归站点迁移。

## 同状态对照

PhpCreateProbe 使用原版测量相同候选表、目录、输出与回执，走生产组件、创建控制器及终端连接。截图均大于原版最小宽度。将 PhpCreate.test.tsx 内 screenshots 设为临时输出目录可重拍。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
|---|---|---|
| 画廊 | [英文](php-create/en-php-create.png) | [中文](php-create/zh-php-create.png) |
| 搜索 | [英文](php-create/en-php-create-search.png) | [中文](php-create/zh-php-create-search.png) |
| 表单 | [英文](php-create/en-php-create-form.png) | [中文](php-create/zh-php-create-form.png) |
| PHP 候选 | [英文](php-create/en-php-create-php.png) | [中文](php-create/zh-php-create-php.png) |
| 框架版本 | [英文](php-create/en-php-create-framework.png) | [中文](php-create/zh-php-create-framework.png) |
| 运行 | [英文](php-create/en-php-create-running.png) | [中文](php-create/zh-php-create-running.png) |
| 冲突重试 | [英文](php-create/en-php-create-failed.png) | [中文](php-create/zh-php-create-failed.png) |
| 成功 | [英文](php-create/en-php-create-created.png) | [中文](php-create/zh-php-create-created.png) |
| 站点选择器 | [英文](php-create/en-php-create-host.png) | [中文](php-create/zh-php-create-host.png) |

## 复跑

设置 FLYENV_TEST_FPM 为配套 CLI 的 php-fpm 路径，FLYENV_TEST_COMPOSER 为 Composer 2.8.7 原始 PHAR，另提供 Nginx、OpenSSL、Caddy 和 FrankenPHP 路径。Node 24 使用相邻原版现有 TypeScript 运行站点状态测试。

```sh
output="$(mktemp -d)"
export FLYENV_POC_HOME="$output/isolated" FLYENV_DATA_ROOT="$output/legacy"
cargo test --locked --offline -p flyenv-php --lib
cargo test --locked --offline -p flyenv-hosts --lib
cargo test --locked --offline -p flyenv-application --test php_create
cargo test --locked --offline -p flyenv-application --test php_create_real -- --ignored --nocapture
cargo test --locked --offline -p flyenv-application --test host_sites php_create_rewrite -- --ignored --nocapture
node --experimental-transform-types tests/architecture/php-create.mjs
node --experimental-transform-types tests/architecture/site-state.mjs
nsh test tests/ui/PhpCreate.test.tsx --target macos
python3 -B tests/ui/verify-php-create.py --fpm "$FLYENV_TEST_FPM" --phar "$FLYENV_TEST_COMPOSER" --screenshots-dir "$output"
python3 -B tests/ui/verify-host-sites.py --nginx "$FLYENV_TEST_NGINX" --openssl "$FLYENV_TEST_OPENSSL" --generate-certificate
python3 -B tests/ui/verify-caddy-sites.py --caddy "$FLYENV_TEST_CADDY_BIN" --frankenphp "$FLYENV_TEST_FRANKENPHP"
python3 -B tests/ui/verify-legacy-site.py --fpm "$FLYENV_TEST_FPM"
```

PHP 库 33 通过、4 忽略，站点库 26 通过，共享项目 15 通过。fmt、变更包 Clippy 全目标拒绝警告、架构自测和 runtime、wire 自测 63 DTO/枚举和 184 方法、tsc、nsh check、侧栏 2 例及调度、可见性、Homebrew 更新、ini、扩展 Node 回归通过。ohmyrust audit 最初 97 错误和 70 警告，处理新增项后回到既有 91 错误、69 警告，退出码 2，仍未通过。
