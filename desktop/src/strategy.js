const DAY = 86400
export const epoch = () => Math.floor(Date.now() / 1000)
export const profiles = { balanced: 60, quiet: 120, large: 30, manual: null }

// Keep only bounded numeric data. Names, cookies and Steam IDs never go into the cache.
export function cleanCache(value, now = epoch()) {
  const clean = { scope: '', counters: {}, history: {} }
  if (!/^[a-f0-9]{64}$/.test(value?.scope ?? '')) return clean
  clean.scope = value.scope
  for (const [type, width, ttl] of [['counters', 2, 600], ['history', 5, DAY]]) {
    for (const [id, row] of Object.entries(value[type] ?? {}).slice(0, 10000)) {
      if (!/^[1-9]\d{0,9}$/.test(id) || Number(id) > 4294967295 ||
        !Array.isArray(row) || row.length !== width ||
        !row.every((n) => Number.isSafeInteger(n) && n >= 0 && n <= 4294967295)) continue
      const age = now - row.at(-1)
      if (age >= 0 && age < ttl) clean[type][id] = row
    }
  }
  return clean
}

// History rows hold active seconds, observed drops, consecutive timeouts, last count and timestamp.
export function learn(previous, count, seconds, earned, stalled, now = epoch()) {
  const [time = 0, drops = 0, failures = 0, last = count] = previous || []
  const attempts = count < last || earned > 0 ? 0 : failures
  return [time + seconds, drops + earned, stalled && !earned ? attempts + 1 : attempts, count, now]
}

export function deferred(row, count, now = epoch()) {
  return !!row && row[2] >= 2 && count === row[3] && now >= row[4] && now - row[4] < DAY
}

// Keep the vault order and intersect it with the freshly checked, public games.
// Never fill a gap with another game from the library.
export function resumeSelection(ids, games, postponed) {
  if (!ids.length) return []
  const byId = new Map(games.map((game) => [game.id, game]))
  const pending = []
  for (const id of ids) {
    const game = byId.get(id)
    if (game?.count > 0 && !postponed.has(id)) {
      pending.push(game)
      byId.delete(id)
    }
  }
  return pending
}

export function forPlan(cache, plan, live, now = epoch()) {
  const prior = cache.scope === plan.scope ? cleanCache(cache, now).history : {}
  const history = {}
  for (const id of plan.publicIds || []) {
    if (prior[id]) history[id] = prior[id]
  }
  for (const { id, count } of plan.games) {
    const row = prior[id]
    if (row) history[id] = row[3] === count ? row : [row[0], row[1], 0, count, row[4]]
  }
  return cleanCache({ scope: plan.scope, counters: live ? {} : plan.counters, history }, now)
}

export function policyFor(action, profile, cache, enabled, automatic) {
  const { scope, counters, history } = cleanCache(cache)
  const pace = {}
  if (action === 'run') {
    for (const [id, [seconds, drops]] of Object.entries(history)) pace[id] = [seconds, drops]
  }
  return { profile, cache: enabled, scope, pace,
    counters: enabled && !automatic && action === 'preview' ? counters : {} }
}

export function summary(days, date = new Date()) {
  const local = (offset) => {
    const d = new Date(date.getFullYear(), date.getMonth(), date.getDate() - offset, 12)
    return [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-')
  }
  let week = 0
  for (let i = 0; i <= (date.getDay() + 6) % 7; i++) week += days[local(i)] || 0
  return { today: days[local(0)] || 0, week }
}
