<script>
  import Art from './Art.svelte'
  export let expanded = false, artwork = false, boosterIds, report
  let opened = expanded
  let selected = null, disk = 'all'
  import { validApp, filterAudit } from './audit.js'
  export let rows, t, busy, request, broken, partial, result, postponed, excluded
  let query = '', reason = 'all', limit = 50, app = ''
  $: labels = { ready:t.ready, hidden:t.hidden, active:t.active, sales:t.sales, complete:t.zeroCards,
    missing:t.noCounter, noCounter:t.noCounter, empty:t.emptyCounter, format:t.unknownFormat,
    noBadge:t.noBadge, unlisted:t.unlisted, confirmed:t.confirmed, cooldown:t.cooldown, excluded:t.skipped }
  $: annotated = rows.map(row => row.detail !== 'ready' ? row :
    postponed.has(row.id) ? {...row,detail:'cooldown'} : excluded.has(row.id) ? {...row,detail:'excluded'} : row)
  $: reasons = [...new Set(annotated.map(row => row.detail))]
  $: matches = filterAudit(annotated,query,reason).filter(r =>
    disk === 'all' || (r.detail !== 'hidden' && (disk === 'eligible' ? boosterIds?.has(r.id) :
      disk === 'cards' ? r.count > 0 : r.installed === (disk === 'installed'))))
  import { Search, ChevronDown } from '@lucide/svelte'
  let list
  $: ordered = expanded ? [...matches].sort((a,b) =>
    Number(!a.name)-Number(!b.name) || (a.name || '').localeCompare(b.name || '')) : matches
  $: visible = ordered.slice(0,limit)
  function reset() {
    limit = 50
    selected = null
    if (list) list.scrollTop = 0
  }
</script>

{#if expanded}
  <div class="top">
    <h1>{t.catalogue} <small>{matches.length}</small></h1>
    <button class="quiet" disabled={busy} on:click={() => request({boosters:true})}>{t.checkBoosters}</button>
    <button disabled={busy} on:click={() => request({owned:true})}>{t.loadOwned}</button>
  </div>
  {@render games()}
{:else}
  <details bind:open={opened}>
    <summary>{t.auditTitle}</summary>
    <div class="tools">
      <button disabled={busy} on:click={() => request({owned:true})}>{t.loadOwned}</button>
      <input aria-label="AppID" placeholder="AppID" inputmode="numeric" maxlength="10" bind:value={app} />
      <button disabled={busy || !validApp(app)} on:click={() => request({lookup:Number(app)})}>{t.lookup}</button>
    </div>
    {@render games()}
  </details>
{/if}

{#snippet games()}
  {#if partial}<p role="status">{t.partialLibrary}</p>{/if}
  {#if result}<p role="status">AppID {result.id} · {result.count == null ? labels[result.detail] : t.cards + ' · ' + result.count}</p>{/if}
  {#if broken && !expanded}<p>{t.badRows} · {broken}</p>{/if}
  <div class="tools">
    <label><Search size={17}/><input type="search" aria-label={t.search} placeholder={t.search} bind:value={query} on:input={reset}/></label>
    <select aria-label={t.byStatus} bind:value={reason} on:change={reset}>
      <option value="all">{t.byStatus}</option>
      {#each reasons as key}<option value={key}>{labels[key] || t.unknown}</option>{/each}
    </select>
    {#if expanded}
      <select aria-label={t.catalogue} bind:value={disk} on:change={reset}>
        <option value="all">{t.all}</option>
        <option value="installed">{t.onDisk}</option>
        <option value="absent">{t.offDisk}</option>
        <option value="cards">{t.cards}</option>
        <option value="eligible" disabled={!boosterIds}>{t.eligible}</option>
      </select>
    {:else}<strong>{matches.length}</strong>{/if}
  </div>
  {#if expanded && broken}<small class="missing">{t.badRows} · {broken}</small>{/if}
  <div class="columns"><span>{t.game}</span><span>{t.byStatus}</span><span>{t.cards}</span></div>
  <ul bind:this={list}>
    {#each visible as row (row.id)}
      <li class:chosen={selected === row.id}>
        {#if row.detail === 'hidden'}
          <div class="private">{t.hidden}</div>
        {:else}
          <button class="entry" aria-expanded={selected === row.id} on:click={() => selected = selected === row.id ? null : row.id}>
            <span class="title">
              {#if expanded && artwork}<span class="thumb"><Art game={row} enabled small/></span>{/if}
              <span>{row.name || 'AppID ' + row.id}
              {#if row.installed != null}<small>{row.installed ? t.onDisk : t.offDisk}</small>{/if}</span>
            </span>
            <span class="state" class:ready={row.detail === 'ready'}>{labels[row.detail] || t.unknown}</span>
            <strong class:hasCards={row.count > 0}>{row.count ?? '—'}</strong>
            <ChevronDown size={16}/>
          </button>
          {#if selected === row.id}
            {@const last = report.find(r => r.id === row.id)}
            <div class="info">
              <div>AppID {row.id}{#if row.minutes != null} · {row.minutes} {t.minute}{/if}
                {#if row.cached} · {t.cache}{:else if row.source === 'confirmed'} · {t.confirmed}{/if}
              </div>
              <button disabled={busy || row.detail === 'sales'} on:click={() => request({lookup:row.id})}>{t.lookup}</button>
              <div>{boosterIds?.has(row.id) ? t.eligible : t.boosters + ' · ' + t.unchecked}</div>
              {#if row.count === 0}<p>{t.boosterRule}</p>{/if}
              {#if last}<p>{t.sessionReport} · {t.earned} {last.earned} · {last.reason ? t[last.reason] : t.cards + ' ' + (last.count ?? '—')}</p>{/if}
            </div>
          {/if}
        {/if}
      </li>
    {:else}<li class="private">{t.empty}</li>{/each}
    {#if matches.length > limit}<li><button on:click={() => limit+=50}>{t.more}</button></li>{/if}
  </ul>
{/snippet}
<style>
  details {margin:16px 0;border-block:1px solid var(--edge);padding:14px 0}
  summary {cursor:pointer;font-weight:600;color:var(--accent)}
  .top,.tools,label,.title {display:flex;gap:10px;align-items:center}
  .top,.tools {flex-wrap:wrap}
  h1 {margin:0 auto 0 0}
  h1 small {display:inline;letter-spacing:normal;font-size:16px;margin-left:6px;font-weight:400}
  .tools {margin:16px 0 8px}
  label,input,select {min-width:0;max-width:100%;padding:9px;background:var(--pane);color:var(--ink);border:1px solid var(--edge);border-radius:6px}
  label,input {flex:1 1 190px}
  label {color:var(--quiet)}
  label input {padding:0;border:none;background:none;outline:none}
  label input::placeholder {color:var(--quiet);opacity:1}
  label:focus-within {border-color:var(--accent)}
  select {max-width:30%}
  ul {padding:0;margin:0;overflow:auto;list-style:none;min-height:0;scrollbar-gutter:stable}
  details ul {max-height:42vh}
  li {border-bottom:1px solid var(--edge)}
  .missing {font-size:13px;margin:0 0 6px}
  .columns,.entry {display:grid;grid-template-columns:minmax(0,1fr) 27% 18% 18px;gap:12px;align-items:center;padding:9px 12px}
  .columns {font-size:13px;border-bottom:1px solid var(--edge);overflow:auto;scrollbar-gutter:stable;flex:none}
  .columns span:nth-child(3),strong {text-align:right}
  .entry {background:transparent;border:0;text-align:left;white-space:normal;height:auto;width:100%;border-radius:0;font-weight:500;overflow-wrap:anywhere}
  .entry:hover,.chosen {background:var(--pane)}
  .chosen {box-shadow:inset 3px 0 var(--accent)}
  .chosen .entry :global(svg.lucide-chevron-down) {transform:rotate(180deg)}
  .title small {display:block;margin-top:3px}
  small,.columns,.state,.info,.private {color:var(--quiet);font-weight:400}
  .state,.info {font-size:14px}
  .ready {color:var(--green)}
  .hasCards {color:var(--accent);font-size:18px}
  .info {display:grid;grid-template-columns:1fr auto;gap:6px;padding:8px 14px 16px}
  .info button {grid-column:2;grid-row:1/3;align-self:center}
  .info p {grid-column:1/-1;margin:4px 0;max-width:68ch}
  .private {padding:14px}
  .entry:focus-visible {outline-offset:-3px}
</style>
