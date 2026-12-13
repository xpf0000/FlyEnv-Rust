# SDKMAN 首次安装前审

erlang_visual 独立核对原版，再比对 [sdkman.manager-bootstrap](../modules/sdkman-bootstrap.md)。补入缺失时不主动探测、已安装后命令失败仍应保留表、安装结束待确认、不刷新无关安装表和跨页任务回收。已删除 sdkman-java-parser-test.ts 只测解析，未发现原版首装专项回归。命令串联依据 318f9565。安装前确认、SDKMAN_DIR 与失败状态是有意保留的适配。通过前审，后续验证以私有命令环境为限。
