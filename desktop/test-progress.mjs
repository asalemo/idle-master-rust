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

import { cleanCache, forPlan, policyFor, summary, learn, deferred, resumeSelection } from './src/strategy.js'

const timestamps = { '2026-12-06': 50, '2026-12-07': 2, '2026-12-12': 3, '2026-12-13': 5 }
assert.deepEqual(summary(timestamps, today), { today: 3, week: 5 })
assert.deepEqual(summary(timestamps, new Date(2026, 11, 13)), { today: 5, week: 10 })
assert.deepEqual(summary(timestamps, new Date(2026, 11, 14)), { today: 0, week: 0 })
const now = Math.floor(Date.now() / 1000)
const first = learn(undefined, 4, 180, 0, true, now)
const second = learn(first, 4, 180, 0, true, now)
assert.ok(!deferred(first, 4, now))
assert.ok(deferred(second, 4, now))
assert.ok(!deferred(second, 3, now))
assert.ok(!deferred(second, 4, now + 86400))
assert.deepEqual(learn(first, 3, 300, 1, true, now), [480, 1, 0, 3, now])
const scope = 'a'.repeat(64)
const cache = cleanCache({ scope, token: 'discard', counters: {
  1: [4, now], 2: [0, now - 600], 3: [0, now + 1], 4: ['invalid', now], bad: [0, now],
}, history: {1: second, 2: first} }, now)
assert.deepEqual(cache, {scope, counters: {1:[4, now]}, history: {1: second, 2: first}})
const live = forPlan(cache, {scope, publicIds:[1,3], games:[{id:3,count:4}]}, true, now)
assert.deepEqual(live, {scope, history:{1:second}, counters:{}})
assert.deepEqual(forPlan(cache, {scope:'b'.repeat(64), games:[{id:1,count:4}]}, false, now).history, {})
assert.deepEqual(policyFor('run', 'large', live, true, false).pace, {1:[360,0]})
for(const [action,enabled,automatic] of [['run',true,false],['diagnose',true,false],['preview',false,false],['preview',true,true]]) {
  assert.deepEqual(policyFor(action, 'balanced', cache, enabled, automatic).counters, {})
}
assert.deepEqual(policyFor('preview','quiet',cache,true,false).counters, {1:[4,now]})
const library = [3, 0, null, 2, 1, 8].map((count, i) => ({ id: i + 1, count }))
const savedOrder = [5, 2, 4, 3, 1, 10, 5]
assert.deepEqual(resumeSelection(savedOrder, library, new Set([4])).map(g => g.id), [5, 1])
assert.deepEqual(resumeSelection(savedOrder, library, new Set([5, 4, 1])), [])
assert.deepEqual(resumeSelection([], library, new Set()), [])
console.log('Scoped cache, cooldown, profile inputs and calendar boundaries passed')

import { validApp, mergeOwned, filterAudit } from './src/audit.js'
for (const value of ['0','-1','1e2','01','4294967296','123abc']) assert.equal(validApp(value),false)
assert.equal(validApp('4294967295'),true)
const audit = mergeOwned([{id:1,detail:'hidden'},{id:2,detail:'complete',count:0}],
  [{id:1,name:'secret'},{id:2,name:'Visible',detail:'unlisted'},{id:3,name:'Extra',detail:'unlisted'}])
assert.equal(JSON.stringify(audit).includes('secret'), false)
assert.equal(filterAudit(audit,'','all').length,2)
assert.equal(filterAudit(audit,'1','all')[0].detail,'hidden')
assert.equal(filterAudit(audit,'vis','complete')[0].count,0)
assert.equal(filterAudit(audit,'','unlisted')[0].id,3)

import { observe, anonymous } from './src/report.js'
let report = []
const push = event => report = observe(report,{id:531793,...event},'Sensitive title',123456789)
push({type:'started',count:4,playMinutes:120})
push({type:'reading',count:4,gameSeconds:600,tracked:false,clock:'clockPending'})
push({type:'inventory',available:true,unmatched:1,added:0})
assert.equal(report[0].confirmed,0)
assert.equal(report[0].unmatched,1)
push({type:'reading',count:3,gameSeconds:900,earned:1})
push({type:'inventory',available:true,unmatched:0,added:1,confirmed:1})
push({type:'inventory',available:true,unmatched:0,added:1,confirmed:1})
assert.equal(report[0].confirmed,1)
push({type:'skip',reason:'manual'})
push({id:9,type:'skip',reason:'complete'})
assert.deepEqual(report.map(r=>r.reason),['manualSkip','zeroCards'])
assert.doesNotMatch(JSON.stringify(anonymous(report)),/Sensitive|531793|123456789/)
push({type:'skip',reason:'private'})
assert.deepEqual(report.map(r=>r.id),[9])
