# Swoole CLI macOS 初始主清单

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。普通入口定位到 SwooleCli/Module.ts、Index.vue、aside.vue、ProjectEdit.vue、project.ts 和 fork/module/SwooleCli/index.ts。继续用实际版本、项目运行与上游包证据确认。

| 编号 | 据原版迁移的事实 |
| --- | --- |
| SWC1 正常导航 | Language & Runtime，座次 8，原版 swoole-cli.svg 3 点内边，三个分段 Swoole CLI Project、Service、Version Manager。项目标签默认。Service 是通用安装表，声明 isService/isTray 决定真实可切换项目运行和托盘消费，须检查实际上下游。 |
| SWC2 发现与诊断 | macOS 查 PATH、明确添加目录、受管根以及 swoole-cli、bin/swoole-cli、runtime/swoole-cli/swoole-cli。按 bin 归并，读取同目录 php.ini 时，先带 -c 的 --ri swoole 和 -v，再无 -c 的对应两种、最后 --version。合并 stdout/stderr，优先 Swoole 版本，兼容仅有的 PHP 版本。保留原版 b437993d 已加二进制缓存和 A8.6 增强。禁止对系统/用户已有 bin 的旁边自动写文件。 |
| SWC3 Static | 原版只开启 Static，链接 swoole/swoole-cli/releases，禁 Homebrew、MacPorts、SDKMAN 列。待从 _fetchOnlineVersion 与真实官方预编译归档确认 macOS 架构、版本和资产名。受管安装定位实际二进制、生成 php 别名与配套 php.ini/php-fpm.conf，Composer/CACert 为原版拉取的运行时资源。检查初始化、缺依赖、离线重试、编辑后的配置、精确删除和解除隔离属性的真实性。遵循包管理器或原版官方预编译来源，FlyEnv 不构建 Swoole。 |
| SWC4 真实项目 | project.ts 的 native、hyperf、easyswoole、laravel-octane、php-script、custom 六种。按源码提供原命令、端口和相对脚本路径，Laravel 明确 127.0.0.1，3000 为默认。服务和日志由已有语言项目 owner 管理，失败不得启动邻项目。按原版 f84aed13 及 loader 对照已有旧数据。 |
| SWC5 配置、日志与消费者 | php.ini/php-fpm.conf 两配置，log/php-fpm.log 与 log/www.log.slow 两日志，只作用已验证同一安装根。ProjectEdit 的预设只挂实际存在的配置跳转，交给共享独立读写及权限边界。核实侧栏、托盘、启动组、MCP、PHP/Composer 环境和旧目录。 |

[独立审查与差异](../reviews/swoole-cli-pre.md) · [原版断言](../evidence/macos/original/swoole-cli/original-assertions.txt) · [官方归档](../evidence/macos/original/swoole-cli/macos-asset-metadata.tsv)

扫描由 InterpreterModule 的许可和 VersionCache 管理，校验二进制身份和邻接 ini 变化，失败允许重试。安装由既有静态下载队列持有，在受管 staging 内校验包、执行程序和版本后发布，取消及失败回收 staging。项目启动按现有 LanguageProjects 的项目 ID 与进程身份监管，退出回收，迟到状态受当次运行身份约束。用户已编辑配置在刷新时保留。版本侧配置和日志清单随 MCP，项目抽屉使用项目自身的配置和日志。
