export function sources(id, wide) {
  if (!Number.isInteger(id) || id <= 0 || id > 4294967295) return []
  return [wide ? 'library_hero' : 'library_600x900', 'header'].flatMap(kind => [
    {kind, local:true},
    {kind, url:'https://cdn.cloudflare.steamstatic.com/steam/apps/' + id + '/' + kind + '.jpg'}
  ]).concat({kind:"icon", local:true})
}
