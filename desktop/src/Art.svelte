<script>
  export let game
  export let enabled
  export let wide = false
  export let small = false
  import { invoke } from '@tauri-apps/api/core'
  import { sources } from './artwork.js'
  import { onDestroy } from 'svelte'
  let src = '', icon = false, banner = false, generation = 0
  $: id = game.id
  $: load(id, wide, enabled)
  onDestroy(() => generation++)

  function load(app, landscape, show) {
    const ticket = ++generation
    src = ''
    if (!show) return
    const queue = sources(app, landscape)
    async function next() {
      while (ticket === generation && queue.length) {
        const candidate = queue.shift()
        const url = candidate.local
          ? await invoke('steam_art', {id:app,kind:candidate.kind}).catch(() => null)
          : candidate.url
        if (ticket !== generation) return
        if (typeof url !== 'string' || !url) continue
        icon = candidate.kind === 'icon'
        banner = candidate.kind === 'header'
        src = url
        return
      }
      if (ticket === generation) src = ''
    }
    retry = next
    next()
  }
  let retry
</script>

<span class="art" class:wide class:small aria-hidden="true" style:--tone={(id * 47) % 360}>
  {#if src}
    {#key src}<img
        alt=""
        {src}
        loading={wide ? 'eager' : 'lazy'}
        decoding="async"
        crossorigin="anonymous"
        referrerpolicy="no-referrer"
        class:banner class:icon on:error={retry}
      />{/key}
  {:else}
    <span class="fallback">{(game.name || String(id)).slice(0, 2).toUpperCase()}</span>
  {/if}
</span>

<style>
  .art {
    display: block;
    position: relative;
    overflow: hidden;
    width: 100%;
    height: 100%;
    background: hsl(var(--tone) 24% 22%);
    isolation: isolate;
  }
  img {
    width: 100%;
    height: 100%;
    display: block;
    object-fit: cover;
  }
  img.icon { object-fit: scale-down; }
  img.banner { object-fit: contain; }
  .fallback {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 2rem;
    font-weight: 650;
    color: hsl(var(--tone) 53% 83%);
    background: linear-gradient(145deg, hsl(var(--tone) 30% 32%), hsl(var(--tone) 32% 14%));
  }
  .small .fallback {
    font-size: 0.875rem;
  }
</style>
