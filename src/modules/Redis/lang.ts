import { registerMessages } from "../../lang/index"
registerMessages("redis", {
  openPanel: ["Open Redis Commander", "打开 Redis Commander"],
  openingPanel: ["Opening Redis Commander…", "正在打开 Redis Commander…"],
  installingPanel: ["Installing Redis Commander for the first time…", "正在首次安装 Redis Commander…"],
  browserError: ["Could not open Redis Commander in the browser. Open it again to retry.", "浏览器未能打开 Redis Commander，请点击重试。"],
  invalidPanel: ["Redis Commander returned an invalid local address.", "Redis Commander 返回了无效的本机地址。"],
  selectNode: ["Select an installed version in NodeJS before opening Redis Commander.", "请先在 NodeJS 中选择已安装的版本，再打开 Redis Commander。"],
  serverLog: ["Server log", "服务日志"],
  port: ["Port", "端口"],
  maxclients: ["Maximum connections", "最大连接数"],
  timeout: ["Idle connection timeout, 0 indicates continuous opening", "空闲连接超时时间,0表示不断开"],
  databases: ["Number of databases", "数据库数量"],
  requirepass: ["Redis password", "Redis密码"],
  maxmemory: ["Byte, maximum memory usage, 0 indicates no limit", "字节, 最大使用内存，0表示不限制"],
})
