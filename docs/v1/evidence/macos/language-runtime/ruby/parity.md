# Ruby 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## R1

[独立前审](../../../../reviews/language-runtime/ruby-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Ruby/Index.vue)

PARITY module.ruby R1 R1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Ruby Projects 三页顺序及 RubyMine 在 Sublime 后的入口按实窗菜单核对，两个项目独立返回 HTTP。

PARITY module.ruby R1 R1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d RubyMine 只在适用模块注册，不从服务行增加第二套项目控制。

## R2

[独立前审](../../../../reviews/language-runtime/ruby-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Ruby/index.ts)

PARITY module.ruby R2 R2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Ruby 项目实际报告 3.3.5 与 2.6.10。临时 Bash 和 Zsh 配置执行 ruby33 都指向 3.3.5，空串、含空格参数和星号原样传入。

PARITY module.ruby R2 R2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无效别名 ../bad 未产生文件。拒绝写入保留草稿，改名后只有新别名，取消删除保持可用，确认删除清空台账。

## R3

[独立前审](../../../../reviews/language-runtime/ruby-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Ruby/index.ts)

PARITY module.ruby R3 R3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 私有 Brew 及 MacPorts 行分别命中 Ruby。反例将 ruby32 和 ruby33 分开登记，只将 ruby33 标为已装。

PARITY module.ruby R3 R3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 原版误用 ruby/bin/erl 判定两行。保留独立端口状态，避免把未登记的软件当成可卸载对象。记录中只有一次 installed ruby32 ruby33。

## R4

[独立前审](../../../../reviews/language-runtime/ruby-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Code/index.ts)

PARITY module.ruby R4 R4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 冷启两份 Ruby 项目不依赖先访问服务页，重开后目录与运行解释器一致。MCP 查询与安装有单独审批路径。

PARITY module.ruby R4 R4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有独立的 Ruby 守护启动许可。Ruby 源文件的 CodePlay 入口已移除，未额外注册代码执行器。

## ruby.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Ruby/Index.vue)

PARITY module.ruby ruby.project-file-bindings ruby.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Ruby 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.ruby ruby.project-file-bindings ruby.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Ruby 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
