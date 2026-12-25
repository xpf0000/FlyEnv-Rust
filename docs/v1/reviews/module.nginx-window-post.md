# Nginx 原生窗口独立后审

post-nginx-independent，macOS arm64，原版 c39c72df。复核 d11f6a26 与 config.json、panels.md 的双向记录。此提交仅改窗口测试和定位测试宿主的驱动。

## nginx.goal.custom

原版 Conf/setup.ts 的 loadCustom 在文件超过 5 × 1024 × 1024 字节时返回，允许时载入编辑区。saveCustom 取消或缺少路径即返回，确认后写出编辑器内容。检查 Nginx/Files.tsx、Conf/index.tsx、ModuleClient.ts 及 application 和 core 文件读写链路。读取返回空选择或失败时不替换草稿，成功时仍核对编辑会话与输入代次。导出传当前草稿，普通保存继续使用受管主文件修订。

核对已有 panels 日志与 verify-nginx-panels.py 的逐步断言。驱动限定测试宿主与私有临时目录。打开取消、打开导入、另存取消、另存确认、超限导入均有对应原生面板记录。每次回到可操作状态后检查主文件原字节。取消另存目标目录为空，确认另存得到唯一 .conf，与未保存的 173 草稿和输入文件字节相同。再次打开 5242881 字节文件后仍显示 173，显式保存才改变主文件。另核 exchange 日志与 config_exchange.rs，5242880 字节成功，多一字节返回 size，受管目标及越界链接写入被拒。沿用已有通过结果，未重跑面板与 Rust 测试。

本项限 NG06 文件与草稿行为。公共配置工具的存量差异见 conf-tools.md。原版另存统一建议 apache-custom.conf，当前传入已打开文件的名称。原版请求显示隐藏文件，此次未验面板的隐藏文件选项。未据此确认全部面板选项或其他平台一致。

PARITY module.nginx nginx.goal.custom post-nginx-independent APPROVED 09858a423ebd2945e8521468f74d43caf7165e666eca1db86d5cc722c4691967

## 4b159b4d 静态表增量

- nginx.goal.uninstall。核对 c39c72df 的 ModuleStaticItem、delDialog 和 VersionDeleteOperation，按确认对象核验，停止失败不删。static-remove 三次实窗核实取消、确认和另一版本完整，uninstall5 的收据替换反例拒绝操作且原 PID 88462 未变。remove6 验证缺执行文件仍可清理，停止段因行 ID 不匹配中断。remove7 使用 poc-实际版本 定位，真实代理保持请求，停止超时后程序和收据仍在。nsh7 和 clippy7 通过。
- 独立实窗复现早期仅依靠扫描行导致缺程序无法清理，修复后以有效收据及空 sbin 再测，精确输入 Force Delete 后仅临时目标消失。另在独立根初始化并重开 App.tsx，点 1.28.0 的卸载及 version-delete-reveal。初次目录创建晚于加载，此后逐窗读取未命中和超时。最终先获取 Finder 各窗口目标 URL，再逐窗复核，仅关闭精确匹配该临时根 nginx/packages/nginx-1.28.0/ 的窗口。收据字节与残留目录完整。原版 showItemInFolder 在父目录定位，当前 open_path 打开目录本身，保留此差异，签署限确认、取消和失败停删边界。
- nginx.goal.static-ui。比对原版 static/index.vue、StaticTable.tsx 与真实 static7、static-remove、held，核对复制发行链接、下载互斥与离页后取消未发布。原版下载中禁用操作，Rust 保留原有取消保护。frames-log 的 StaticVersionsProbe 使用生产表格与受控 Transfer。独立查看四帧，按 y=433、x=[355,681) 用 magick 的八位 RGB 输出复算，100% 为 326 像素，25% 为 80，未知总量 0 B 和 1.0 KiB 均为零。逐帧断言另一行禁用。进度图仅证明受控输入渲染。

PARITY module.nginx nginx.goal.static-ui post-nginx-independent APPROVED e894c23d50243f896a510955378698334e241913fb173692b2b8e8cb67c2be07

PARITY module.nginx nginx.goal.uninstall post-nginx-independent APPROVED 5eda77ab70bb8940672426a4d12d46ca6d05eaeb6f9be3388ab6e09829a78b80

## 最终验收复核


files.write nginx.goal.custom.forward 核对原生另存的配置草稿和未改动的主配置。

files.collision nginx.goal.custom.reverse 同目标覆盖由 config_exchange 验证，文件和父目录链接均不能绕过保护。

panels.native nginx.goal.custom.reverse 原生打开与另存取消未写盘，卸载定位另以私有 Finder 目录为证。

versions.change nginx.goal.uninstall.forward 卸载换目录后拒绝旧回执，取消无删除，重新安装复用归档。

static.initial nginx.goal.static-ui.reverse 受控未知总量两帧均无蓝色填充，字节数独立更新。

static.partial nginx.goal.static-ui.forward 受控 25% 帧为 80/326 像素，完成填满，与实际传输记录分列。

config.persist nginx.goal.custom.forward 120 与 173 的草稿分离，放弃、另存和显式保存各有实测，外改冲突保留。

## 32d035eb 目录与卸载增量

核对静态页按 packageRoot 生成展示路径，Finder 与卸载仍校验后端目录和收据。d-removal 停止超时后保留二进制与收据。d-legacy 的旧版程序不补发收据。下载进度呈现未修改，沿用受控实窗帧和实际取消记录。

d-panels 返回 0。原生打开和另存取消未写入。导入 173 的未保存草稿另存后与输入逐字节相同，主配置仍是原文。再次导入超过 5 MiB 的文件未覆盖草稿，显式保存后主文件等于先前导入的有效内容。

## nginx.goal.custom · 保存反馈复核

post-nginx-independent 对照 d5284d11 至 99191fd4 与 c39c72df 的 Conf/setup.ts。saveCustom 在取消时返回，仅在写入后显示 base.success。Files.tsx 的 saved 回调不再附路径，导入、导出、超限保护和主文件提交条件未改。见[全局提示](../evidence/macos/module.nginx/global-toast.md)。

macOS arm64 的 spanels2、spanels3 均确认取消另存后无提示且目录为空，另存确认后顶部显示 Success，文件逐字节等于未提交草稿，主文件未变。后续超限导入时 AX 驱动返回 13，未到达错误提示断言。超限保护沿用前次 d-panels 实测，本次签结依据限于已验证的保存反馈与未改动的文件流程。

## nginx.goal.restore · 工具栏复核

post-nginx-independent 核对 1dd93f4c 至 ed55bffa 和[实窗证据](../evidence/macos/module.nginx/config-toolbar.md)。原版 c39c72df Nginx/Config.vue 使用 Conf/tool.vue 的模式切换及五个文件操作。按用户要求，Files.tsx 以 fileCard 隐藏额外命令并撤掉检查回调。截图左侧七项保留，右侧搜索、检查与重载均消失。配置保存、导入导出、双日志入口及后端校验无改动。

macOS arm64 的 tcheck、tdefault、tlegacy 均退出 0。核实默认副本缺失时禁用，⌘F 仍可搜索。草稿 147 往返日志页后仍在，主文件保持 143。显式保存后与副本字节一致，离页后外改为 151，返回时读到新值。旧记录中通过重载按钮放弃草稿的路径仅代表历史版本。三个打包脚本检查了定位改动，未实跑发行包。

## 9b6fae8d · 原版静态安装复核

post-nginx-independent 核对[原版安装](../evidence/macos/module.nginx/original-installations.md)。c39c72df 的 static/index.vue 按 installed 显示卸载。9b6fae8d 的静态行沿用确认框，Rust 依版本及当前 AppDir 定位并校验目录。原有停止、隔离移除和删除前核验保留。用户明确本轮不另测确认后替换文件。

mreal 只读实窗中 1.28.0、1.27.4 均显示勾和 Uninstall。mlegacy 使用隔离 HOME，1.28.0 为无收据的实际程序副本，1.27.4 可安装。取消仍有程序且无收据，再次打开时确认按钮初始禁用，输入 Force Delete 确认后 1.28.0 恢复 Install。另一根、隔离副本及配置保留。未删除正常窗口中的版本。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
