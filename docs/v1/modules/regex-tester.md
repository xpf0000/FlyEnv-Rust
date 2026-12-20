# 正则测试 · tool.regex-tester

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 b536c5d548ab3e3c807bbe5a8197c83370374b77，代码 35339c9eed46222fc3635ca80a56b743fdf1d62c。冻结代码 a39c8524b3077388a45dc648a7f1c6e8b7643d8e，COMPLETE。CLOSED 0 / DELTA 0 / NEW 3，R1–R3 VERIFIED，11/11 断言通过。无未通过项，独立前后审通过。当前目标已关闭，停止。

- R1 复用 Tools 入口、收藏和模块生命周期。R2 RegExp 执行和原版异常分支。R3 RandExp 与原生 Canvas。仅收藏使用既有持久化，其他内容随模块释放。不涉及版本、服务、进程、配置、日志、插件、权限或专属 IPC。Windows、Linux 未验。
- [清单](../migration/regex-tester.json) · [前审](../reviews/regex-tester-pre.md) · [后审](../reviews/regex-tester-post.md) · [实机证据和复拍命令](../evidence/macos/regex-tester/README.md)
