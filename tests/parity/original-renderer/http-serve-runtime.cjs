const assert = require("node:assert/strict")
const http = require("node:http")
const os = require("node:os")
const fs = require("node:fs/promises")
const path = require("node:path")

const stockListen = http.Server.prototype.listen
const listenRequests = []
// The original asks Node for dynamic all-interface binding. Keep the temporary
// probe reachable only from local loopback while observing the untouched call.
http.Server.prototype.listen = function (port, callback) {
  listenRequests.push([port, typeof callback])
  return stockListen.call(this, port, "127.0.0.1", callback)
}
const physicalFixture = {
  "lo0": [{ family:"IPv4", internal:true, address:"127.0.0.1" }],
  "utun1": [{ family:"IPv4", internal:false, address:"192.168.3.2" }],
  "en2": [{ family:"IPv4", internal:false, address:"10.4.2.9" }],
  "en0": [{ family:"IPv6", internal:false, address:"fe80::1" },{ family:"IPv4", internal:false, address:"192.168.3.8" }],
}
let interfaces = physicalFixture
os.networkInterfaces = () => interfaces
const server = require("./upstream.cjs").default
const originalLog = console.log
console.log = () => {}

function request(port, route, {method = "GET",headers = {}} = {}) {
  return new Promise((resolve,reject) => {
    const req = http.request({hostname:"127.0.0.1", port, method, path:route, headers, agent:false}, response => {
      const parts = []
      response.on("data",data => parts.push(data))
      response.on("end",() => resolve({status:response.statusCode,headers:response.headers,body:Buffer.concat(parts).toString()}))
      response.on("error",reject)
    })
    req.on("error",reject)
    req.setTimeout(4000,()=>req.destroy(new Error("private request timeout")))
    req.end()
  })
}

async function main() {
  const fixture = await fs.mkdtemp(path.join(os.tmpdir(), "flyenv-http-runtime-"))
  const first = path.join(fixture,"站点 example")
  const second = path.join(fixture,"second")
  const missing = path.join(fixture,"unfinished")
  try {
    await fs.mkdir(path.join(first,"sub"),{recursive:true})
    await fs.mkdir(second)
    for (const [root,name,body] of [
      [first,"index.html","<p>private-fixture</p>"],[first,"about.html","<p>about</p>"],
      [first,"sub/child.txt","private child"],[first,"你好 space.txt","hello world"],
      [first,"hello.php","<?php echo 'static';"],[first,"styles.css","html {}"],
      [second,"item.txt","independent fixture"],[second,".DS_Store","hidden listing fixture"],
    ]) await fs.writeFile(path.join(root,name),body)
    await fs.symlink("about.html",path.join(first,"shortcut.html"))
    assert.equal(await server.stop(first),first)
    const [a,b] = await Promise.all([server.start(first),server.start(second)])
    assert.notEqual(a.port,b.port)
    assert.deepEqual(a.host, ["localhost","192.168.3.8","10.4.2.9"].map(host=>"http://"+host+":"+a.port+"/"))
    assert.deepEqual(b.host, ["localhost","192.168.3.8","10.4.2.9"].map(host=>"http://"+host+":"+b.port+"/"))
    assert.deepEqual(listenRequests,[[0,"function"],[0,"function"]])
    const main = await request(a.port,"/")
    assert.equal(main.status,200)
    assert.equal(main.body,"<p>private-fixture</p>")
    assert.match(main.headers["content-type"],/^text\/html/)
    for(const header of ["origin","headers","methods"]) assert.equal(main.headers["access-control-allow-"+header],"*")
    const head = await request(a.port,"/",{method:"HEAD"})
    assert.equal(head.status,200)
    assert.equal(head.body,"")
    assert.equal(head.headers["content-length"],main.headers["content-length"])
    const html = await request(a.port,"/about.html")
    const shortHtml = await request(a.port,"/about")
    assert.equal(html.status,301)
    assert.equal(html.headers.location,"/about")
    assert.equal(shortHtml.body,"<p>about</p>")
    const css = await request(a.port,"/styles.css")
    assert.equal(css.status,200)
    assert.match(css.headers["content-type"],/^text\/css/)
    const encoded = "/"+encodeURIComponent("你好 space.txt")
    assert.equal((await request(a.port,encoded)).body,"hello world")
    const partial = await request(a.port,encoded,{headers:{Range:"bytes=1-3"}})
    assert.equal(partial.status,206)
    assert.equal(partial.body,"ell")
    assert.equal(partial.headers["content-range"],"bytes 1-3/11")
    assert.equal((await request(a.port,encoded,{headers:{Range:"bytes=200-300"}})).status,416)
    const sub = await request(a.port,"/sub/")
    assert.match(sub.body,/child.txt/)
    assert.match(sub.headers["content-type"],/^text\/html/)
    const listed = await request(b.port,"/",{headers:{Accept:"application/json"}})
    assert.equal(listed.status,200)
    assert.match(listed.headers["content-type"],/^application\/json/)
    assert.match(listed.body,/item.txt/)
    assert.doesNotMatch(listed.body,/\.DS_Store/)
    assert.equal((await request(a.port,"/item.txt")).status,404)
    assert.equal((await request(b.port,"/item.txt")).body,"independent fixture")
    const php = await request(a.port,"/hello.php")
    assert.equal(php.body,"<?php echo 'static';")
    assert.equal((await request(a.port,"/shortcut")).status,404)
    await server.stop(a.path)
    await assert.rejects(request(a.port,"/"),{code:"ECONNREFUSED"})
    assert.equal((await request(b.port,"/item.txt")).status,200)
    const replacement = await server.start(b.path)
    await assert.rejects(request(b.port,"/"),{code:"ECONNREFUSED"})
    assert.equal((await request(replacement.port,"/item.txt")).body,"independent fixture")
    interfaces = {utun2:physicalFixture.utun1,utun3:[{family:"IPv4",internal:false,address:"100.70.1.2"}]}
    const absent = await server.start(missing)
    assert.deepEqual(absent.host, ["localhost","192.168.3.2"].map(host=>"http://"+host+":"+absent.port+"/"))
    assert.equal((await request(absent.port,"/")).status,404)
    interfaces = {lo0:physicalFixture.lo0}
    const alone = await server.start(first)
    assert.deepEqual(alone.host,["http://localhost:"+alone.port+"/"])
    await server.stopAll()
    for(const port of [replacement.port,absent.port,alone.port]) await assert.rejects(request(port,"/"),{code:"ECONNREFUSED"})
    originalLog(JSON.stringify({
      stockBindingCall:listenRequests, independentRoots:true, defaultIndex:true, htmlRedirect:html.status,
      htmlShort:shortHtml.status, ranged:partial.status, head:head.status, missing404:true,
      MIME:true, directoryListingHtmlAndJson:true, rawPHP:true, directSymlink404:true,
      missingRootStartSucceedsAndReturns404:true, physicalOrdering:true, virtualFallback:true, localhostOnlyWithoutCandidates:true,
      stopClosesSocket:true, stopAllClosesSockets:true,
    },null,2))
  } finally {
    await server.stopAll()
    http.Server.prototype.listen = stockListen
    await fs.rm(fixture,{recursive:true,force:true})
  }
}
main().catch(error=>{console.error(error);process.exitCode=1})
