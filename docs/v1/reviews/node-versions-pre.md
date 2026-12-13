# NodeJS 版本管理前审

node_versions_original 未读主清单时从固定原版读取两类管理器、直接下载与切换路径、回归历史并独立采集[34 张图及调用](../evidence/macos/original/node-versions/measurements.md)。对照 [NV1–6](../modules/node-versions.md) 后通过，补充如下。

- NV1、NV2 区分本地刷新、共同探测与远程缓存，未装行复制，当前勾动作、两管理器并存。
- NV3、NV4 列出原版目录删除、摘要差异、实际 env/node 双布局和落盘后刷新失败。安装与首次设置环境分开记录，原版复制路径缺少 v 予以修正。
- NV5、NV6 补来源记忆、代理、工具安装与版本装卸的不同刷新时机、NVM_DIR 差异、跨包操作、非零退出和终端回收。
