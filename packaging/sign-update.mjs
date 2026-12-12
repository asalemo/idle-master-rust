// Run only on a trusted host after native signing, packaging and verification.
// The release key is inherited only by the official Tauri signing command.
import { createHash } from 'node:crypto'
import { spawnSync } from 'node:child_process'
import { existsSync, readFileSync, statSync } from 'node:fs'
import { dirname, join, basename } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = dirname(dirname(fileURLToPath(import.meta.url)))
const { version } = JSON.parse(readFileSync(join(root, 'desktop/src-tauri/tauri.conf.json')))
const win = process.platform === 'win32'
if (!process.env.IDLE_UPDATE_PUBKEY?.trim() ||
    !(process.env.TAURI_SIGNING_PRIVATE_KEY_PATH || process.env.TAURI_SIGNING_PRIVATE_KEY))
  throw new Error('Provide an existing Tauri signing identity and the pinned public key')
if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error('Integrated updates require a stable version')
if (!(win && process.arch === 'x64') && !(process.platform === 'darwin' && process.arch === 'arm64'))
  throw new Error('Unsupported automatic update target')
const verifier = join(root, 'desktop/src-tauri/target/release/examples', win ? 'verify_update.exe' : 'verify_update')
const suffix = win ? 'win32-x64.msi' : 'darwin-arm64.app.tar.gz'
const payload = join(root, 'target', 'IdleMaster-' + version + '-' + suffix)
if (!existsSync(verifier) || statSync(payload).size > 128 * 1024 * 1024)
  throw new Error('Use a verified build and a supported payload')
if (existsSync(payload + '.sig')) throw new Error('A signature already exists for this payload')
const digest = createHash('sha256').update(readFileSync(payload)).digest('hex')
if (readFileSync(payload+'.sha256','utf8').trim() !== digest+'  '+basename(payload))
  throw new Error('The built payload has changed')
const clean = { ...process.env }
for (const key of Object.keys(clean)) if (key.startsWith('TAURI_SIGNING_')) delete clean[key]
function run(command, args, signing = false) {
  const result = spawnSync(command,args,{cwd:root,env:signing?process.env:clean,stdio:'ignore',timeout:120000,windowsHide:true})
  if (result.status !== 0) throw new Error('Release check failed for ' + basename(command) + '. Do not publish this update.')
}
if (win) {
  if (!clean.IDLE_WINDOWS_THUMBPRINT) throw new Error('Windows signing identity required')
  clean.IDLE_SIGNED_INSTALLER = payload
  run('powershell.exe',['-NoProfile','-NonInteractive','-Command',
    '$s = Get-AuthenticodeSignature -LiteralPath $env:IDLE_SIGNED_INSTALLER; if ($s.Status -ne "Valid" -or $s.SignerCertificate.Thumbprint -ne $env:IDLE_WINDOWS_THUMBPRINT) {exit 1}'])
} else {
  const app = join(root, 'target/packaged/Idle Master.app')
  run('codesign',['--verify','--deep','--strict',app])
  run('spctl',['--assess','--type','execute',app])
}
run('cargo',['tauri','signer','sign','--app-version',version,payload],true)
run(verifier,[payload])
console.log('Verified version-bound signature for',basename(payload))
