// Redis Commander can print request URLs in rejected-request errors. Filter
// complete lines before they reach its two public, separately owned log files.
const fs = require("node:fs");
const settings = JSON.parse(fs.readFileSync(require("node:path").join(__dirname, "local.json"), "utf8"));
const secrets = [settings.connections[0].password, settings.server.httpAuth.password,
  settings.sso.jwtSharedSecret, Buffer.from("flyenv:" + settings.server.httpAuth.password).toString("base64")];
const literals = [...new Set(secrets.filter(Boolean).flatMap(v => [v, encodeURIComponent(v), JSON.stringify(v).slice(1, -1)]))];
for (const stream of [process.stdout, process.stderr]) {
  const write = stream.write.bind(stream);
  let pending = "";
  let discarding = false;
  stream.write = function (value, encoding, callback) {
    if (typeof encoding === "function") { callback = encoding; encoding = undefined; }
    const chunk = Buffer.isBuffer(value) ? value.toString("utf8") : String(value);
    for (const part of chunk.match(/[^\n]*\n|[^\n]+$/g) || []) {
      if (!discarding) pending += part;
      if (pending.length > 64 * 1024) { pending = ""; discarding = true; }
      if (part.endsWith("\n")) {
        let line = discarding ? "[oversized log line]\n" : pending;
        for (const secret of literals) line = line.split(secret).join("[redacted]");
        write(line.replace(/(access_token=)[^\s&#"']+/gi, "$1[redacted]")
          .replace(/eyJ[\w-]+\.[\w-]+\.[\w-]+/g, "[redacted]"));
        pending = ""; discarding = false;
      }
    }
    if (callback) process.nextTick(callback);
    return true;
  };
}

// A connection kept for this one Redis lifetime closes when the database exits.
// The authenticated connection uses the already attested, private Unix socket;
// an unrelated new process binding the former TCP port cannot receive its password.
const connection = settings.connections[0];
const target = connection.path ? {path: connection.path} : {host: "127.0.0.1", port: connection.port};
const guard = require("node:net").connect(target);
guard.on("error", () => process.exit(1));
guard.on("close", () => process.exit(1));
guard.on("data", () => {});
const {timeout} = JSON.parse(fs.readFileSync(require("node:path").join(__dirname, "watch.json"), "utf8"));
if (timeout > 0) {
  const ping = setInterval(() => guard.write("PING\r\n"), Math.min(30000, timeout * 500));
  ping.unref();
}
