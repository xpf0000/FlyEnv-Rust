# COMPLETE — SSL证书工具 macOS V1

`tool.SSLMake` · Tools → Development → SSL证书。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 85394a5fa7c8d99930a82e3a8d5c1615a2e3ca20，签发 fde13b0a，冻结生产代码 4246bd4f。结案提交仅补测试、截图、索引和记录。

NEW 5 → VERIFIED 5，15/15 PASSED，CLOSED 和 DELTA 均 0。没有继续项。仅 macOS arm64，Windows Tool.win 和 Linux 未运行。不含站点 MkCert、系统信任及发行包。入口已有未提交的 Tools 共享视觉修改保留于工作树，未混入提交。

[行为断言](../migration/sslmake.json) · [前审](../reviews/tools-ssl-pre.md) · [后审](../reviews/tools-ssl-post.md) · [实测与边界](../evidence/macos/sslmake/README.md)

页面拥有输入与校验，Tools 实例拥有单次生成的快照、忙状态和提示。切页清草稿，生成继续，返回前禁止重复提交。无独立取消按钮。Rust 平台监管每个命令及退出回收。叶证书发布后才提示，确认定位根文件，关闭不定位。无旧数据转换，收藏沿用工具 ID。需复现时按断言选择 `python3 -B tests/ui/verify-ssl.py wide narrow issue panels` 的单个参数。
