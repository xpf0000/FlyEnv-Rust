# NodeJS 用户配置前审

npmrc_pre 不读主清单提取固定原版 Nodejs、Conf、ServerPath、NodeFn、AppNodeFn、BrewStore 和旧回归后，再逐项核对 [NCM1–4](../modules/node-npmrc.md)。主干通过。npmrc_original 独立以原版 renderer 和虚构数据采集[九组双语状态](../evidence/macos/original/node-npmrc/measurements.md)，包括 1ef3d3ee 空文件初始化。

- NCM1 补空文件和缺失的常用区别、四项文件操作禁用而保留模式切换。仅取主目录，不按运行时或项目查找。
- NCM2 补首次与重开模式、导入后立即保存、另存默认名及受保护写入回归。Node 版本没有独立运行服务，不应重启托管项目。
- NCM3 补最后一项复用提示、空值和 8×7 选项。
- NCM4 修正 afb76cb4 与 519fb0a0 历史归因，补重复项、注释、自定义值、连续保存与失去焦点。原版误改注释和遗漏保存不继承。
