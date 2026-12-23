# Nginx 配置交换 · macOS arm64

- python3 -B tests/ui/verify-nginx-panels.py 退出 0。App.tsx 隔离运行，AppKit 面板只操作私有目录。取消打开后主配置原样，导入把 keepalive_timeout 从 120 改为 173，取消另存目录空，实际另存唯一 .conf 与导入原文逐字节一致。再次选择 5242881 字节文件，读取结束后编辑区仍为 173，主文件仍为原文，点击保存后主配置等于此前的草稿。第二次打开的 AX 调用接近 80 秒，实测后仅将驱动等待上限增至 150 秒，未改变断言。
- cargo test --locked -p flyenv-core --test config_exchange 退出 0。正好 5 MiB 读取成功，多一字节返回 size。保留既有受管路径与链接保护。

PARITY module.nginx nginx.goal.custom nginx.goal.custom.forward d11f6a26e7b1cbbde836bc3a6b487bc504614319 原生打开只更新草稿，另存文件与草稿字节一致，主配置未改。

PARITY module.nginx nginx.goal.custom nginx.goal.custom.reverse d11f6a26e7b1cbbde836bc3a6b487bc504614319 取消另存未生成文件，超限导入后草稿仍为 173，显式保存才改变主配置。
