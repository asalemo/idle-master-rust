import { signManifest } from './manifest.mjs'
import { verify } from './publish.mjs'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const directory = process.argv[2]
verify(directory)
const file = join(directory,'SHA256SUMS.txt')
const signed = signManifest(readFileSync(file,'utf8'),process.env.IDLE_UPDATE_SIGNING_KEY)
writeFileSync(file,signed)
console.log('Verified release signature against pinned public key')
