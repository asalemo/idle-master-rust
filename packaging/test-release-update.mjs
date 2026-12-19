// Cross-check the Node release signer and Rust verifier without opening the app.
import { generateKeyPairSync } from 'node:crypto'
import { execFileSync } from 'node:child_process'
import { resolve, basename } from 'node:path'
import { signManifest } from './manifest.mjs'
import { digest, version } from './assemble.mjs'

const suffix = { win32:'win32-x64.zip', darwin:'darwin-arm64.tar.gz', linux:'linux-x64.tar.gz' }[process.platform]
const file = resolve('target', 'IdleMaster-' + version + '-' + suffix)
const { privateKey } = generateKeyPairSync('ed25519')
const { x,d } = privateKey.export({format:'jwk'})
const pin = Buffer.from(x,'base64url').toString('base64')
const signed = signManifest(digest(file) + '  ' + basename(file) + '\n', d, pin)
execFileSync('cargo',['test','--locked','--manifest-path','desktop/src-tauri/Cargo.toml','signed_native_package','--','--ignored'],{
  windowsHide:true,stdio:'inherit',env:{...process.env,IDLE_FIXTURE:file,IDLE_FIXTURE_PIN:pin,IDLE_FIXTURE_SUMS:signed}
})
