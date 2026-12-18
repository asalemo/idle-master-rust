export function mergeOwned(rows, owned) {
  const games = new Map(rows.map(row => [row.id, row]))
  for (const game of owned) {
    const row = games.get(game.id)
    if (row?.detail === 'hidden') continue
    games.set(game.id, game.detail === 'hidden' ? game : { ...game, ...row, name: row?.name || game.name })
  }
  return [...games.values()]
}

export function validApp(value) {
  return /^[1-9]\d{0,9}$/.test(value) && Number(value) <= 4294967295
}

export function filterAudit(rows, query, reason) {
  const term = query.trim().toLowerCase()
  return rows.filter(row => (reason === 'all' || reason === row.detail) &&
    (row.detail !== 'hidden' || reason === 'hidden' || term === String(row.id)) &&
    (!term || String(row.id) === term || row.name?.toLowerCase().includes(term)))
}
