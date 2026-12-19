import { verifyManifest } from './manifest.mjs'
import { execFileSync } from 'node:child_process'
import { readFileSync, readdirSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { digest, packageNames, version } from './assemble.mjs'

const project = 'asalemo/idle-master-rust'
const manifest = 'SHA256SUMS.txt'
const stable = /^v(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)$/
const template = readFileSync(new URL('../docs/RELEASE.md', import.meta.url), 'utf8')

// The checked-in page is also readable directly on GitHub.
export function releaseNotes(v) {
  const previous = template.match(/^# Idle Master Rust (\S+)/)?.[1]
  if (!previous) throw new Error('Missing release heading')
  const body = template.replace(/^# [^\n]+\n/, '').trim()
    .replaceAll('/releases/download/v' + previous + '/', '/releases/download/v' + v + '/')
    .replaceAll('IdleMaster-' + previous + '-', 'IdleMaster-' + v + '-')
  const links = [...body.matchAll(/\]\(([^)]+\/releases\/download\/[^)]+)\)/g)].map(m => m[1])
  const base = 'https://github.com/' + project + '/releases/download/v' + v + '/'
  if (links.length !== 8 || ![...packageNames(v), manifest].every(name => links.includes(base + name)))
    throw new Error('Release links do not match downloads')
  return body
}

export function verify(dir, v = version) {
  const packages = packageNames(v)
  const files = [...packages, manifest]
  const entries = readdirSync(dir, { withFileTypes: true })
  if (entries.length !== files.length || entries.some(e => !e.isFile() || !files.includes(e.name)))
    throw new Error('Unexpected release contents')
  const hashes = new Map(files.map(name => [name, digest(join(dir, name))]))
  const sums = packages.map(name => hashes.get(name) + '  ' + name).join('\n') + '\n'
  const text = readFileSync(join(dir, manifest), 'utf8')
  const checked = text.startsWith('#') ? verifyManifest(text) : text
  if (checked !== sums) throw new Error('Incorrect checksum manifest')
  return hashes
}

function github(args, input) {
  return execFileSync('gh', args, { input, encoding: 'utf8', stdio: ['pipe', 'pipe', 'inherit'] })
}

export function publish(dir, tag, gh = github, v = version) {
  if (!stable.test(tag) || tag !== 'v' + v) throw new Error('Expected a matching stable tag')
  const hashes = verify(dir, v)
  if (gh === github) verifyManifest(readFileSync(join(dir,manifest), "utf8"))
  const paths = [...hashes.keys()].map(name => join(dir, name))
  // Create only. Never replace an existing release or its assets on a rerun.
  gh(['release', 'create', tag, '--repo', project, '--verify-tag', '--draft',
    '--title', 'Idle Master Rust ' + v, '--notes-file', '-', ...paths], releaseNotes(v))
  // Read digests from the REST response even on CLI versions that omit them.
  const id = gh(['release', 'view', tag, '--repo', project, '--json', 'databaseId', '--jq', '.databaseId']).trim()
  if (!/^\d+$/.test(id)) throw new Error('Missing GitHub release ID')
  function check(draft) {
    const data = JSON.parse(gh(['api', 'repos/' + project + '/releases/' + id]))
    const assets = new Map(data.assets.map(a => [a.name, a]))
    if (data.tag_name !== tag || data.draft !== draft || data.prerelease ||
        assets.size !== hashes.size || data.assets.length !== hashes.size)
      throw new Error('Unexpected release metadata')
    for (const [name, hash] of hashes) {
      const file = assets.get(name)
      if (file?.state !== 'uploaded' || file.digest !== 'sha256:' + hash)
        throw new Error('Unverified GitHub asset: ' + name)
    }
  }
  check(true)
  gh(['release', 'edit', tag, '--repo', project, '--draft=false', '--latest'])
  check(false)
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const dir = process.argv[2]
  if (process.argv.length === 3) {
    verify(dir)
    releaseNotes(version)
    console.log('Verified seven packages, checksum manifest and download links')
  } else if (process.argv.length === 4) publish(dir, process.argv[3])
  else throw new Error('Usage: node packaging/publish.mjs <directory> [stable tag]')
}
