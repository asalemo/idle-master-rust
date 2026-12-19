const reasons = {
  manual: 'manualSkip', active: 'otherActive', complete: 'zeroCards', license: 'license',
  unknown: 'unknownSkip', paused: 'pausedReason', timeout: 'stale', untracked: 'earlySkip'
}
export function reasonKey(code) {
  return Object.hasOwn(reasons,code) ? reasons[code] : 'skipped'
}

// Keep observations independent. Steam can update these sources at different times.
export function observe(list,e,name,now = Date.now()) {
  if (!e.id || !['started','activity','reading','inventory','stalled','skip'].includes(e.type)) return list
  if (e.reason === 'private') return list.filter(r => r.id !== e.id)
  const previous = list.find(r => r.id === e.id)
  if (!previous && !['started','skip'].includes(e.type)) return list
  const row = {...(previous || {id:e.id,name,initial:e.count,confirmed:0,earned:0,seconds:0,at:now})}
  if (e.type === 'started') {
    row.reason = null
    row.inventory = e.inventory
    row.startMinutes ??= e.playMinutes
  }
  if ('tracked' in e) row.tracked = e.tracked
  if ('running' in e) row.others = e.running
  if (e.clock) row.clock = e.clock
  if (e.playMinutes != null) row.minutes = e.playMinutes
  if (e.count != null) row.count = e.count
  if (e.gameSeconds != null) row.seconds = e.gameSeconds
  if (e.earned != null) row.earned = e.earned
  if (e.type === 'inventory') {
    row.inventory = e.available
    row.unmatched = e.unmatched
    if (e.added && e.confirmed > (row.lastTotal ?? 0)) {
      row.lastTotal = e.confirmed
      row.confirmed += e.added
      row.last = now
    }
  }
  if (e.type === 'stalled' || e.type === 'skip') row.reason = reasonKey(e.reason || 'timeout')
  if (e.reason === 'complete' || e.count === 0) {
    row.count = 0
    row.reason = 'zeroCards'
  }
  return previous ? list.map(r => r === previous ? row : r) : [...list,row]
}

export function anonymous(list) {
  return list.map(r => ({
    minutes: Math.floor(r.seconds/60), earned:r.earned, confirmed:r.confirmed,
    tracked:r.tracked, inventory:r.inventory, unmatched:r.unmatched,
    clock:['clockMoved','clockStale','clockUnknown','clockPending'].includes(r.clock) ? r.clock : null,
    reason:Object.values(reasons).includes(r.reason) ? r.reason : null
  }))
}
