// An ephemeral fixture key never leaves this process. No release identity is used.
import { createHash, generateKeyPairSync, randomBytes, sign } from 'node:crypto'
import { mkdtempSync, writeFileSync, rmSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { tmpdir } from 'node:os'
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
const verifier = process.argv[2]
assert.ok(verifier)
const version = JSON.parse(readFileSync(new URL('../desktop/src-tauri/tauri.conf.json',import.meta.url))).version
const dir = mkdtempSync(join(tmpdir(), 'idle-update-test-'))
const file = join(dir,'fixture.bin')
const original = Buffer.from('offline test only')
const b64 = (bytes) => Buffer.from(bytes).toString('base64')
const pack = (...parts) => b64(Buffer.concat(parts))
const id = randomBytes(8)
const {privateKey, publicKey} = generateKeyPairSync('ed25519')
function encoded(key) {
  const raw = key.export({ type:'spki', format:'der' }).subarray(-32)
  return b64('untrusted comment: fixture\n'+pack(Buffer.from('Ed'),id,raw)+'\n')
}
function signature(comment) {
  const bytes = sign(null, createHash('blake2b512').update(original).digest(), privateKey)
  const global = sign(null, Buffer.concat([bytes,Buffer.from(comment)]), privateKey)
  return b64('untrusted comment: test\n' + pack(Buffer.from('ED'),id,bytes) +
    '\ntrusted comment: ' + comment + '\n' + b64(global) + '\n')
}
function check(expected, payload, comment, key = publicKey) {
  writeFileSync(file, payload)
  writeFileSync(file+'.sig', signature(comment))
  const result = spawnSync(verifier,[file],{env:{...process.env,IDLE_UPDATE_PUBKEY:encoded(key)},
    windowsHide:true,encoding:'utf8',timeout:8000})
  assert.equal(result.status,expected, result.error?.message || result.stderr)
}
try {
  const comment = 'timestamp:1\tversion:'+version
  check(0, original, comment)
  check(1, Buffer.from('changed'), comment)
  check(1, original, 'version:0.1.0')
  check(1, original, 'timestamp:1')
  check(1, original, comment+'\tversion:'+version)
  check(1, original, comment, generateKeyPairSync('ed25519').publicKey)
  console.log('Offline update signature accepted. Tampering, version errors and unrelated keys rejected.')
} finally {
  rmSync(dir,{recursive:true,force:true})
}
