# PHP 项目与 PHP-FPM 隔离实测

macOS arm64，固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[验收项](../../modules/php-projects.md)与[对照输入](original/php-projects/measurements.md)。准备带 bin/php 的两套 sbin/php-fpm，分别指定 FLYENV_TEST_FPM 和 FLYENV_TEST_FPM_2，实测 8.3.32、8.4.23。另设 FLYENV_TEST_NGINX 与 FLYENV_TEST_OPENSSL。使用支持 APFS 克隆的临时目录。

```sh
export FLYENV_TEST_FPMS="$FLYENV_TEST_FPM:$FLYENV_TEST_FPM_2"
output="$(mktemp -d)"
cargo test --locked --offline -p flyenv-application --test php_projects -- --ignored --nocapture
cargo test --locked --offline -p flyenv-application --test php_fpm -- --include-ignored --nocapture --test-threads=1
python3 -B tests/ui/verify-php-projects.py --fpm "$FLYENV_TEST_FPM" "$FLYENV_TEST_FPM_2" --screenshots-dir "$output"
nsh test tests/ui/PhpProjects.test.tsx --target macos
FLYENV_POC_HOME="$(mktemp -d)" nsh test tests/ui/ShellNavigation.test.tsx --target macos
```

## 正常窗口与真实进程

- AppContext 新增用例先失败于 php.ext.projects 未注册。接入共享操作后通过。两套真实 PHP CLI 同时响应 loopback HTTP，命令和脚本、文本和文件环境、运行目录、项目文件、日志、旧路径、只改备注、替换程序、删除保留文件、退出清理与重新打开均有断言。独立 FPM 池不受项目停止影响。另跑 php_fpm 六项全过。
- App.tsx 1200×800 使用私有 HOME、应用目录、克隆 PHP 和受控管理器。首次默认进入项目，验证[空列表禁用提示](php-projects/app-empty.png)。新增非服务和启用服务，主端口与附加端口、选择 CLI、.flyenv、按版本搜索、PhpStorm 菜单均验证。侧栏[启动](php-projects/app-running.png)，切到 [PHP-FPM](php-projects/app-fpm.png)，返回[日志](php-projects/app-logs.png)后单行停止。8.4.23 在 51972 端口两次请求均为 PID 62032。重开后启动为 PID 62137，[快编](php-projects/app-switched.png)切换 8.3.32 后同端口为 PID 62165。HTTP 返回版本、程序路径、cwd、环境、PID 与系统监听核对，侧栏停止后端口释放。无包管理器写入。
- 私有静态包撤销测试使用受控程序和真实受管 sleep。项目运行期间拒删两个程序，停止后原凭据可移除。CLI 指纹测试确认只在绑定或启动时按需核验，重复使用版本缓存，文件替换、版本不符及误绑 FPM 均被拒绝。

## 同输入对照

两种尺寸均满足原版窗口下限。复拍时将 PhpProjects.test.tsx 的 screenshots 指向输出目录。使用真实项目组件、受控注册和状态，检查冷启动组和停止在挂载列表前能更新开关。第五项由 PHT8 独立验收。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
|---|---|---|
| 项目 | [列表](php-projects/en-php-projects.png) | [列表](php-projects/zh-php-projects.png) |
| 新增 | [表单](php-projects/en-php-projects-add.png) | [表单](php-projects/zh-php-projects-add.png) |
| 选择 CLI | [三个选项](php-projects/en-php-projects-cli.png) | [三个选项](php-projects/zh-php-projects-cli.png) |
| 菜单 | [13 项](php-projects/en-php-projects-menu.png) | [13 项](php-projects/zh-php-projects-menu.png) |
| 右滚快编 | [下拉展开](php-projects/en-php-projects-quick.png) | [下拉展开](php-projects/zh-php-projects-quick.png) |

## 回归与边界

- flyenv-php 26 过，4 ignored。flyenv-core 的 language_projects 15 过。php_extensions 和 php_packages 各 1 过。check-wire.py --write --self-test 匹配 63 个 DTO 或枚举、182 个模块方法。架构运行时与负例、cargo fmt、四个相关 crate 全目标 Clippy、TypeScript、nsh check App.tsx 通过。
- Node 24 的 php-visibility、node-project-runs、node-project-documents、project-editor、project-license、project-ports、startup-groups、scheduling、php-ini、homebrew-updates 均通过。PhpProjects 2 项、PhpService 3 项通过。ShellNavigation 首轮未指定空数据目录，随后用新目录定位到启动组接入前的禁用断言。依照原版 Aside、Power.ts 和 verify-startup-groups.py 校正为无默认组时控制可见服务，未实际启动全组，复跑 2 项通过。
- ohmyrust audit --json 退出 2。与 PHE6 原始日志相比清理了四处 PTY 测试 unwrap，余 91 错误、69 警告。仍需解决发行门禁。外部终端、真实授权、外部 PID、托盘实点、旧版数据、真实包变更和签名包另验。见[独立后审](../../reviews/php-projects-post.md)。
