# Nginx 原生窗口独立后审

post-nginx-independent，macOS arm64，原版 c39c72df。复核 d11f6a26 与 config.json、panels.md 的双向记录。此提交仅改窗口测试和定位测试宿主的驱动。

## nginx.goal.custom

原版 Conf/setup.ts 的 loadCustom 在文件超过 5 × 1024 × 1024 字节时返回，允许时载入编辑区。saveCustom 取消或缺少路径即返回，确认后写出编辑器内容。检查 Nginx/Files.tsx、Conf/index.tsx、ModuleClient.ts 及 application 和 core 文件读写链路。读取返回空选择或失败时不替换草稿，成功时仍核对编辑会话与输入代次。导出传当前草稿，普通保存继续使用受管主文件修订。

核对已有 panels 日志与 verify-nginx-panels.py 的逐步断言。驱动限定测试宿主与私有临时目录。打开取消、打开导入、另存取消、另存确认、超限导入均有对应原生面板记录。每次回到可操作状态后检查主文件原字节。取消另存目标目录为空，确认另存得到唯一 .conf，与未保存的 173 草稿和输入文件字节相同。再次打开 5242881 字节文件后仍显示 173，显式保存才改变主文件。另核 exchange 日志与 config_exchange.rs，5242880 字节成功，多一字节返回 size，受管目标及越界链接写入被拒。沿用已有通过结果，未重跑面板与 Rust 测试。

本项限 NG06 文件与草稿行为。公共配置工具的存量差异见 conf-tools.md。原版另存统一建议 apache-custom.conf，当前传入已打开文件的名称。原版请求显示隐藏文件，此次未验面板的隐藏文件选项。未据此确认全部面板选项或其他平台一致。

PARITY module.nginx nginx.goal.custom post-nginx-independent APPROVED 3173b4ca38e2283dd66b76334f18ae2d988924a4758bb61526b9dac1bd012371
