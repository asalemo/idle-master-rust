<script>
  import { validApp, filterAudit } from './audit.js'
  export let rows, t, busy, request, broken, partial, result, postponed, excluded
  let query = '', reason = 'all', limit = 50, app = ''
  $: labels = { ready:t.ready, hidden:t.hidden, active:t.active, sales:t.sales, complete:t.zeroCards,
    missing:t.noCounter, noCounter:t.noCounter, empty:t.emptyCounter, format:t.unknownFormat,
    noBadge:t.noBadge, unlisted:t.unlisted, confirmed:t.confirmed, cooldown:t.cooldown, excluded:t.skipped }
  $: annotated = rows.map(row => row.detail !== 'ready' ? row :
    postponed.has(row.id) ? {...row,detail:'cooldown'} : excluded.has(row.id) ? {...row,detail:'excluded'} : row)
  $: reasons = [...new Set(annotated.map(row => row.detail))]
  $: matches = filterAudit(annotated,query,reason)
</script>
<details>
  <summary>{t.auditTitle} · {t.snapshot}</summary>
  <div class="tools">
    <button disabled={busy} on:click={() => request({owned:true})}>{t.loadOwned}</button>
    <input aria-label="AppID" placeholder="AppID" inputmode="numeric" maxlength="10" bind:value={app} />
    <button disabled={busy || !validApp(app)} on:click={() => request({lookup:Number(app)})}>{t.lookup}</button>
  </div>
  {#if partial}<p role="status">{t.partialLibrary}</p>{/if}
  {#if result}<p role="status">AppID {result.id} · {result.count == null ? labels[result.detail] : t.cards + ' · ' + result.count}</p>{/if}
  {#if broken}<p>{t.badRows} · {broken}</p>{/if}
  <div class="tools">
    <input type="search" aria-label={t.search} placeholder={t.search} bind:value={query} on:input={() => limit=50}/>
    <select aria-label={t.byStatus} bind:value={reason} on:change={() => limit=50}>
      <option value="all">{t.all}</option>
      {#each reasons as key}<option value={key}>{labels[key] || t.unknown}</option>{/each}
    </select>
    <strong>{matches.length}</strong>
  </div>
  <ul>
    {#each matches.slice(0,limit) as row (row.id)}
      <li><span>{row.name || ''} <small>AppID {row.id}</small></span>
        <span>{labels[row.detail] || t.unknown}{row.cached ? ' · ' + t.cache : row.source === 'confirmed' ? ' · ' + t.confirmed : ''}</span>
        <strong title={t.cards}>{row.count ?? '—'}</strong></li>
    {:else}<li>{t.empty}</li>{/each}
  </ul>
  {#if matches.length > limit}<button on:click={() => limit+=50}>{t.more}</button>{/if}
</details>
<style>
  details { margin: 16px 0; border-block: 1px solid var(--edge); padding: 14px 0 }
  summary { cursor:pointer; font-weight:600; color:var(--accent) }
  .tools {display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin-top:12px}
  input,select {min-width:0;max-width:100%;padding:8px;background:var(--bg);color:var(--ink);border:1px solid var(--edge);border-radius:5px}
  input {flex:1 1 115px}
  ul {padding:0;max-height:42vh;overflow:auto}
  li {display:grid;grid-template-columns: minmax(0,1.3fr) minmax(0,1fr) 3ch;gap:10px;padding:8px;border-bottom:1px solid var(--edge);overflow-wrap:anywhere}
  small, li span:nth-child(2){color:var(--quiet);font-size:13px}
  small {display:block}
</style>
