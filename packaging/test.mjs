import { signManifest, verifyManifest } from './manifest.mjs'
import { generateKeyPairSync } from 'node:crypto'
import assert from 'node:assert/strict'
import { readFileSync, mkdirSync, mkdtempSync, writeFileSync, readdirSync, rmSync } from 'node:fs'
import { join } from 'node:path'
import { tmpdir } from 'node:os'
import { publish, verify, releaseNotes } from './publish.mjs'
import { assemble, downloads, digest, packageNames } from './assemble.mjs'
import { checksum } from './installer.mjs'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { packageVersions } from './installer.mjs'

const read = (file) => readFileSync(new URL('../' + file, import.meta.url), 'utf8')
const { version } = JSON.parse(read('desktop/src-tauri/tauri.conf.json'))
for (const path of ['Cargo.toml', 'desktop/src-tauri/Cargo.toml']) {
  assert.equal(read(path).match(/^version = "([^"]+)"$/m)?.[1], version, path)
}
for (const path of ['desktop/src/App.svelte', 'docs/GUIDE.md']) {
  assert.ok(read(path).includes(version), path)
}
assert.deepEqual(packageVersions('2.0.0-rc.1'), { msi: '2.0.61', deb: '2.0.0~rc.1' })
assert.deepEqual(packageVersions('2.0.0-rc.2'), { msi: '2.0.62', deb: '2.0.0~rc.2' })
assert.deepEqual(packageVersions('2.0.0-rc.3'), { msi: '2.0.63', deb: '2.0.0~rc.3' })
assert.deepEqual(packageVersions('2.0.0-beta.2'), { msi: '2.0.32', deb: '2.0.0~beta.2' })
assert.deepEqual(packageVersions('2.0.0-rc.4'), { msi: '2.0.64', deb: '2.0.0~rc.4' })
assert.deepEqual(packageVersions('2.0.0-rc.5'), { msi: '2.0.65', deb: '2.0.0~rc.5' })
const stages = [
  '2.0.0-alpha.1',
  '2.0.0-alpha.29',
  '2.0.0-beta.1',
  '2.0.0-beta.2',
  '2.0.0-rc.1',
  '2.0.0-rc.2',
  '2.0.0-rc.3',
  '2.0.0-rc.4',
  '2.0.0-rc.5',
  '2.0.0',
  '2.0.1-alpha.1',
  '2.0.1',
]
const ranks = stages.map((v) => Number(packageVersions(v).msi.split('.')[2]))
assert.ok(ranks.every((v, i) => !i || v > ranks[i - 1]))
for (const v of [
  '2.0',
  '2.0.0-preview.1',
  '2.0.0-beta.0',
  '2.0.0-beta.30',
  '2.0.0+build',
  '256.0.0',
  '2.256.0',
  '2.0.655',
  '2.0.0/../',
]) {
  assert.throws(() => packageVersions(v))
}

// Prove that missing identities fail before compiling, opening a certificate store or submitting a file.
const build = fileURLToPath(new URL('../scripts/build-native.mjs', import.meta.url))
const env = {
  ...process.env,
  IDLE_WINDOWS_THUMBPRINT: '',
  IDLE_MAC_IDENTITY: '',
  IDLE_NOTARY_PROFILE: '',
}
for (const [args, reason] of [
  [['--installer'], /Use --release/],
  [['--release', '--sign'], /existing signing identity/],
  [['--release', '--notarize'], /Notarization requires/],
]) {
  const child = spawnSync(process.execPath, [build, ...args], {
    env,
    encoding: 'utf8',
    timeout: 8000,
    windowsHide: true,
  })
  assert.equal(child.status, 1)
  assert.match(child.stderr, reason)
}
const unsigned = spawnSync(process.execPath, [fileURLToPath(new URL('sign-update.mjs',import.meta.url))], {
  env: { ...env, IDLE_UPDATE_PUBKEY: '', TAURI_SIGNING_PRIVATE_KEY: '', TAURI_SIGNING_PRIVATE_KEY_PATH: '' },
  encoding: 'utf8', windowsHide: true, timeout: 8000,
})
assert.equal(unsigned.status, 1)
assert.match(unsigned.stderr, /existing Tauri signing identity/)
console.log('Installer versions and missing signing identities checked')

const temp = mkdtempSync(join(tmpdir(), 'idle-master-fixture-'))
const output = join(temp, 'bundle')
try {
  assert.throws(() => assemble(temp, output), /seven packages/)
  for (const name of downloads) {
    assert.ok(releaseNotes(version).includes(name))
    const path = join(temp, name)
    writeFileSync(path, 'synthetic ' + name)
    checksum(path)
  }
  const changed = join(temp, downloads[0])
  writeFileSync(changed, 'bad payload')
  assert.throws(() => assemble(temp, output), /Mismatched checksum/)
  writeFileSync(changed, 'synthetic ' + downloads[0])
  assemble(temp, output)
  assert.deepEqual(readdirSync(output).sort(), [...downloads, 'SHA256SUMS.txt'].sort())
  verify(output)
  const pair = generateKeyPairSync('ed25519')
  const {x,d} = pair.privateKey.export({format:'jwk'})
  const sampleSums = readFileSync(join(output,'SHA256SUMS.txt'),'utf8')
  const signed = signManifest(sampleSums,d,x)
  assert.equal(verifyManifest(signed,x),sampleSums)
  assert.throws(() => verifyManifest(signed))
  assert.throws(() => verifyManifest(signed+'x',x))
  assert.throws(() => signManifest(sampleSums,undefined))
  assert.throws(() => signManifest(sampleSums,d))
  assert.throws(() => verifyManifest(sampleSums),/Unsigned release manifest/)
  for (const extra of ['GUIDE.md', 'RELEASE.md', 'demo.mp4', 'extra.zip']) {
    writeFileSync(join(output, extra), 'unexpected')
    assert.throws(() => verify(output), /Unexpected release contents/)
    rmSync(join(output, extra))
  }
  writeFileSync(join(output, 'SHA256SUMS.txt'), 'unexpected')
  assert.throws(() => verify(output), /Incorrect checksum manifest/)

  const next = '3.12.4'
  const tag = 'v' + next
  const files = packageNames(next)
  const future = join(temp, 'future')
  mkdirSync(future)
  const sums = files.map(name => {
    writeFileSync(join(future, name), 'next ' + name)
    return digest(join(future, name)) + '  ' + name
  })
  writeFileSync(join(future, 'SHA256SUMS.txt'), sums.join('\n') + '\n')
  for (const bad of ['v3.12.4-rc.1', 'v3.12.5', '3.12.4', 'v3.12.4+test']) {
    assert.throws(() => publish(future, bad, assert.fail, next), /stable tag/)
  }
  const assets = [...verify(future, next)].map(([name, hash]) => ({
    name, state: 'uploaded', digest: 'sha256:' + hash,
  }))
  let draft = true
  const events = []
  function mock(args, body) {
    if (args[0] === 'api') {
      events.push('check')
      return JSON.stringify({ tag_name: tag, draft, prerelease: false, assets })
    }
    events.push(args[1])
    if (args[1] === 'view') return '123'
    if (args[1] === 'edit') { draft = false; return }
    assert.ok(args.includes('--draft') && args.includes('--verify-tag'))
    assert.deepEqual(args.slice(-8), assets.map(a => join(future, a.name)))
    for (const a of assets) assert.ok(body.includes('/download/' + tag + '/' + a.name))
    assert.doesNotMatch(body, /\.mp4|\/download\/v2\.0\.0\//)
  }
  const original = assets[0].digest
  assets[0].digest = 'wrong'
  assert.throws(() => publish(future, tag, mock, next), /Unverified GitHub asset/)
  assert.equal(draft, true)
  assets[0].digest = original
  events.length = 0
  publish(future, tag, mock, next)
  assert.deepEqual(events, ['create', 'view', 'check', 'edit', 'check'])
  const players = ['README.md', 'docs/README.fr.md'].map(path => {
    const markdown = read(path)
    assert.ok(markdown.includes('/releases/latest)'))
    assert.doesNotMatch(markdown, /releases\/download\/.*\.mp4/)
    return markdown.match(/^https:\/\/github\.com\/user-attachments\/assets\/[a-f0-9-]+$/m)?.[0]
  })
  assert.ok(players.every(Boolean) && players[0] !== players[1])
  console.log('Release simulation passed: two players, seven packages, one manifest and verified draft')
} finally {
  rmSync(temp, { recursive: true, force: true })
}
