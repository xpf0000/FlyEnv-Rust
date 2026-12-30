# Perl 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## PERL1

[独立前审](../../../../reviews/language-runtime/perl-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Perl/Index.vue)

PARITY module.perl PERL1 PERL1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Perl 的项目、服务、版本页可往返，两份项目都能回读工作目录及运行版本。

PARITY module.perl PERL1 PERL1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 菜单沿用通用行操作，不继承 RubyMine。未新增 Perl 生态管理器或独立服务开关。

## PERL2

[独立前审](../../../../reviews/language-runtime/perl-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Perl/index.ts)

PARITY module.perl PERL2 PERL2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗启动 5.38.4 与 5.34.3，分别从两条绑定的 perl 执行。识别 --version 中 v 后的版本，包含 MacPorts 的 perl5 系列。

PARITY module.perl PERL2 PERL2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 错误二进制不成为执行目标，切换及冷刷时原行的路径与运行中另一项目的身份不混用。

## PERL3

[独立前审](../../../../reviews/language-runtime/perl-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Perl/index.ts)

PARITY module.perl PERL3 PERL3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Homebrew 受控请求直接查询 perl。MacPorts 的 perl5.38 按 /opt/local/bin/perl5.38 判断，并有独立的发布链接。

PARITY module.perl PERL3 PERL3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d actual command 记录未混入无关 installed 查询，不能以其他 perl 的存在推断该版本已安装。来源没有 Static。

## PERL4

[独立前审](../../../../reviews/language-runtime/perl-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Code/index.ts)

PARITY module.perl PERL4 PERL4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两个 Perl 服务在侧栏重开后能运行并独立回收，MCP 的项目运行时审批测试覆盖查询和拒绝安装。

PARITY module.perl PERL4 PERL4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 独立服务请求不能提升为项目执行权限。V1 不再接入 CodePlay 的 Perl 源文件执行动作。

## perl.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Perl/Index.vue)

PARITY module.perl perl.project-file-bindings perl.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Perl 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.perl perl.project-file-bindings perl.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Perl 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
