// Local calendar days, including daylight-saving changes. No game or account keys.
export function daySeries(previous, added = 0, date = new Date()) {
  const clean = {}
  for (let i = 29; i >= 0; i--) {
    const day = new Date(date.getFullYear(), date.getMonth(), date.getDate() - i, 12)
    const key = [day.getFullYear(), day.getMonth() + 1, day.getDate()]
      .map((n) => String(n).padStart(2, '0')).join('-')
    const count = previous?.[key]
    const total = (Number.isSafeInteger(count) && count > 0 ? count : 0) +
      (i === 0 && Number.isSafeInteger(added) && added > 0 ? added : 0)
    if (Number.isSafeInteger(total) && total > 0) clean[key] = total
  }
  return clean
}

// The engine counts active seconds only. A long pause must not reduce the rate.
export function recordSample(samples, { seconds, drops }) {
  if (!Number.isFinite(seconds) || seconds <= 0 || !Number.isSafeInteger(drops) || drops < 0)
    return samples
  const from = samples.length ? samples : [{ seconds: 0, drops: 0 }]
  return [...from.filter((s) => s.seconds >= seconds - 7200 && s.seconds < seconds),
    { seconds, drops }].slice(-242)
}

export function etaSeconds(samples, remaining) {
  if (remaining === 0) return 0
  if (samples.length < 2) return null
  const first = samples[0], last = samples.at(-1)
  const gained = last.drops - first.drops
  if (gained < 3) return null
  return Math.round(remaining * (last.seconds - first.seconds) / gained)
}
