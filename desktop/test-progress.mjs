import assert from 'node:assert/strict'
import { daySeries, recordSample, etaSeconds } from './src/progress.js'

const today = new Date(2026, 11, 12, 15, 0)
const past = { '2026-11-12': 4, '2026-11-13': 2, '2026-12-13': 1, bad: 6, '2026-11-14': -3 }
const saved = daySeries(past, 1, today)
assert.deepEqual(saved, { '2026-11-13': 2, '2026-12-12': 1 })
assert.deepEqual(daySeries(saved, 2, today), { '2026-11-13': 2, '2026-12-12': 3 })
assert.deepEqual(daySeries(null, 0, today), {})
assert.deepEqual(daySeries(saved, 0, new Date(2027, 0, 15)), {})

let samples = []
const add = (seconds, drops) => (samples = recordSample(samples, { seconds, drops }))
add(60, 2)
assert.equal(etaSeconds(samples, 10), null)
add(120, 3)
assert.equal(etaSeconds(samples, 10), 400)
add(180, 3)
assert.equal(etaSeconds(samples, 10), 600)
add(9000, 3)
assert.equal(etaSeconds(samples, 10), null)
assert.equal(etaSeconds(samples, 0), 0)
for (let i = 1; i <= 800; i++) add(9000 + i * 30, 3 + Math.floor(i / 2))
assert.ok(samples.length <= 242)
assert.equal(etaSeconds(samples, 5), 300)
console.log('History retention, active-time estimates and idle windows passed')
