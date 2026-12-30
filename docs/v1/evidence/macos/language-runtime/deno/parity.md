# Deno 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## DENO1

[独立前审](../../../../reviews/language-runtime/deno-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Deno/Index.vue)

PARITY module.deno DENO1 DENO1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Deno Projects 在首个页签，随后是服务和版本。Deno 独立侧栏图标实测 23×21。

PARITY module.deno DENO1 DENO1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 热区和菜单按 Deno 记录绑定，版本表不出现 Bun 的补全或 MacPorts 来源。

## DENO2

[独立前审](../../../../reviews/language-runtime/deno-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Deno/index.ts)

PARITY module.deno DENO2 DENO2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 正式窗口两个项目分别回复 2.9.9 与 2.4.5。识别 deno 行后不会把附带的 V8 和 TypeScript 版本当成运行时。

PARITY module.deno DENO2 DENO2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 失联二进制的命令被拒绝。js_runtime_probes_replace_ambient_settings_but_keep_deno_flags 还核对了探测的环境边界。

## DENO3

[独立前审](../../../../reviews/language-runtime/deno-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Deno/index.ts)

PARITY module.deno DENO3 DENO3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Deno 私有 zip 通过 Static 安装和卸载。管理器记录先精确 search /^deno$/ 再 info deno，受控 PTY 安装、卸载分别刷新。

PARITY module.deno DENO3 DENO3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 静态删除保留归档、原运行时和项目列表。Deno 不执行 bun completions，不创建 bunx，也无 MacPorts 页签。

## DENO4

[独立前审](../../../../reviews/language-runtime/deno-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectItem.ts)

PARITY module.deno DENO4 DENO4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离项目在各自目录启动，两个端口的运行时版本不同。换绑和重开后版本与磁盘记录一致。

PARITY module.deno DENO4 DENO4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 停一个项目不改变另一个端口或 PID。自定义环境行未被覆盖，后台未要求 sudo。

## DENO5

[独立前审](../../../../reviews/language-runtime/deno-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Code/index.ts)

PARITY module.deno DENO5 DENO5-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两份 Deno 绑定在冷开时独立启动。真实 MCP 客户端核对查询及安装的许可边界。

PARITY module.deno DENO5 DENO5-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 已批准的独立服务启动仍不能把 Deno 当作守护进程。V1 已移除 CodePlay，因此不自动执行 deno run。

## deno.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Deno/Index.vue)

PARITY module.deno deno.project-file-bindings deno.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Deno 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.deno deno.project-file-bindings deno.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Deno 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
