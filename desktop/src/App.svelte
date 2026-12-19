<script>
  import Report from './Report.svelte'
  import { observe, reasonKey } from './report.js'
  let report = [], boosterIds = null
  import Audit from './Audit.svelte'
  import { mergeOwned } from './audit.js'
  let rows = [], auditScope = '', broken = 0, partial = false, lookupResult = null
  function resetAudit() {
    boosterIds = null
    rows = []
    auditScope = ''
    lookupResult = null
    partial = false
    broken = 0
  }
  async function inspectLibrary(options) {
    if (job || !plan?.scope || plan.scope !== auditScope) return
    const events = new Channel()
    events.onmessage = update
    job = 'inspect'
    stopping = false
    lookupResult = null
    try {
      await invoke('execute', { action:'diagnose', session, token:'', remember:false, minutes, events,
        policy:{...options, scope:plan.scope}, inventory:false, notification:null, selection:[[],false], recovery:null })
    } catch { if (!stopping) log(t.failed,true) }
    finally { job = ''; stopping = false; scan = null }
  }
  import { onMount, onDestroy, tick } from 'svelte'
  import { Channel, invoke } from '@tauri-apps/api/core'
  import {
    Play,
    Square,
    RefreshCw,
    Search,
    Activity,
    ListOrdered,
    CircleCheck,
    CircleAlert,
    ArrowUpToLine,
    SkipForward,
    Settings,
    ChartColumn,
    Trash2,
    Library,
    Globe,
    Plus,
    Minus,
    GalleryVerticalEnd,
    Minimize2,
    ArrowLeft,
    ChevronRight,
    QrCode,
    Clock3,
    MonitorCheck,
    Gamepad2,
    ChevronLeft,
  } from '@lucide/svelte'
  import Art from './Art.svelte'
  import Mark from './Mark.svelte'
  import { languages, texts } from './i18n.js'
  import { daySeries, recordSample, etaSeconds } from './progress.js'
  import { profiles, summary, forPlan, cleanCache, epoch, learn, deferred, policyFor, resumeSelection } from './strategy.js'
  let profile = 'balanced', cacheEnabled = false, autoResume = false, cache = cleanCache(null)
  let resumeIn = 0, interrupted = false, resumeTimer, calendar = epoch()
  let gameLimit = 0, clock = '', playMinutes = null, boosterQuery = '', boosterLimit = 50
  let boosters = [], passBase = {}
  function setProfile(value) {
    profile = value
    minutes = profiles[profile] ?? minutes
    if (value === 'large') sort = 'smart'
  }
  function persistCache() {
    try {
      if (cacheEnabled && cache.scope) {
        const payload = JSON.stringify(cleanCache(cache))
        if (localStorage.getItem('badgeCache') !== payload) localStorage.setItem('badgeCache', payload)
      } else localStorage.removeItem('badgeCache')
    } catch { log(t.systemUnavailable, true) }
  }
  function cancelResume() {
    interrupted = true
    clearInterval(resumeTimer)
    resumeIn = 0
  }
  function canResume() {
    return !interrupted && !job && !fault && !unavailable && autoResume && enabled && resumable.length > 0
  }
  async function onOpen() {
    await Promise.all([checkFiles(), suggestSource()])
    await tick()
    if (interrupted || unavailable || sourceChosen || job || view !== 'library') return
    if (session !== 'rust' || !(autoConnect || (autoResume && enabled))) return
    await run('preview', true)
    await tick()
    if (!canResume()) return
    resumeIn = 10
    resumeTimer = setInterval(async () => {
      if (!canResume()) return cancelResume()
      if (--resumeIn > 0) return
      clearInterval(resumeTimer)
      restoreQueue()
      await tick()
      if (!interrupted && restored && selected.length && autoResume && enabled) await run('run', true)
    }, 1000)
  }
  function retryGame(id) {
    const row = cache.history[id]
    if (row) cache.history[id] = [row[0], row[1], 0, row[3], epoch()]
    persistCache()
  }
  function retryAll() {
    for (const id of postponed) cache.history[id][2] = 0
    cache = { ...cache }
    persistCache()
  }
  let autoStart = null,
    startupPending = false,
    inventoryCheck = true,
    notify = false,
    keepDays = false,
    receipts = 0,
    stockAvailable = null,
    days = {},
    samples = [],
    pendingCatalog = false
  async function startup(enabled = null) {
    if (startupPending) return
    startupPending = true
    try {
      autoStart = await invoke('launch_at_login', { enabled })
    } catch {
      if (enabled !== null) log(t.systemUnavailable, true)
    } finally {
      startupPending = false
    }
  }
  async function background() {
    try {
      await invoke('background', { open: t.restoreApp, quit: t.quit })
    } catch {
      lastIssue = t.systemUnavailable
      log(lastIssue, true)
    }
  }
  function storeDays(added = 0) {
    days = daySeries(days, added)
    try {
      if (keepDays && Object.keys(days).length) localStorage.setItem('cardDays', JSON.stringify(days))
      else localStorage.removeItem('cardDays')
    } catch {
      log(t.systemUnavailable, true)
    }
  }
  let windows = navigator.userAgent.includes('Windows')
  let autoConnect = false, savedAvailable = false
  let preferSaved = false,
    sourceChosen = false
  async function suggestSource() {
    try {
      const hints = await invoke('session_sources')
      if (hints.desktop === true) windows = true
      if (sourceChosen || job || plan || session !== 'qr' || remember) return
      savedAvailable = hints.rust === true || (hints.rust == null && preferSaved)
      if (savedAvailable) session = 'rust'
      else if (hints.rust === false && hints.desktop === true) session = 'desktop'
    } catch {
      // A failed hint must leave all explicit sign-in methods available.
    }
  }
  let checking = true,
    missing = []
  async function checkFiles(manual = false) {
    checking = true
    try {
      missing = await invoke('check_files')
      if (manual && !missing.length) log(t.filesOk)
    } catch {
      missing = ['?']
    } finally {
      checking = false
    }
  }
  onMount(() => {
    void onOpen()
    const pulse = setInterval(() => {
      calendar = epoch()
      if (cacheEnabled) {
        cache = cleanCache(cache)
        persistCache()
      }
    }, 60000)
    void startup()
    if (keepDays) {
      try { days = JSON.parse(localStorage.getItem('cardDays') || '{}') } catch {}
    }
    storeDays()
    persistCache()
    return () => { clearInterval(pulse); cancelResume() }
  })
  $: unavailable = checking || missing.length > 0
  let saveSteam = false,
    offer = [],
    restored = false
  let artwork = true
  let autoUpdates = false,
    autoChecked = false,
    updateChecking = false,
    downloading = false,
    stagedVersion = '',
    release = null,
    updateStatus = '',
    confirmInstall = false
  async function checkUpdates() {
    if (updateChecking || downloading || stagedVersion) return
    updateChecking = true
    confirmInstall = false
    release = null
    updateStatus = 'checkingUpdates'
    try {
      release = await invoke('check_update')
      updateStatus = release ? '' : 'noUpdates'
    } catch {
      updateStatus = 'updateFailed'
    } finally {
      updateChecking = false
    }
  }
  async function openReleases() {
    try {
      await invoke('open_releases')
    } catch {
      updateStatus = 'updateFailed'
    }
  }
  async function installUpdate() {
    if (downloading || stagedVersion || !confirmInstall || !release?.installable) return
    confirmInstall = false
    downloading = true
    updateStatus = 'installing'
    try {
      await invoke('install_update', { version: release.version })
      stagedVersion = release.version
      release = null
      updateStatus = 'installedUpdate'
    } catch {
      updateStatus = 'updateFailed'
    } finally {
      downloading = false
    }
  }
  let language = 'fr',
    minutes = 60,
    pause = false,
    sort = 'few'
  try {
    const saved = JSON.parse(localStorage.getItem('preferences') || '{}')
    artwork = saved.artwork !== false
    autoUpdates = saved.autoUpdates === true
    saveSteam = saved.saveSteam === true
    preferSaved = saved.preferSaved === true
    inventoryCheck = saved.inventoryCheck !== false
    notify = saved.notify === true
    keepDays = saved.keepDays === true
    autoConnect = saved.autoConnect === true
    autoResume = saved.autoResume === true && saveSteam
    cacheEnabled = saved.cacheEnabled === true
    language = Object.hasOwn(languages, saved.language)
      ? saved.language
      : Object.hasOwn(languages, navigator.language.slice(0, 2))
        ? navigator.language.slice(0, 2)
        : 'en'
    if ([3, 15, 30, 60, 120, 240].includes(saved.minutes)) minutes = saved.minutes
    profile = Object.hasOwn(profiles, saved.profile) ? saved.profile : saved.minutes ? 'manual' : 'balanced'
    minutes = profiles[profile] ?? minutes
    if (typeof saved.pause === 'boolean') pause = saved.pause
    if (['few', 'most', 'smart'].includes(saved.sort)) sort = saved.sort
  } catch {}
  if (cacheEnabled) {
    try { cache = cleanCache(JSON.parse(localStorage.getItem('badgeCache'))) } catch {}
  }
  $: t = texts[language]
  $: document.documentElement.lang = language
  $: {
    try {
      localStorage.setItem(
        'preferences',
        JSON.stringify({ language, minutes, pause, sort, saveSteam, artwork,
          autoUpdates, preferSaved, inventoryCheck, notify, keepDays, profile, autoConnect, autoResume, cacheEnabled }),
      )
    } catch {}
  }
  let session = 'qr',
    token = '',
    remember = false,
    qrReady = false
  const pageSize = 100
  let plan = null,
    games = [],
    history = [],
    query = '',
    filter = 'all',
    pageIndex = 0,
    view = 'library'
  let job = '',
    stopping = false,
    fault = '',
    active = null,
    idle = 0,
    paused = false,
    skipping = false
  // Interpolate the display only. The engine owns badge readings and rotation.
  let progressTimer, displayIdle = 0, sampledAt = 0
  function syncTimer(id, seconds, base, running, limit) {
    clearInterval(progressTimer)
    displayIdle = seconds
    if (!id || !running) return
    progressTimer = setInterval(() => {
      displayIdle = Math.min(limit, seconds + Math.floor((performance.now() - base) / 1000))
      if (displayIdle >= limit) clearInterval(progressTimer)
    }, 1000)
  }
  $: effectiveLimit = active && gameLimit ? gameLimit : minutes * 60
  $: syncTimer(active, idle, sampledAt, !paused && !stopping && !skipping, effectiveLimit)
  onDestroy(() => clearInterval(progressTimer))

  let drops = 0,
    rate = null,
    results = {},
    excluded = new Set(),
    pin = null
  let focused = null,
    confirmForget = false,
    scan = null,
    finished = false,
    lastIssue = '',
    lastCheck = '',
    errorCode = ''
  let searchInput,
    collection,
    notice = ''
  const sections = [
    ['library', Library],
    ['catalogue', Globe],
    ['queue', ListOrdered],
    ['stats', ChartColumn],
    ['diag', Activity],
  ]
  function duration(s, locale) {
    if (s == null) return '—'
    const h = Math.floor(s / 3600),
      m = Math.floor(s / 60) % 60
    return [
      h && h + ' ' + locale.hour,
      m && m + ' ' + locale.minute,
      ((!h && !m) || s % 60) && (s % 60) + ' ' + locale.second,
    ]
      .filter(Boolean)
      .join(' ')
  }
  const num = (n, locale = language) =>
    n == null ? '—' : n.toLocaleString(locale, { maximumFractionDigits: 2 })
  const reasons = {
    manual: 'skipped',
    private: 'hidden',
    complete: 'done',
    active: 'active',
    unknown: 'unknown',
    license: 'license',
    paused: 'paused',
  }
  function rank(list, mode, first, stats) {
    function score(g) {
      if (mode === 'most') return -g.count
      if (mode === 'smart') return stats[g.id]?.stalled ? 1e6 : -(stats[g.id]?.rate || 0)
      return g.count
    }
    return [...list].sort(
      (a, b) =>
        Number(b.id === first) - Number(a.id === first) ||
        score(a) - score(b) ||
        a.count - b.count ||
        a.id - b.id,
    )
  }
  $: postponed = new Set(games.filter((g) => deferred(cache.history[g.id], g.count, calendar)).map((g) => g.id))
  $: resumable = resumeSelection(offer, games, postponed)
  $: omitted = new Set([...postponed, ...excluded])
  $: scores = Object.fromEntries(Object.entries(cache.history).map(([id, [seconds, earned, stalls]]) =>
    [id, { rate: seconds ? earned * 3600 / seconds : 0, stalled: stalls > 0 }]))
  $: ordered = restored || job === 'run' ? games : rank(games, sort, pin, scores)
  $: counts = summary(days, new Date(calendar * 1000))
  $: confirmedRate = samples.at(-1)?.seconds && (stockAvailable || receipts)
    ? receipts * 3600 / samples.at(-1).seconds : null
  $: eligible = boosters.filter((g) => g.name.toLowerCase().includes(boosterQuery.toLowerCase().trim()) ||
    String(g.id).includes(boosterQuery.trim()))
  $: inspected = pageGames.find((g) => g.id === (focused ?? active)) || pageGames[0]
  $: positions = new Map(selected.map((g, i) => [g.id, i + 1]))
  $: selected = ordered.filter((g) => g.count > 0 && !omitted.has(g.id))
  $: searchTerm = query.trim().toLowerCase()
  $: visible =
    filter === 'all' && !searchTerm
      ? ordered
      : ordered.filter(
          (g) =>
            (filter === 'all' || g.installed === (filter === 'installed')) &&
            (!searchTerm || (g.name + ' ' + g.id).toLowerCase().includes(searchTerm)),
        )
  $: lastPage = Math.max(0, Math.ceil(visible.length / pageSize) - 1)
  $: pageNumber = Math.min(pageIndex, lastPage)
  $: pageGames = visible.slice(pageNumber * pageSize, (pageNumber + 1) * pageSize)
  function changePage(page) {
    pageIndex = Math.max(0, Math.min(lastPage, page))
    focused = visible[pageIndex * pageSize]?.id ?? null
    if (collection) collection.scrollTop = 0
  }
  function prioritize(id) {
    pin = pin === id ? null : id
    focused = id
    const list = rank(visible, sort, pin, scores)
    pageIndex = Math.max(0, Math.floor(list.findIndex((g) => g.id === id) / pageSize))
    if (collection) collection.scrollTop = 0
  }
  $: total = selected.reduce((sum, g) => sum + g.count, 0)
  $: estimate = etaSeconds(samples, total)
  $: issue = fault || (paused ? t.pausedReason : lastIssue)
  $: busy = job === 'run'
  $: current = games.find((g) => g.id === active)
  let local = null, inspecting = false, tracking
  $: entryError = session !== 'new' || !token.trim() ? ''
    : /^(?:sessionid=|[0-9a-f]{24}$)/i.test(token.trim()) ? t.sessionIdOnly
    : /^(?:steamLoginSecure=)?[0-9]{17}(?:%7[Cc]%7[Cc]|\|\|)[a-zA-Z0-9_.%~-]+$/.test(token.trim()) ? '' : t.badManual
  $: concurrent = !!plan?.running && !paused && !finished
  $: trackingLabel = tracking === true ? t.tracked : tracking === false ? t.notTracked : t.trackingUnknown

  async function diagnoseLocal() {
    if (inspecting || job) return
    token = ''
    fault = ''
    inspecting = true
    view = 'local'
    local = null
    try {
      await checkFiles()
      if (!missing.length) local = await invoke('local_check')
    } catch {
      local = null
    } finally {
      inspecting = false
    }
  }

  async function keepGoing() {
    if (!paused || stopping) return
    try {
      await invoke('continue_queue')
      pause = false
    } catch {
      log(t.failed, true)
    }
  }
  $: scanTitle = scan?.type === 'verifying' ? t.verifying : t.loading
  $: canRecover = session === 'rust'
  $: enabled = canRecover && saveSteam
  function browse(name) {
    confirmInstall = false
    view = name
    confirmForget = false
    notice = ''
  }
  function choose(source) {
    if (job) return
    sourceChosen = true
    autoResume = false
    autoConnect = false
    resetSession()
    session = source
  }
  async function useSaved() {
    if (job || !savedAvailable || unavailable) return
    choose('rust')
    await tick()
    await run('preview')
  }
  function clearFilters() {
    filter = 'all'
    query = ''
    pageIndex = 0
    if (collection) collection.scrollTop = 0
  }
  function only(id) {
    if (postponed.has(id)) retryGame(id)
    excluded = new Set(games.filter((g) => g.id !== id).map((g) => g.id))
  }
  function focusLive() {
    clearFilters()
    focused = null
    view = 'library'
    const index = ordered.findIndex((g) => g.id === active)
    pageIndex = Math.max(0, Math.floor(index / pageSize))
    requestAnimationFrame(() =>
      document.querySelector('.shelf .selected, .queue .live')?.scrollIntoView({ block: 'nearest' }),
    )
  }
  function keys(e) {
    if (e.key === 'Escape') {
      if (confirmInstall) confirmInstall = false
      else if (confirmForget) confirmForget = false
      else if (query) clearFilters()
      else if (view !== 'library') browse('library')
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f' && plan) {
      e.preventDefault()
      if (!['library', 'queue'].includes(view)) browse('library')
      requestAnimationFrame(() => searchInput?.focus())
    }
  }
  async function forget() {
    if (job || !confirmForget || session !== 'rust') return
    job = 'forget'
    try {
      await invoke('execute', {
        action: 'forget',
        minutes,
        session,
        events: new Channel(),
        token: '',
        remember: false,
        selection: [[], pause],
        recovery: null,
      })
      saveSteam = false
      preferSaved = false
      savedAvailable = false
      autoConnect = false
      keepDays = false
      days = {}
      autoResume = false
      cacheEnabled = false
      cache = cleanCache(null)
      persistCache()
      storeDays()
      resetSession()
      session = 'qr'
    } catch {
      notice = t.vault
    } finally {
      job = ''
      confirmForget = false
    }
  }
  function restoreQueue() {
    if (job || !enabled || fault || !resumable.length) return
    games = resumable
    filter = 'all'
    query = ''
    pageIndex = 0
    excluded = new Set()
    pin = null
    focused = games[0].id
    offer = []
    restored = true
    view = 'queue'
    log(t.review)
  }
  async function discard(disable) {
    if (job || !canRecover) return
    job = 'discard'
    try {
      await invoke('execute', {
        action: 'discard',
        minutes,
        session,
        events: new Channel(),
        token: '',
        remember: false,
        selection: [[], pause],
        recovery: 'save',
      })
      autoResume = false
      if (disable) saveSteam = false
      offer = []
      restored = false
      log(t.cleared)
    } catch {
      log(t.recoveryFailed, true)
    } finally {
      job = ''
    }
  }
  function toggleRecovery(e) {
    if (enabled) {
      e.currentTarget.checked = true
      void discard(true)
    } else saveSteam = true
  }
  function log(message, warn = false) {
    if (view === 'settings' && !['run', 'preview', 'diagnose'].includes(job)) notice = message
    history = [
      {
        time: new Date().toLocaleTimeString(language, {
          hourCycle: 'h23',
          hour: '2-digit',
          minute: '2-digit',
          second: '2-digit',
        }),
        message,
        warn,
      },
      ...history,
    ].slice(0, 100)
  }
  function resetSession() {
    resetAudit()
    report = []
    boosters = []
    boosterQuery = ''
    passBase = {}
    if (!cacheEnabled) cache = cleanCache(null)
    pendingCatalog = false
    receipts = 0
    stockAvailable = null
    samples = []
    confirmInstall = false
    errorCode = ''
    offer = []
    restored = false
    focused = null
    confirmForget = false
    finished = false
    scan = null
    notice = ''
    lastIssue = ''
    lastCheck = ''
    token = ''
    remember = false
    qrReady = false
    plan = null
    games = []
    history = []
    query = ''
    filter = 'all'
    fault = ''
    active = null
    idle = 0
    drops = 0
    rate = null
    results = {}
    pin = null
    excluded = new Set()
    view = 'library'
    pageIndex = 0
    invoke('clear_memory').catch(() => log(t.failed, true))
  }
  function toggle(id) {
    if (postponed.has(id)) {
      retryGame(id)
      excluded.delete(id)
    } else if (excluded.has(id)) excluded.delete(id)
    else excluded.add(id)
    excluded = new Set(excluded)
  }
  function update(e) {
    if (job === 'run' && e.id) {
      const item = games.find(g => g.id === e.id)
      if (item) report = observe(report,e.type === 'started' ? {...e, inventory:stockAvailable} : e,item.name)
    }
    if (e.type === 'health') {
      lastIssue = t.noProgress
      log(lastIssue,true)
      return
    }
    if (e.type === 'eligibility') {
      if (!stopping && e.scope === auditScope) {
        boosterIds = Array.isArray(e.ids) ? new Set(e.ids) : null
        if (!boosterIds) log(t.failed,true)
      }
      return
    }
    if (e.type === 'parsed') {
      if (!stopping && job !== 'run') {
        resetAudit()
        broken = e.broken
        if (broken) log(t.badRows + ' · ' + broken, true)
      }
      return
    }
    if (e.type === 'library') {
      if (stopping) return
      auditScope = e.scope
      rows = e.rows
      const hidden = new Set(rows.filter(r => r.detail === 'hidden').map(r => r.id))
      report = report.filter(r => !hidden.has(r.id))
      boosterIds = null
      if (cacheEnabled) {
        cache = cleanCache({scope:e.scope, counters:e.hits, history:cache.scope === e.scope ? cache.history : {}})
        persistCache()
      }
      return
    }
    if (['owned','inspected','lookup'].includes(e.type)) {
      if (stopping || e.scope !== auditScope) return
      if (e.type === 'owned') {
        partial = !Array.isArray(e.games)
        if (!partial) {
          rows = mergeOwned(rows,e.games)
          const installed = Array.isArray(e.installed) ? new Set(e.installed) : null
          if (installed) rows = rows.map(r => r.detail === 'hidden' ? r : {...r,installed:installed.has(r.id)})
          const hidden = new Set(rows.filter(r => r.detail === 'hidden').map(r => r.id))
          report = report.filter(r => !hidden.has(r.id))
          boosters = boosters.filter(r => !hidden.has(r.id))
        }
      } else if (e.type === 'lookup') {
        lookupResult = e
        if (e.detail === 'hidden') {
          rows = mergeOwned(rows,[{id:e.id,detail:'hidden'}])
          report = report.filter(r => r.id !== e.id)
          boosters = boosters.filter(r => r.id !== e.id)
        } else if (e.count != null) {
          rows = rows.map(r => r.id === e.id && r.detail !== 'hidden' ?
            {...r,count:e.count,detail:e.count ? 'confirmed' : 'complete',cached:false} : r)
        }
      } else {
        const row = rows.find(row => row.id === e.id)
        if (row && row.detail !== 'hidden') {
          row.count = e.count
          row.detail = e.count == null ? e.detail : e.count === 0 ? 'complete' : 'confirmed'
          rows = rows
          if (e.stamp && cacheEnabled && cache.scope === e.scope) {
            cache.counters[e.id] = e.stamp
            persistCache()
          }
        }
      }
      return
    }
    if (stopping && ['scan', 'verifying', 'plan', 'catalog', 'recovery'].includes(e.type)) return
    if (e.type === 'catalog') {
      if (job === 'preview' && !plan) {
        pendingCatalog = true
        plan = e
        games = e.games
        qrReady = false
      }
      return
    }
    if (e.type === 'verifying') {
      scan = { ...e, pages: e.total }
      return
    }
    if (e.type === 'scan') {
      scan = e
      return
    }
    if (e.type === 'verified') {
      log(t.mismatch + ' · AppID ' + e.id + ' · ' + e.expected + ' → ' + (e.count ?? t.unknown), true)
      return
    }
    if (e.type === 'recovery' && job === 'preview' && enabled) {
      offer = e.ids
      return
    }
    if (e.type === 'recovery_unavailable') {
      log(t.recoveryFailed, true)
      return
    }
    if (e.type === 'qr_ready') {
      qrReady = true
      log(t.scan)
      return
    }
    if (e.type === 'plan') {
      pendingCatalog = false
      cache = forPlan(cache, e, job === 'run')
      if (auditScope && auditScope !== e.scope) resetAudit()
      if (job === 'run') passBase = { ...cache.history }
      persistCache()
      boosters = e.boosters ?? []
      boosterQuery = ''
      boosterLimit = 50
      const included = new Set(e.games.map((g) => String(g.id)))
      if (games.some((g) => !included.has(String(g.id)))) {
        history = []
        results = Object.fromEntries(Object.entries(results).filter(([id]) => included.has(id)))
      }
      if (job === 'run') excluded = new Set()
      plan = e
      games = e.games
      scan = null
      log(t.games + ' · ' + games.length + ' / ' + t.hidden + ' · ' + e.private)
      if (e.cached) log(t.cacheHits + ' · ' + e.cached)
      if (e.checked) log(t.confirmed + ' · ' + e.resolved + ' / ' + e.checked)
      if (e.sales) log(t.sales + ' · ' + e.sales)
      if (e.deferred) log(t.deferred + ' · ' + e.deferred, true)
      if (e.unknown) log(t.unknown + ' · ' + e.unknown, true)
      if (e.running == null) log(t.active + ' · ?', true)
      if (e.running > 0) log(t.active + ' · ' + e.running + ' · ' + (pause ? t.pause : t.parallel), true)
    }
    if (e.type === 'error') {
      errorCode = e.code
      fault = t[e.code] || t.failed
      log(fault, true)
    }
    if (e.type === 'retry') log(t.retry + ' · ' + e.seconds + ' ' + t.second, true)
    if (e.type === 'activity') {
      if (!plan || job !== 'run' || (e.id && e.id !== active)) return
      const changed = e.running !== plan.running
      plan = { ...plan, running: e.running }
      if (changed) log(t.active + ' · ' + (e.running ?? '—'), e.running > 0)
      if (e.id && e.tracked !== tracking) {
        tracking = e.tracked
        log((tracking === true ? t.tracked : tracking === false ? t.notTracked : t.trackingUnknown)
          + ' · ' + (games.find((g) => g.id === e.id)?.name || e.id), tracking !== true)
      }
      return
    }
    if (e.type === 'paused') {
      paused = true
      log(t.pausedReason, true)
    }
    if (e.type === 'resumed') {
      paused = false
      log(t.playing)
    }
    if (e.type === 'diagnosis') {
      const reason = { noBadge: t.noBadge, noCounter: t.noCounter, empty: t.emptyCounter, format: t.unknownFormat }
      log((e.name ? e.name + ' · ' : '') + 'AppID ' + e.id + ' · ' +
        (e.count ?? reason[e.detail] ?? t.unknown), e.count == null)
      return
    }
    if (e.type === 'notification_failed') {
      log(t.notify + ' · ' + t.systemUnavailable, true)
      return
    }
    if (e.type === 'inventory') {
      if (job !== 'run' || !inventoryCheck) return
      stockAvailable = e.available
      if (e.unmatched) log(t.unmatched + ' · ' + e.unmatched,true)
      if (!stockAvailable) log(t.inventoryUnavailable, true)
      if (e.available && e.confirmed > receipts && e.confirmed <= drops && e.added === e.confirmed - receipts) {
        receipts = e.confirmed
        storeDays(e.added)
        calendar = epoch()
        if (results[e.id]) results[e.id].confirmed = (results[e.id].confirmed || 0) + e.added
        log(t.inventoryCount + ' · +' + e.added)
      }
      return
    }
    if (e.type === 'transition') {
      active = null
      log(t.wait)
    }
    if (!e.id) return
    const game = games.find((g) => g.id === e.id)
    if (!game) return
    if (e.type === 'mismatch')
      log(t.mismatch + ' · ' + game.name + ' · ' + e.expected + ' → ' + e.count, true)
    if (e.type === 'started') {
      if (focused === null && !query && filter === 'all') {
        pageIndex = Math.floor(games.indexOf(game) / pageSize)
        requestAnimationFrame(() =>
          document
            .querySelector('.shelf .selected, .queue .live')
            ?.scrollIntoView({ block: 'nearest' }),
        )
      }
      active = e.id
      gameLimit = e.timeout ?? minutes * 60
      playMinutes = e.playMinutes ?? null
      clock = playMinutes == null ? 'clockUnknown' : 'clockPending'
      tracking = undefined
      sampledAt = performance.now()
      idle = e.idle ?? 0
      lastCheck = ''
      game.why = null
      game.status = 'playing'
      skipping = false
      log(t.playing + ' · ' + game.name)
    }
    if (e.type === 'reading') {
      lastCheck = new Date().toLocaleTimeString(language, {
        hourCycle: 'h23',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
      })
      // Consecutive drops can both report zero seconds. Re-anchor on each reading.
      sampledAt = performance.now()
      idle = e.idle
      if ('tracked' in e) tracking = e.tracked
      rows = rows.map(r => r.id === e.id && r.detail !== 'hidden' ?
        {...r,count:e.count,detail:e.count ? 'ready' : 'complete',cached:false} : r)
      samples = recordSample(samples, e)
      drops = e.drops
      rate = e.rate
      gameLimit = e.timeout ?? gameLimit
      playMinutes = e.playMinutes ?? null
      if (e.clock && e.clock !== clock) {
        clock = e.clock
        log(game.name + ' · ' + t[clock] + (playMinutes == null ? '' : ' · ' + duration(playMinutes * 60, t)), clock === 'clockStale')
      }
      results[e.id] = { ...results[e.id], rate: e.gameRate, seconds: e.gameSeconds || 0,
        earned: e.earned ?? 0, name: game.name, stalled: false }
      cache.history[e.id] = learn(passBase[e.id], e.count, e.gameSeconds || 0, e.earned || 0, false)
      persistCache()
      const reading =
        game.count === e.count
          ? e.count + ' · ' + duration(idle, t) + ' ' + t.idle
          : game.count + ' → ' + e.count
      log(game.name + ' · ' + reading)
      if (!e.count) game.status = 'done'
    }
    if (e.count != null) game.count = e.count
    if ((e.type === 'reading' && e.count === 0) || (e.type === 'skip' && e.reason === 'complete')) {
      if (!boosters.some((g) => g.id === game.id)) boosters = [...boosters, { id: game.id, name: game.name }]
    }
    if (e.type === 'stalled') {
      game.why = reasonKey(e.reason || 'timeout')
      lastIssue = game.name + ' · ' + duration(idle, t) + ' · ' + t[game.why]
      game.status = 'stalled'
      const stats = results[e.id]
      cache.history[e.id] = learn(passBase[e.id], game.count, stats?.seconds || 0, stats?.earned || 0, true)
      calendar = epoch()
      persistCache()
      if (deferred(cache.history[e.id], game.count, calendar)) log(game.name + ' · ' + t.cooldown, true)
      results[e.id] = { ...stats, stalled: true }
      log(game.name + ' · ' + t[game.why] + ' · ' + duration(idle, t), true)
    }
    if (e.type === 'skip') {
      game.why = reasonKey(e.reason)
      game.status = reasons[e.reason] || 'skipped'
      if (e.reason === 'private') {
        games = games.filter((g) => g.id !== e.id)
        delete cache.history[e.id]
        delete passBase[e.id]
        boosters = boosters.filter((g) => g.id !== e.id)
        persistCache()
        delete results[e.id]
        results = { ...results }
      }
      if (e.reason === 'complete') {
        game.count = 0
        rows = rows.map(r => r.id === e.id && r.detail !== 'hidden' ? {...r,count:0,detail:'complete',cached:false} : r)
      }
      if (e.reason === 'private') {
        rows = mergeOwned(rows,[{id:e.id,detail:'hidden'}])
        if (lookupResult?.id === e.id) lookupResult = null
        lastIssue = ''
        notice = ''
        history = []
        plan = { ...plan, private: plan.private + 1 }
      }
      if (['license', 'unknown'].includes(e.reason)) lastIssue = game.name + ' · ' + t[game.why]
      active = null
      log(e.reason === 'private' ? t.hidden : t[game.why] + ' · ' + game.name, true)
    }
    games = [...games]
  }
  async function run(action, automatic = false) {
    if (job || unavailable || (session === 'new' && (entryError || !token.trim()))) return
    sourceChosen = true
    const selection = [selected.map((g) => g.id), pause]
    const recovery =
      enabled && action !== 'diagnose' ? (restored && action === 'run' ? 'resume' : 'save') : null
    offer = []
    restored = false
    job = action
    confirmInstall = false
    fault = ''
    stopping = false
    active = null
    paused = false
    lastIssue = ''
    notice = ''
    scan = null
    errorCode = ''
    finished = false
    if (action === 'run') {
      clearFilters()
      focused = null
    }
    if (action === 'diagnose') view = 'diag'
    else if (!plan || !['library', 'queue'].includes(view)) view = 'library'
    if (action === 'run') {
      report = []
      drops = 0
      receipts = 0
      stockAvailable = null
      samples = []
      rate = null
      results = {}
    }
    log(t.loading)
    const events = new Channel()
    events.onmessage = update
    try {
      const pending = invoke('execute', {
        action,
        policy: policyFor(action, profile, cache, cacheEnabled, automatic),
        inventory: action === 'run' && inventoryCheck,
        notification: action === 'run' && inventoryCheck && notify ? t.inventoryCount : null,
        minutes,
        events,
        session,
        token: token.trim(),
        remember,
        selection,
        recovery,
      })
      token = ''
      await pending
      if (
        action === 'preview' &&
        plan &&
        autoUpdates &&
        !autoChecked &&
        !stopping &&
        !fault
      ) {
        autoChecked = true
        void checkUpdates()
      }
      if (action === 'preview' && !stopping && plan && !fault) {
        if (remember && (session === 'new' || session === 'qr')) log(t.sessionStored)
        else if (session === 'rust') log(t.sessionRestored)
      }
      if ((session === 'new' || session === 'qr') && !stopping && plan && !fault) {
        session = remember ? 'rust' : 'memory'
        remember = false
      }
      if (!stopping && !fault && plan && session === 'rust') {
        preferSaved = true
        savedAvailable = true
      }
      if (stopping && (session === 'new' || session === 'qr')) {
        plan = null
        games = []
      }
      if (stopping) offer = []
      finished = action === 'run' && !stopping
      log(stopping ? t.stopped : t.done)
    } catch (error) {
      offer = []
      if (session === 'rust' && ['expired', 'noSession'].includes(errorCode)) {
        preferSaved = false
        savedAvailable = false
        autoConnect = false
        autoResume = false
      }
      if (session === 'qr' || session === 'new') {
        games = []
        plan = null
      }
      if (stopping) log(t.cancel)
      else if (!fault) {
        const detail = String(error)
        fault = detail.includes('expirée après')
          ? t.expiredQr
          : detail.includes('non confirmée')
            ? t.recheck
            : detail.includes('annulée')
              ? t.cancel
              : t.failed
        log(fault, true)
      }
    } finally {
      if (pendingCatalog) {
        pendingCatalog = false
        games = []
        plan = null
        view = 'library'
        clearFilters()
        focused = null
      }
      games = games.map((g) => (g.status === 'playing' ? { ...g, status: 'stopped' } : g))
      if (action === 'run' && recovery && (fault || stopping)) log(t.recoverHint)
      active = null
      job = ''
      stopping = false
      qrReady = false
      paused = false
      scan = null
      skipping = false
    }
  }
  async function stop() {
    if (job === 'run') autoResume = false
    stopping = true
    try {
      await invoke('stop')
    } catch {
      stopping = false
      lastIssue = t.failed
      log(t.failed, true)
    }
  }
  async function skip() {
    skipping = true
    try {
      await invoke('skip', { id: active })
    } catch {
      skipping = false
      lastIssue = t.failed
      log(t.failed, true)
    }
  }
  async function confirmQr() {
    qrReady = false
    try {
      await invoke('confirm_qr')
      log(t.loading)
    } catch {
      qrReady = true
      log(t.failed, true)
    }
  }
</script>

<svelte:window on:keydown={(e) => { cancelResume(); keys(e) }} on:pointerdown={cancelResume} />
{#snippet languageChoice()}
  <label class="locale"
    ><Globe size={16} /><select aria-label={t.language} bind:value={language}>
      {#each Object.entries(languages) as [id, title]}<option value={id}>{title}</option>{/each}
    </select></label
  >
{/snippet}
{#snippet sourceChoice()}
  <select
    aria-label={t.session}
    value={session}
    disabled={!!job}
    on:change={(e) => choose(e.currentTarget.value)}
  >
    <option value="qr">{t.qr}</option>
    <option value="rust">{t.saved}</option>
    <option value="new">{t.manual}</option>
    {#if session === 'memory'}<option value="memory">{t.temp}</option>{/if}
    {#if windows}<option value="desktop">C# 1.12</option>{/if}
  </select>
{/snippet}
{#snippet rotate()}
  <label class="rotation" title={t.rotationHelp}
    ><Clock3 size={16} />
    <select aria-label={t.rotation} bind:value={minutes} on:change={() => (profile = 'manual')} disabled={!!job}>
      {#each [3, 15, 30, 60, 120, 240] as n}<option value={n}>{duration(n * 60, t)}</option>{/each}
    </select></label
  >
{/snippet}
{#snippet warning()}
  {#if missing.length}
    <section class="warning" role="alert">
      <CircleAlert size={18} /><span>{t.incomplete} {missing.join(', ')}</span><button
        disabled={checking || !!job}
        on:click={() => checkFiles(true)}>{t.files}</button
      >
    </section>
  {/if}
{/snippet}
{#snippet settingsView()}
  <section class="prefs">
    <h2>{t.settings}</h2>
    <div class="setting"><span>{t.language}</span>{@render languageChoice()}</div>
    <label class="setting">
      <span>{t.profile}<small>{t.profileHint}</small></span>
      <select class="profile-picker" aria-label={t.profile} value={profile} disabled={!!job} on:change={(event) => setProfile(event.currentTarget.value)}>
        {#each Object.keys(profiles) as key}<option value={key}>{key === 'manual' ? t.fixed : t[key]}</option>{/each}
      </select>
    </label>
    <div class="setting">
      <div>
        {t.rotation}
        <p>{t.rotationHelp}</p>
      </div>
      {@render rotate()}
    </div>
    <label class="setting"
      >{t.pause}<input class="switch" type="checkbox" disabled={!!job} bind:checked={pause} /></label
    >
    <label class="setting">
      <span>{t.autostart}{#if autoStart == null && !startupPending}<small>{t.systemUnavailable}</small>{/if}</span>
      <input class="switch" type="checkbox" aria-label={t.autostart} disabled={autoStart == null || startupPending}
        checked={autoStart === true} on:change={(event) => {
          const next = event.currentTarget.checked
          event.currentTarget.checked = autoStart
          startup(next)
        }} />
    </label>
    <label class="setting">{t.inventoryCheck}
      <input class="switch" type="checkbox" disabled={!!job} bind:checked={inventoryCheck} />
    </label>
    <label class="setting">{t.notify}
      <input class="switch" type="checkbox" disabled={!inventoryCheck || !!job} bind:checked={notify} />
    </label>
    <label class="setting">
      <span>{t.cache}<small>{t.cacheHint}</small></span>
      <input type="checkbox" class="switch" aria-label={t.cache} disabled={!!job} checked={cacheEnabled}
        on:change={(e) => { cacheEnabled = e.currentTarget.checked; cache = {...cache,counters:{}}; persistCache() }} />
    </label>
    <label class="setting">
      <span>{t.localHistory}<small>{t.historyHint}</small></span>
      <input type="checkbox" class="switch" aria-label={t.localHistory} checked={keepDays}
        on:change={(e) => { keepDays = e.currentTarget.checked; if (!keepDays) days = {}; storeDays() }} />
    </label>
    {#if keepDays && Object.keys(days).length}
      <button on:click={() => { days = {}; storeDays() }}><Trash2 />{t.clearHistory}</button>
    {/if}
    <label class="setting"
      ><span>{t.artwork}<small>{t.artInfo}</small></span><input
        aria-label={t.artwork}
        class="switch"
        type="checkbox"
        bind:checked={artwork}
      /></label
    >
    {#if canRecover}
      {#if savedAvailable && !autoResume}
        <label class="setting">
          <span>{t.autoConnect}<small>{t.savedHint}</small></span>
          <input type="checkbox" class="switch" aria-label={t.autoConnect} disabled={!!job} bind:checked={autoConnect} />
        </label>
      {/if}
      <label class="setting"
        ><span>{t.checkpoint}<small>{t.checkpointInfo}</small></span><input
          aria-label={t.checkpoint}
          class="switch"
          type="checkbox"
          disabled={!!job}
          checked={enabled}
          on:change={toggleRecovery}
        /></label
      >
      <label class="setting">
        <span>{t.autoResume}<small>{t.resumeHint}</small></span>
        <input type="checkbox" class="switch" aria-label={t.autoResume} disabled={!enabled || !!job} bind:checked={autoResume} />
      </label>
      {#if enabled}<button disabled={!!job} on:click={() => discard(false)}>{t.discard}</button>{/if}
    {/if}
    <div class="setting">
      <span>{t.session}</span>
      {@render sourceChoice()}
    </div>
    {#if session === 'rust'}
      {#if confirmForget}
        <div class="warning">
          <span>{t.forgetAsk}</span><button on:click={() => (confirmForget = false)}
            >{t.cancelAction}</button
          ><button class="stop" disabled={!!job} on:click={forget}>{t.forget}</button>
        </div>
      {:else}
        <button disabled={!!job} on:click={() => (confirmForget = true)}><Trash2 />{t.forget}</button>
      {/if}
    {/if}
    <div class="setting">
      <span>Idle Master · 2.3.1</span>
      {#if !missing.length}<button disabled={checking || !!job} on:click={() => checkFiles(true)}
          >{t.files}</button
        >{/if}
    </div>
    {#if notice}<p role="status">{notice}</p>{/if}
    <h3 class="update-title">{t.updates}</h3>
    <label class="setting">
      <span>{t.autoUpdates}<small>{t.updateHint}</small></span>
      <input type="checkbox" class="switch" aria-label={t.autoUpdates} bind:checked={autoUpdates} />
    </label>
    <div class="update-actions">
      <button disabled={updateChecking || downloading || !!stagedVersion} on:click={checkUpdates}
        >{t.checkUpdates}</button
      >
      {#if release || updateStatus === 'updateFailed'}
        <button disabled={downloading} on:click={openReleases}>{t.viewRelease}</button>
      {/if}
    </div>
    <div role="status" class="update-result">
      {#if release}<strong>{t.available} · {release.version}</strong>{/if}
      {#if downloading}<progress aria-label={t.installing}></progress>{/if}
      {#if updateStatus}<p>{t[updateStatus]} {stagedVersion}</p>{/if}
    </div>
    {#if release?.installable && !downloading}
      {#if confirmInstall}
        <div class="update-actions">
          <span>{t.installConfirm}</span>
          <button on:click={() => (confirmInstall = false)}>{t.cancelAction}</button>
          <button class="primary" on:click={installUpdate}
            >{t.applyUpdate} {release.version}</button
          >
        </div>
      {:else}
        <button on:click={() => (confirmInstall = true)}
          >{t.applyUpdate} {release.version}</button
        >
      {/if}
    {/if}
  </section>
{/snippet}

{#if !plan && view !== 'settings'}
  <main class="welcome">
    <header>
      <Mark />
      <div class="entryTools">
        {@render languageChoice()}<button
          class="quiet"
          title={t.settings}
          aria-label={t.settings}
          disabled={!!job}
          on:click={() => browse('settings')}><Settings /></button
        >
      </div>
    </header>
    <div class="entry">
      <div class="sign">
        {#if view === 'local'}
          <h1>{t.diag}</h1>
          <p>{t.localHelp}</p>
          <div class="readout" role="status">
            {#if inspecting}
              <progress aria-label={t.diag}></progress>
            {:else}
              {#if missing.length}
                <p class="warning">{t.incomplete} {missing.join(', ')}</p>
              {:else}
                <p class="readyLine"><CircleCheck size={18}/>{t.filesOk}</p>
              {/if}
              <dl>
                <div><dt>{t.library} Steam</dt><dd>{local?.library ? t.readable : t.unchecked}</dd></div>
                <div><dt>{t.active}</dt><dd>{local?.running ?? t.unchecked}</dd></div>
                <div><dt>{t.rotation}</dt><dd>{duration(minutes * 60, t)}</dd></div>
              </dl>
              {#if !local && !missing.length}<p class="warning">{t.systemUnavailable}</p>{/if}
              {#if local?.running > 0}<p class="warning">{pause ? t.pause : t.parallel}</p>{/if}
            {/if}
          </div>
          <div class="heading">
            <button class="quiet" on:click={() => browse('library')}><ArrowLeft />{t.back}</button>
            <button disabled={inspecting} on:click={diagnoseLocal}><RefreshCw />{t.refresh}</button>
          </div>
        {:else}
        {@render warning()}
        {#if job}
          <h1>{qrReady ? t.scan : scanTitle}</h1>
          {#if qrReady}
            <p>{t.qrHint}</p>
            <button class="primary" disabled={stopping} on:click={confirmQr}
              ><CircleCheck />{t.confirm}</button
            >
          {:else}
            <progress aria-label={scanTitle} max={scan?.pages || 1} value={scan?.index}></progress>
            {#if scan}<p role="status">{scan.index} / {scan.pages}</p>{/if}
            {#if remember && (session === 'new' || session === 'qr')}<small>{t.savePending}</small>{/if}
          {/if}
          <button class="quiet" disabled={stopping} on:click={stop}
            >{stopping ? t.stopping : t.stop}</button
          >
        {:else}
          <h1>{t.welcome}</h1>
          <p>{t.intro}</p>
          <div class="method"><span>{t.how}</span>{@render sourceChoice()}</div>
          {#if session === 'new'}
            <label class="manual"
              >steamLoginSecure<input
                type="password"
                maxlength="16384"
                aria-label="steamLoginSecure"
                autocomplete="off"
                spellcheck="false"
                bind:value={token}
              /></label
            >
            {#if entryError}<small class="entryError" role="alert">{entryError}</small>
            {:else}<small>{t.secret}</small>{/if}
          {:else if session === 'qr'}
            <small>{t.qrStart}</small>
          {:else if session === 'desktop'}
            <small>{t.legacyHint}</small>
          {:else if session === 'rust'}
            <small>{savedAvailable ? t.foundHint : t.savedHint}</small>
            {#if savedAvailable && !autoResume}
              <label class="remember"><input type="checkbox" bind:checked={autoConnect} />{t.autoConnect}</label>
            {/if}
          {:else}<small>{t.safe}</small>{/if}
          {#if ['qr', 'new'].includes(session)}
            <label class="remember"><input type="checkbox" bind:checked={remember} />{t.remember}</label
            >
          {/if}
          {#if fault}<div role="alert" class="warning"><CircleAlert />{fault}</div>{/if}
          {#if history[0]?.message === t.cancel && !fault}<p role="status">{t.cancel}</p>{/if}
          {#if ['noSession', 'expired', 'vault'].includes(errorCode) && ['rust', 'desktop'].includes(session)}
            <button class="primary" on:click={() => choose('qr')}><QrCode />{t.qr}</button>
          {:else}
            <button
              class="primary"
              disabled={unavailable || (session === 'new' && (!token.trim() || !!entryError))}
              on:click={() => run('preview')}
            >
              {#if session === 'qr'}<QrCode />{t.connect}{:else}<RefreshCw />{t.read}{/if}
            </button>
          {/if}
          <div class="loginLinks">
            {#if session === 'new'}
              {#if entryError && savedAvailable}
                <button class="quiet" disabled={unavailable} on:click={useSaved}>{t.useSaved}</button>
              {/if}
              <button class="quiet" on:click={() => choose('qr')}><QrCode />{t.qr}</button>
            {/if}
            <button class="quiet" disabled={inspecting} on:click={diagnoseLocal}><MonitorCheck />{t.diag}</button>
          </div>
        {/if}
        {/if}
      </div>
    </div>
  </main>
{:else}
  <div class="workspace" class:hasPlan={!!plan}>
    <header>
      <Mark />
      {#if plan}
        <nav>
          {#each sections as [key, icon]}
            <button
              class:chosen={view === key}
              aria-current={view === key ? 'page' : undefined}
              aria-label={t[key]}
              title={t[key]}
              on:click={() => browse(key)}
            >
              <svelte:component this={icon} /><span>{t[key]}</span>{#if key === 'diag' && issue}<i
                  class="attention"
                ></i>{/if}
            </button>
          {/each}
        </nav>
        <div class="account">
          <button class="quiet" title={t.toTray} aria-label={t.toTray}
            disabled={!!job && job !== 'run'} on:click={background}><Minimize2 /></button>
          <button
            class="quiet"
            title={t.change}
            aria-label={'Steam' + ' · ' + t.change}
            disabled={!!job}
            on:click={() => choose('qr')}
          >
            <CircleCheck />Steam
          </button>
          <button
            class="quiet"
            class:chosen={view === 'settings'}

            title={release ? t.available + ' · ' + release.version : t.settings}
            aria-label={t.settings}
            on:click={() => browse(view === 'settings' ? 'library' : 'settings')}
            ><Settings />{#if release}<i class="attention"></i><span class="sr"
                >{t.available} {release.version}</span
              >{/if}</button
          >
        </div>
      {:else}<button  on:click={() => browse('library')}
          ><ArrowLeft />{t.back}</button
        >{/if}
    </header>
    {@render warning()}
    {#if resumeIn > 0}
      <div class="warning resume" role="status">
        <Clock3 /><span>{t.autoResume} · {resumable.length} · {resumeIn} {t.second}</span>
        <button on:click={cancelResume}>{t.cancelAction}</button>
      </div>
    {/if}
    {#if postponed.size && !job && !restored}
      <div class="warning" role="status">
        <Clock3 /><span>{t.cooldown} · {postponed.size}</span>
        <button on:click={retryAll}>{t.retryNow}</button>
      </div>
    {/if}
    {#if concurrent || paused}
      <div class="warning concurrent" role="status">
        <CircleAlert /><span>{paused ? t.pausedReason : t.active + ' · ' + plan.running + ' — ' + (pause ? t.pause : t.parallel)}</span>
        {#if pause}
          <button disabled={stopping || (!!job && !paused)} on:click={() => {
            if (paused) keepGoing()
            else pause = false
          }}>{t.continueAnyway}</button>
        {/if}
      </div>
    {/if}
    {#if issue && !paused && view !== 'diag'}
      <div class="warning" role="status">
        <CircleAlert /><span>{issue}</span><button class="quiet" on:click={() => browse('diag')}
          >{t.diag}<ChevronRight /></button
        >
      </div>
    {/if}
    {#if view === 'settings'}
      <main class="page">{@render settingsView()}</main>
    {:else if view === 'catalogue'}
      <main class="page" style="display:flex;flex-direction:column;padding-bottom:12px"><section style="display:flex;flex-direction:column;min-height:0;flex:1">
        {#if !auditScope}<h1>{t.catalogue}</h1>{/if}
        {#if auditScope}
          <Audit {rows} {t} busy={!!job || unavailable || plan.scope !== auditScope} request={inspectLibrary}
              {broken} {partial} result={lookupResult} {postponed} {excluded} expanded {artwork} {boosterIds} {report}/>
        {:else}<p>{t.unchecked}</p>{/if}
      </section></main>
    {:else if view === 'diag'}
      <main class="page">
        <section class="report">
          <div class="heading">
            <h1>{t.diag}</h1>
            <button
              disabled={!!job || unavailable || (!plan.unknown && !plan.cached)}
              on:click={() => run('diagnose')}><RefreshCw />{t.check}</button
            >
          </div>
          {#if issue && !paused}<div class="warning"><CircleAlert /><span>{issue}</span></div>{/if}
          {#if current}
            <p class="trackingLine" role="status">{current.name} · {tracking === undefined ? t.wait : trackingLabel}</p>
            <p class:clock-warning={clock === 'clockStale'}>{t[clock]}{playMinutes == null ? '' : ' · ' + duration(playMinutes * 60, t)}</p>
          {/if}
          <Report {report} {t} {duration} {language} {inventoryCheck} health/>
          {#if plan.cached}<p>{t.cacheHits} · {plan.cached}</p>{/if}
          <dl>
            {#each [['otherGames', plan.running], ['hidden', plan.private], ['unknown', plan.unknown]] as [key, n]}<div
              >
                <dt>{t[key]}</dt>
                <dd>{num(n, language)}</dd>
              </div>{/each}
          </dl>
          {#if auditScope}
            <Audit {rows} {t} busy={!!job || unavailable || plan.scope !== auditScope} request={inspectLibrary}
              {broken} {partial} result={lookupResult} {postponed} {excluded} {boosterIds} {report}/>
          {/if}
          <div class="heading">
            <h2>{t.events}</h2>
            <button
              class="quiet"
              disabled={!history.length}
              on:click={() => {
                history = []
                lastIssue = ''
              }}><Trash2 />{t.clear}</button
            >
          </div>
          <div class="feed" role="log">
            {#each history as h}
              <div class:warn={h.warn}>
                <time>{h.time}</time>{#if h.warn}<CircleAlert />{:else}<CircleCheck />{/if}<span
                  >{h.message}</span
                >
              </div>
            {:else}<p>{t.empty}</p>{/each}
          </div>
        </section>
      </main>
    {:else if view === 'stats'}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex (Scrollable statistics need keyboard access even with history disabled.) -->
      <main class="page" tabindex="0" aria-label={t.stats}>
        <section class="report">
          <h1>{t.stats}</h1>
          <dl>
            <div>
              <dt>{t.earned}</dt>
              <dd>{num(drops, language)}</dd>
            </div>
            <div>
              <dt>{t.rate}</dt>
              <dd>{num(rate, language)} {t.unit}</dd>
            </div>
            <div>
              <dt>{t.eta}</dt>
              <dd>{estimate == null ? '—' : duration(estimate, t)}</dd>
            </div>
          </dl>
          <small class="note">{t.etaHint}</small>
          <h2 class="receipt">{t.inventoryCount} <strong>{stockAvailable || receipts ? num(receipts, language) : '—'}</strong></h2>
          {#if stockAvailable === false}<p class="note">{t.inventoryUnavailable}</p>{/if}
          <dl class="confirmed">
            <div><dt>{t.today}</dt><dd>{num(counts.today, language)}</dd></div>
            <div><dt>{t.week}</dt><dd>{num(counts.week, language)}</dd></div>
            <div><dt>{t.confirmedRate}</dt><dd>{num(confirmedRate, language)}</dd></div>
          </dl>
          {#if !keepDays}<small class="note">{t.sinceOpen}</small>{/if}
          {#if keepDays && Object.keys(days).length}
            <details class="day-history">
              <summary>{t.localHistory}</summary>
              {#each Object.entries(days).reverse() as [day, number]}
                <div><time datetime={day}>{new Date(day + 'T12:00:00').toLocaleDateString(language)}</time>
                  <strong>{num(number, language)}</strong></div>
              {/each}
            </details>
          {/if}
          {#if Object.keys(results).length}
            <table>
              <thead><tr><th>{t.game}</th><th>{t.earned}</th><th>{t.inventoryCount}</th><th>{t.unit}</th></tr></thead>
              <tbody
                >{#each Object.values(results) as r}<tr
                    ><td
                      >{r.name}{#if r.stalled}<small>{t.stalled}</small>{/if}</td
                    ><td>{r.earned}</td><td>{r.confirmed ?? (stockAvailable ? 0 : '—')}</td><td>{num(r.rate, language)}</td></tr
                  >{/each}</tbody
              >
            </table>
          {:else}<p>{t.readyStats}</p>{/if}
          <small class="note">{t.notice}</small>
          <Report {report} {t} {duration} {language} {inventoryCheck}/>
          <details class="day-history boosters">
            <summary>{t.boosters} · {boosters.length}</summary>
            <p>{t.boosterHint}</p>
            <p>{t.boosterRule}</p>
            <button disabled={!!job || unavailable || !auditScope} on:click={() => inspectLibrary({boosters:true})}>{t.checkBoosters}</button>
            {#if boosters.length}
              <label class="search"><Search size={16} />
                <input aria-label={t.search} type="search" placeholder={t.search} bind:value={boosterQuery}
                  on:input={() => (boosterLimit = 50)} />
              </label>
              {#each eligible.slice(0, boosterLimit) as game}
                <div><span>{game.name}</span><small>AppID {game.id} · {boosterIds?.has(game.id) ? t.eligible : t.unchecked}</small></div>
              {:else}<p>{t.empty}</p>{/each}
              {#if eligible.length > boosterLimit}<button on:click={() => (boosterLimit += 50)}>{t.more}</button>{/if}
            {/if}
          </details>
        </section>
      </main>
    {:else}
      <main class="collection" class:withDetail={view === 'library' && !!inspected}>
        <section class="catalog">
          <div class="heading">
            <div>
              <h1>{t[view]}</h1>
              <p>
                {t.games} <b>{selected.length}</b><span> · </span>{t.cards}
                <b>{num(total, language)}</b>
              </p>
            </div>
            <div class="pager">
              {#if lastPage > 0}
                <button
                  class="quiet"
                  title={t.previousPage}
                  aria-label={t.previousPage}
                  disabled={pageNumber === 0}
                  on:click={() => changePage(pageNumber - 1)}><ChevronLeft size={17} /></button
                >
                <span role="status">{pageNumber + 1} / {lastPage + 1}</span>
                <button
                  class="quiet"
                  title={t.nextPage}
                  aria-label={t.nextPage}
                  disabled={pageNumber === lastPage}
                  on:click={() => changePage(pageNumber + 1)}><ChevronRight size={17} /></button
                >
              {/if}
              {#if !job}
                <button
                  class="refresh"
                  title={t.refresh}
                  aria-label={t.refresh}
                  disabled={unavailable}
                  on:click={() => run('preview')}><RefreshCw /></button
                >
              {/if}
            </div>
          </div>
          <div class="filters">
            <label class="search"
              ><Search /><input
                type="search"
                bind:this={searchInput}
                aria-label={t.search}
                placeholder={t.search}
                bind:value={query}
                on:input={() => {
                  pageIndex = 0
                  collection.scrollTop = 0
                }}
              /></label
            >
            <select
              aria-label={t.install}
              bind:value={filter}
              on:change={() => {
                pageIndex = 0
                collection.scrollTop = 0
              }}
            >
              <option value="all">{t.all}</option><option value="installed">{t.installed}</option
              ><option value="absent">{t.absent}</option>
            </select>
            {#if !job && !restored}
              <select
                aria-label={t.sort}
                title={t.sort}
                bind:value={sort}
                on:change={() => {
                  pin = null
                  focused = null
                  pageIndex = 0
                  if (collection) collection.scrollTop = 0
                }}
                >{#each ['few', 'most', 'smart'] as mode}<option value={mode}>{t[mode]}</option
                  >{/each}</select
              >
            {/if}
          </div>
          {#if !job && !restored && ((enabled && resumable.length && !fault) || filter !== 'all' || query || excluded.size)}
            <div class="tools">
              {#if enabled && resumable.length && !fault}<button class="primary" on:click={restoreQueue}
                  >{t.offer} · {resumable.length}</button
                >{/if}
              {#if filter !== 'all' || query}<button
                  disabled={!visible.length}
                  on:click={() => {
                    const ids = new Set(visible.map((g) => g.id))
                    excluded = new Set(games.filter((g) => !ids.has(g.id)).map((g) => g.id))
                  }}>{t.select}</button
                >{/if}
              {#if excluded.size}<button on:click={() => (excluded = new Set())}>{t.reset}</button>{/if}
            </div>
          {/if}
          {#if restored && !job}<p class="review" role="status">{t.review}</p>{/if}
          <div class="scroll" bind:this={collection}>
            {#if !visible.length}
              <div class="empty">
                <Library size={38} />
                <h2>{t.empty}</h2>
                {#if query || filter !== 'all'}<button on:click={clearFilters}>{t.resetSearch}</button>
                {:else}<p>{t.emptyHelp}</p>{/if}
              </div>
            {:else if view === 'library'}
              <div class="shelf">
                {#each pageGames as g (g.id)}
                  <button
                    class="book"
                    class:selected={inspected?.id === g.id}
                    class:muted={omitted.has(g.id)}
                    aria-pressed={inspected?.id === g.id}
                    title={g.name}
                    on:click={() => (focused = g.id)}
                  >
                    <span class="cover">
                      <Art game={g} enabled={artwork} />
                      {#if active === g.id}<span class="tag live"><i></i>{t.playing}</span>
                      {:else if omitted.has(g.id) || g.status || pin === g.id}<span class="tag"
                          >{postponed.has(g.id) ? t.cooldown : omitted.has(g.id) ? t.skipped : g.status ? t[g.status] : t.sort}</span
                        >{/if}
                    </span>
                    <span class="caption"
                      ><strong>{g.name || 'AppID ' + g.id}</strong><span
                        aria-label={t.cards + ' ' + g.count}
                        ><GalleryVerticalEnd size={14} />{g.count}</span
                      ></span
                    >
                  </button>
                {/each}
              </div>
            {:else}
              <table class="queue">
                <thead
                  ><tr
                    ><th>#</th><th>{t.game}</th><th>{t.state}</th><th>{t.count}</th
                    >{#if !job && !restored}<th>{t.inspected}</th>{/if}</tr
                  ></thead
                >
                <tbody>
                  {#each pageGames as g (g.id)}
                    <tr class:live={active === g.id} class:muted={omitted.has(g.id)}>
                      <td>{positions.get(g.id) ?? '—'}</td>
                      <td
                        ><button
                          class="rowLink"
                          on:click={() => {
                            focused = g.id
                            browse('library')
                          }}
                          ><span class="thumb"><Art game={g} enabled={artwork} small /></span
                          ><span>{g.name || '—'}<small>AppID {g.id}</small></span></button
                        ></td
                      >
                      <td>{postponed.has(g.id) ? t.cooldown : omitted.has(g.id) ? t.skipped : t[g.why || g.status || 'pending']}</td><td
                        >{g.count}</td
                      >
                      {#if !job && !restored}
                        <td
                          ><div class="actions">
                            {#if !omitted.has(g.id)}<button
                                class="quiet"
                                class:chosen={pin === g.id}
                                title={pin === g.id ? t.unpin : t.first}
                                aria-label={(pin === g.id ? t.unpin : t.first) + ' ' + g.name}
                                on:click={() => prioritize(g.id)}><ArrowUpToLine /></button
                              >{/if}
                            <button
                              class="quiet"
                              aria-label={(omitted.has(g.id) ? t.restore : t.exclude) + ' ' + g.name}
                              title={omitted.has(g.id) ? t.restore : t.exclude}
                              on:click={() => toggle(g.id)}
                              >{#if omitted.has(g.id)}<Plus />{:else}<Minus />{/if}</button
                            >
                          </div></td
                        >
                      {/if}
                    </tr>
                  {/each}
                </tbody>
              </table>
            {/if}
          </div>
        </section>
        {#if view === 'library' && inspected}
          {@const g = inspected}
          {#key g.id}
            <!-- svelte-ignore a11y_no_noninteractive_tabindex (Scrollable details have no buttons while the queue runs.) -->
            <aside class="inspector" tabindex="0" aria-label={t.inspected}>
              <div class="banner"><Art game={g} enabled={artwork} wide /></div>
              <div class="details">
                <h2>{g.name || 'AppID ' + g.id}</h2>
                <p>
                  {#if g.installed != null}{g.installed ? t.onDisk : t.offDisk} ·
                  {/if}AppID {g.id}
                </p>
                <dl>
                  <div>
                    <dt>{t.state}</dt>
                    <dd class:green={active === g.id}>
                      {postponed.has(g.id) ? t.cooldown : omitted.has(g.id) ? t.skipped : t[g.why || g.status || 'pending']}
                    </dd>
                  </div>
                  <div>
                    <dt>{t.cards}</dt>
                    <dd>{g.count}</dd>
                  </div>
                  <div>
                    <dt>{t.order}</dt>
                    <dd>{positions.get(g.id) ?? '—'}</dd>
                  </div>
                  {#if results[g.id]}<div>
                      <dt>{t.earned}</dt>
                      <dd>{results[g.id].earned}</dd>
                    </div>{/if}
                </dl>
                {#if !job && !restored}
                  <div class="options">
                    {#if !omitted.has(g.id)}<button
                        class:chosen={pin === g.id}
                        on:click={() => prioritize(g.id)}
                        ><ArrowUpToLine />{pin === g.id ? t.unpin : t.first}</button
                      >{/if}
                    <button on:click={() => only(g.id)}><Gamepad2 />{t.only}</button>
                    <button class="quiet" on:click={() => toggle(g.id)}
                      >{#if omitted.has(g.id)}<Plus />{t.restore}{:else}<Minus
                        />{t.exclude}{/if}</button
                    >
                  </div>
                {:else if active === g.id}
                  <div class="checkTime">
                    <Clock3 />{lastCheck ? t.last + ' · ' + lastCheck : t.waiting}
                  </div>
                  <small class:clock-warning={clock === 'clockStale'}>{t[clock]}{playMinutes == null ? '' : ' · ' + duration(playMinutes * 60, t)}</small>
                {/if}
                {#if results[g.id]}<small class="note">{t.notice}</small>{/if}
              </div>
            </aside>
          {/key}
        {/if}
      </main>
    {/if}
    {#if plan}
      <footer>
        <span class="sr" role="status"
          >{current
            ? current.name + ' · ' + t.cards + ' ' + current.count + ' · ' + t.earned + ' ' + drops
            : ''}</span
        >
        <div class="transport">
          {#if current}
            <button class="current" title={current.name} on:click={focusLive}>
              <span class="sr">{t.now}</span>
              <span class="thumb"><Art game={current} enabled={artwork} small /></span>
              <span
                ><strong>{current.name}</strong><small
                  ><i class:uncertain={tracking !== true}></i>{tracking === undefined ? t.playing : trackingLabel} · {t.cards} {current.count}</small
                ></span
              >
            </button>
          {:else}
            <div class="summary" role="status">
              <strong
                >{stopping
                  ? t.stopping
                  : paused
                    ? t.paused
                    : pendingCatalog
                      ? t.preliminary
                      : scan
                        ? scanTitle
                        : busy
                          ? t.wait
                          : job
                            ? t.loading
                            : finished
                              ? t.finished
                              : t.ready}</strong
              >
              <small
                >{scan
                  ? scan.index + ' / ' + scan.pages
                  : t.rotation + ' · ' + duration(minutes * 60, t)}</small
              >
            </div>
          {/if}
        </div>
        {#if current}
          <div class="timer">
            <div><span>{duration(displayIdle, t)} {t.idle}</span><span>{duration(effectiveLimit, t)}</span></div>
            <progress aria-label={t.rotation} value={displayIdle} max={effectiveLimit}></progress>
          </div>
        {:else if !job}
          {@render rotate()}
        {/if}
        {#if busy || drops}
          <button class="earned" title={t.notice} on:click={() => browse('stats')}
            ><GalleryVerticalEnd /><span
              ><strong>{num(drops, language)}</strong><small>{t.earned}</small></span
            ></button
          >
        {/if}
        <div class="actions">
          {#if job}
            {#if scan?.type === 'verifying' && (job === 'preview' || job === 'diagnose')}
              <button disabled={stopping} on:click={() => invoke('finish_scan').catch(() => log(t.failed,true))}>{t.finishScan}</button>
            {/if}
            {#if active}<button disabled={stopping || skipping} on:click={skip}
                ><SkipForward />{t.skip}</button
              >{/if}
            {#if !['discard', 'forget'].includes(job)}<button
                class="stop"
                disabled={stopping}
                on:click={stop}><Square size={15} fill="currentColor" />{t.stop}</button
              >{/if}
          {:else}
            <button
              class="primary"
              disabled={unavailable || !!fault || !selected.length}
              on:click={() => run('run')}
              ><Play size={16} fill="currentColor" />{restored
                ? t.resume
                : t.start}</button
            >
          {/if}
        </div>
      </footer>
    {/if}
  </div>
{/if}
