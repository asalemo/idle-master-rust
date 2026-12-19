import { createPrivateKey, createPublicKey, sign, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'

const prefix = '# IdleMaster-Ed25519-v1 '
const domain = 'asalemo/idle-master-rust/updates/v1\n'
const pin = readFileSync(new URL('update.pub', import.meta.url), 'ascii').trim()
const publicJwk = (x) => ({ kty:'OKP', crv:'Ed25519', x:Buffer.from(x,'base64').toString('base64url') })

export function verifyManifest(text, publicKey = pin) {
  const pos = text.indexOf('\n')
  if (pos < 0 || !text.startsWith(prefix)) throw new Error('Unsigned release manifest')
  const signature = text.slice(prefix.length,pos)
  const sums = text.slice(pos+1)
  const key = createPublicKey({ format:'jwk', key:publicJwk(publicKey) })
  if (!/^[A-Za-z0-9+/]{86}==$/.test(signature) ||
      !verify(null,Buffer.from(domain+sums),key,Buffer.from(signature,'base64')))
    throw new Error('Invalid manifest signature')
  return sums
}

export function signManifest(sums, seed, publicKey = pin) {
  if (!seed || Buffer.from(seed,'base64').length !== 32) throw new Error('Missing update signing key')
  const key = createPrivateKey({ format:'jwk',key:{...publicJwk(publicKey),d:Buffer.from(seed,'base64').toString('base64url')} })
  const result = prefix + sign(null,Buffer.from(domain+sums),key).toString('base64') + '\n' + sums
  if (verifyManifest(result, publicKey) !== sums) throw new Error('Update key mismatch')
  return result
}
