import assert from "node:assert/strict"
import { copyCommand } from "../../src/modules/Nodejs/Versions/Copy.ts"
assert.equal(copyCommand("fnm", "22.14.0", ""), "fnm use 22.14.0")
assert.equal(copyCommand("nvm", "20.18.1", ""), "nvm use 20.18.1")
assert.equal(copyCommand("default", "22.14.0", "/path with space/nodejs"), 'export PATH="/path with space/nodejs/v22.14.0/bin:$PATH"')
const bin = '/legacy/$HOME/"node"/v22.14.0/bin/node'
assert.equal(copyCommand("default", "22.14.0", "/other", {bin}),
  'export PATH="/legacy/\\$HOME/\\"node\\"/v22.14.0/bin:$PATH"')
console.log("Copy commands for FlyEnv, fnm and nvm verified")
