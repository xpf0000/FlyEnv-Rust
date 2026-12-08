# FlyEnv 源码对照
基准为同机只读的 `../FlyEnv`，commit `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。下面的旧路径相对此目录。

| 能力 | 旧实现 | 迁移依据与位置 |
|---|---|---|
| 主窗口、导航、样式 | `src/main/Application.ts`、`src/main/ui/`、`src/render/App.vue`、`src/render/components/Nginx/{Module.ts,aside.vue,Index.vue}` | 模块分类 webServer，asideIndex 2，提供托盘及服务操作，页签顺序为服务、版本管理、配置、错误日志、访问日志。新 UI 见项目 TSX。 |
| 主题与语言 | `src/render/util/Theme.ts`、`src/render/components/Setup/Theme`、`src/lang/{zh,en}/{base,nginx}.json` | 原界面通过 I18nT、主题配置及公共组件复用文本和样式。 |
| IPC | `src/render/util/IPC.ts`、`src/main/core/IPCHandler.ts`、`src/fork/module/{Base,Nginx}/index.ts` | Electron 消息分派给 fork 模块，ForkPromise 发布日志、进度和完成状态。新入口为 nshm 与 `crates/nginx/src/lib.rs`。 |
| 安装来源与数据 | `src/fork/util/Version.ts`、`src/main/utils/{RunPath,ServerPath}.ts`、`src/shared/app.ts` | 本地 AppDir、用户自定义目录、系统 bin/sbin、Homebrew/Nanobrew Cellar 和 MacPorts，Windows 还查 PATH。规范化软链，执行 nginx -v。SoftInstalled 有 bin/path/version/num/enable/run/running/pid 等，在线项有 url/version/mVersion。新 `scan.rs` 返回绑定 PoC 配置和日志的记录。 |
| 版本数据和静态包 | `src/fork/module/Base/index.ts::_fetchOnlineVersion/installSoft` 和 `Nginx/index.ts::fetchAllOnlineVersion/_installSoftHandle` | POST https://api.one-env.com/api/version/fetch ，提交 app=nginx、os=mac/win/linux、arch=arm/x86。直接使用服务端每行 URL。旧版 Unix 包为 tar.xz，解包后摊平，Windows 为 zip。新 `download.rs` 使用暂存目录、真实进度以及版本检测。 |
| Homebrew 与终端 | `src/render/components/VersionManager/brew/Controller.ts`、`src/render/util/{XTerm,XTermExec}.ts`、`src/fork/util/BrewFormula.ts` | 原版通过共享终端执行用户触发的包管理操作，并在结束时刷新。普通扫描与只读查询无需安装或卸载系统软件。 |
| 服务进程 | `src/fork/module/Nginx/index.ts::_startServer`、`src/fork/util/{ServiceStart,ListenPorts}.ts`、`src/fork/module/Base/index.ts::_stopServer`、`src/shared/Process.ts` | Unix 启动传 -p、-e、-c 和 -g，指定 pid、error_log、daemon off；Windows 传 -p。原版追踪 PID，复核进程归属，以及 bind 延迟失败。旧 Base 还会搜索遗留服务，PoC 仅操作独占运行前缀的服务。新 `service.rs`。 |
| 配置与权限 | `src/render/components/Nginx/Config.vue`、`src/render/components/Conf/`、`src/fork/module/Nginx/index.ts::_fixConf`、`static/zip/{macOS,Linux}/nginx-common.zip`、`src/fork/Helper.ts`、`src/main/core/AppHelper.ts` | Unix 使用 common/conf/nginx.conf、common/logs/nginx.pid 并补临时目录，Windows 则用 conf 和 logs；共用设置驱动九种指令。旧 Helper 可介入低端口与权限。PoC 从普通用户私有目录和回环高端口开始，配置保存、配置测试独立。 |
| 日志 | `src/render/components/Nginx/Logs.vue`、`src/render/components/Log/{index,tool}.vue` | error/access 两个文件分别展示。PoC `files.rs` 以有界游标读取真实日志。 |

## 公共模块里的行为

- `src/render/components/Aside/{Index.vue,ServiceSwitch.vue}` 和 `ServiceManager/{index.vue,setup.ts}` 负责列表、当前版本、启停开关及运行状态。桌面侧栏、选中背景及深浅色来自 `src/render/style/{index,light,dark}.scss` 和 `theme/*-tokens.scss`。
- `src/render/components/VersionManager/brew/{setup.ts,Controller.ts}` 根据当前安装状态选择 install/uninstall，将请求传给 `app-fork:brew`，使用终端 ID 连接 XTerm。进度消息 code 200，完成 code 0，失败可区分 failed/unknown。完成后重新获取本机已装版本及 Homebrew 清单。关闭面板时区分卸载视图与销毁终端。
- `src/fork/util/Version.ts` 还支持 `HOMEBREW_CELLAR`、运行时查找 brew/nanobrew，以及 `--cellar`。旧版扫描可以检查用户配置的目录，以 `realpath` 去重。PoC 在优先级上让私有安装、FlyEnv、Homebrew、MacPorts 来源先于 PATH，并用扫描得到的规范路径限制服务操作。
- 旧版 `src/main/utils/RunPath.ts` 首选显式 `FLYENV_DATA_ROOT`；macOS 兼容历史 `~/Library/PhpWebStudy`、`~/Library/FlyEnv`，Linux 以应用配置目录定位，Windows 另有开发、便携和安装模式。PoC 只扫描这些来源的二进制，启动时传入自己的前缀。Windows 非便携安装可借助显式根或自定义目录。
- `src/render/components/Nginx/Config.vue` 从共享编辑器获得文本，提取 keepalive_timeout、gzip、gzip_min_length、gzip_comp_level、client_max_body_size、server_names_hash_bucket_size、server_names_hash_max_size、client_header_buffer_size、client_body_buffer_size。Unix 首次启动除检查共用模板，还可为 PHP 站点生成 include、准备独立 vhost 日志；本站点模块未在 PoC 中迁移。
- `src/fork/util/ServiceStart.ts` 涉及 root 遗留日志和 Linux 低端口 Helper，`src/main/core/AppHelper.ts` 管理 Helper 通信。PoC 不接管旧进程、不提出 sudo 请求；无法按当前用户权限启动时保留 Nginx 的诊断信息。
