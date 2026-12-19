<script>
  import { anonymous } from './report.js'
  export let report, t, duration, language, health = false, inventoryCheck
  $: last = Math.max(0,...report.map(r => r.last || 0))
  $: latest = report.at(-1)
</script>
<h2>{health ? t.health : t.sessionReport} · {report.length}</h2>
{#if health}
  <p>{t.lastCard} · {last ? new Date(last).toLocaleTimeString(language) : '—'}</p>
  <p>{t.inventoryCheck} · {!inventoryCheck ? t.unchecked : latest?.inventory === false ? t.inventoryUnavailable : latest?.inventory ? t.confirmed : t.unchecked}</p>
  {#if report.some(r => r.seconds && !r.earned) && !report.some(r => r.earned)}<p>{t.noEvidence}</p>{/if}
  {#if report.length}
    <details><summary>{t.anon}</summary>
      <textarea aria-label={t.anon} readonly rows="8" on:focus={e => e.currentTarget.select()} value={JSON.stringify(anonymous(report), null, 2)}></textarea>
    </details>
  {/if}
{/if}
{#each (health ? report.slice(-1) : report) as r (r.id)}
  <article>
    <strong>{new Date(r.at).toLocaleTimeString(language)} · {r.name}</strong>
    <div>{t.elapsed} · {duration(r.seconds,t)} · {t.cards} · {r.initial ?? '—'} → {r.count ?? '—'}</div>
    <div>{t.earned} · {r.earned} · {t.inventoryCount} · {r.inventory ? r.confirmed : '—'}</div>
    {#if r.unmatched}<div>{t.unmatched} · {r.unmatched}</div>{/if}
    {#if r.seconds || r.tracked != null}
      <div>{r.tracked == null ? t.trackingUnknown : r.tracked ? t.tracked : t.notTracked} · {t.otherGames} · {r.others ?? '—'}</div>
      <div>{t[r.clock || 'clockUnknown']} · {r.startMinutes ?? '—'} → {r.minutes ?? '—'} {t.minute}</div>
    {/if}
    {#if r.reason}<strong>{t[r.reason]}</strong>{/if}
  </article>
{/each}
<style>
  article {padding:12px 0;border-bottom:1px solid var(--edge);overflow-wrap:anywhere;line-height:1.55}
  article div {color:var(--quiet);font-size:13px}
  textarea {width:100%;background:var(--bg);color:var(--ink)}
  summary {cursor:pointer;color:var(--accent)}
</style>
