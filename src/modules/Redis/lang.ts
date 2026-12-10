import { registerMessages } from "../../lang/index"
registerMessages("redis", {
  serverLog: ["Server log", "服务日志"],
  port: ["Port", "端口"],
  maxclients: ["Maximum connections", "最大连接数"],
  timeout: ["Idle connection timeout, 0 indicates continuous opening", "空闲连接超时时间,0表示不断开"],
  databases: ["Number of databases", "数据库数量"],
  requirepass: ["Redis password", "Redis密码"],
  maxmemory: ["Byte, maximum memory usage, 0 indicates no limit", "字节, 最大使用内存，0表示不限制"],
})
