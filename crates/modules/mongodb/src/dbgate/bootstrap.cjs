// The npm distribution does not expose an interface setting. Restrict its HTTP server to the
// loopback port chosen by the supervisor, including when another process wins the port race.
const http = require("node:http")
const listen = http.Server.prototype.listen
const port = Number(process.env.PORT)
http.Server.prototype.listen = function (requested, ...args) {
  if (Number(requested) !== port) throw new Error("The private DbGate port is unavailable")
  const callback = args.find(arg => typeof arg === "function")
  return callback ? listen.call(this, port, "127.0.0.1", callback) : listen.call(this, port, "127.0.0.1")
}

// Redact a whole line before native log redirection. Stream chunks can divide a credential.
const { StringDecoder } = require("node:string_decoder")
const token = process.env.PASSWORD
if (token) {
  const basic = Buffer.from(process.env.LOGIN + ":" + token).toString("base64")
  for (const stream of [process.stdout, process.stderr]) {
    const decoder = new StringDecoder("utf8")
    const write = stream.write.bind(stream)
    let line = "", discard = false
    stream.write = function (chunk, encoding, callback) {
      if (typeof encoding === "function") { callback = encoding; encoding = undefined }
      const text = typeof chunk === "string" ? chunk : decoder.write(chunk)
      const parts = text.split("\n")
      for (let i = 0; i < parts.length; i++) {
        if (!discard) line += parts[i]
        if (line.length > 131072) { line = ""; discard = true }
        if (i < parts.length - 1) {
          write(discard ? "[long log line omitted]\n" : line.replaceAll(token,"[redacted]").replaceAll(basic,"[redacted]") + "\n")
          line = ""; discard = false
        }
      }
      if (callback) process.nextTick(callback)
      return true
    }
    process.once("exit", () => {
      if (line && !discard) write(line.replaceAll(token,"[redacted]").replaceAll(basic,"[redacted]") + "\n")
    })
  }
}
