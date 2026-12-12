# PHP 内的 Composer（macOS）

基准 c39c72d。主审先检查 PHP/Index.vue、Java/Index.vue、VersionManager/{all,local,setupAll}、ServiceManager/EXT、fork/module/{Base,Composer,Tool} 和现有 PHP、Maven 实现。对照[原版页面](../evidence/macos/original/composer/)后再接入。此处 PHP 和 Maven 仍有独立缺口。不得把未完成的相邻标签或来源做成空白按钮。

| 行为 | 原版触发、结果和迁移验收 |
|---|---|
| CP1 | PHP 第四个标签 Composer。ADAPT 与 Maven 共用 all 的单一卡头。Local 默认、Static、Homebrew，按模块保存来源，刷新当前来源，加目录和官网 https://getcomposer.org/download/。无服务、配置或日志，无 MacPorts/SDKMAN。Maven 另有 MacPorts/SDKMAN，Static 缺口跟踪 maven.static-release-archives。 |
| CP2 | REUSE 惰性安装列表和批次目录、系统与自定义目录、PATH、which、Cellar 与私有 app，根/bin/sbin 的 composer 文件去重，降序。文件内匹配 public const VERSION = '数字.数字…' 加分号（共 2–5 段），不调用 PHP，不由目录猜版本。只缓存有效值，冷暖、改写、超时、空值、误命中、取消和迟到结果复测。 |
| CP3 | REUSE Local 表与独立目录偏好。显示路径可打开、备注双击或笔、上限 200、trim、Enter/失焦保存、Esc 取消。版本和路径按外部 PATH 高亮。无本地删除。加改删目录登记不删文件。按真实尺寸测表头、悬停及键鼠。 |
| CP4 | ADAPT PA9/10。Composer 专属选择由模块声明，首开也要可用。系统 PHP 显示 Select，筛选首项 Use default PHP version，其他项为版本-CLI 路径，按绝对路径区分同版本。phpBin 优先，否则取安装根/bin/php，不能执行 FPM。保存绑定 CLI 与版本，包装用 CLI + Composer + 原参数，切回默认不保留绑定。列表默认复现不可点击的别名回退，指定时 php-版本 可定位 CLI。复验中文、深浅色、窄窗、重开、重复名、复制、改名 ID 和删除。 |
| CP5 | REUSE PA1–8。使用独立 composer 槽，不动 PHP 槽或外部 PATH。蓝黄状态、悬停、合并在途和超时、修订、旧返回、双配置部分失败和重试。 |
| CP6 | ADAPT PA7–11。两份 profile 幂等，原版有错引号的无标记旧数据只在副本兼容工作中处理。拒绝外来文件和重名。仅改动时清理已证实失效的绑定，缺少指定 PHP 只影响对应别名，缺 Composer 影响该 bin。临时 HOME 的 Bash 和 Zsh 验实参及切换。 |
| CP7 | ADAPT 公共 Static。原版 POST version/fetch，mac/架构、30s、代理、非空 1h 缓存。命中仍查各行，单行失败保留旧状态及其他行。同版本外部安装不能标为受管。按版本缓存 composer-V.phar，校验后直接复制到受管 composer-V/composer，限本人可执行，非源码构建或解压。核实 URL 复制、进度、缓存损坏、取消、重试、确认卸载、Finder 与 Force Delete 归属。下载 owner 跨页，按模块和版本核对当前任务，收终态再同步列表，刷新失败不重放。 |
| CP8 | REUSE Homebrew composer 的真实目录和共享 PTY 会话。隔离管理器测试安装 2.8.7、切换 PHP 标签和焦点恢复、y 回车、刷新期间禁用结束、升级 2.9.0、卸载按钮与 Ctrl+C 取消、等待退出并回收，操作锁按目录，失败独立。禁止对本机执行实际变更。 |
| CP9 | 另列消费者验收。PHP 第五标签与 Host 共用 phpCreate 的系统或指定 PHP × 系统或指定 Composer，取真实 bin，self-update 与 create-project 或 WordPress update，迁移隐藏文件、链接及 vendor，冲突保护。修正原版仅选择 PHP 时 PATH 误传文件。MCP 目录可查及安装，无服务控制。SwooleCli 私有运行时不复用用户选择。以上随对应工作包联验，当前仍缺。 |

前审补充的必要断言如下。CP2 缓存键核实 realpath、mtime、size 和探测规则版本，无匹配及不可读不阻塞兄弟。CP3 版本及路径文字高亮依据 allPath 是否含 bin 的父目录，独立于蓝勾。CP4 系统分支直接执行 Composer，新增和编辑置顶，编辑保留 ID，更新逗号串，空白、重名、写失败保留窗口。Rust 从可信的 PHP 安装项解析 CLI。CP7 发布仅接受与目录匹配的 URL、版本、bin 和任务代次。CP8 卸载成功后回到 Install。

## 第一段集成

[窗口与实际命令](../evidence/macos/composer.md)及[后审修订与未验项](../reviews/composer-post.md)。CP2、CP5、CP6 已接入。CP1、CP3、CP4 有可用入口，仍须 PHP 父页、CD1–4、备注身份与 Finder 联验。CP7 已安装并实际执行签名 PHAR，公共代理未接。CP8、CP9 依赖共享更新与建站流程。
