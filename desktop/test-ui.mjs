import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { createInterface } from 'node:readline'
import { launchTestBrowser } from './test-browser.mjs'
import { preview } from 'vite'
import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { texts } from './src/i18n.js'

assert.equal(Object.keys(texts).length, 10)
for (const [lang, copy] of Object.entries(texts)) {
  assert.deepEqual(Object.keys(copy).sort(), Object.keys(texts.en).sort(), lang)
  for (const [key, text] of Object.entries(copy))
    assert.ok(typeof text === 'string' && text.trim(), lang + '.' + key)
}

// Keep stdin open until the simulated worker has rotated and observed a drop.
async function rotationEvents(binary) {
  const child = spawn(binary, ['__desktop', 'run', '3', 'demo'], { windowsHide: true, timeout: 20000 })
  const done = once(child, 'exit')
  const events = []
  child.stdin.write(JSON.stringify([[101, 102, 103, 107, 108, 109, 110, 111], true]) + '\n')
  try {
    for await (const line of createInterface({ input: child.stdout })) {
      if (!line.startsWith('{')) continue
      const event = JSON.parse(line)
      events.push(event)
      if (event.type === 'reading' && event.id === 102 && event.drops > 0) child.stdin.end()
    }
    const [code] = await done
    assert.equal(code, 0)
    assert.deepEqual(
      events.filter((e) => e.type === 'started').map((e) => e.id),
      [101, 102],
    )
    const stalled = events.findIndex((e) => e.type === 'stalled' && e.id === 101)
    assert.equal(events[stalled - 1]?.idle, 180)
    assert.equal(events[stalled - 1]?.count, 4)
    assert.equal(events.at(-1).drops, 2)
    return events
  } finally {
    if (child.exitCode === null && child.signalCode === null) child.kill()
  }
}
const browser = await launchTestBrowser()
const server = await preview({ preview: { host: '127.0.0.1', port: 0 } })
try {
  const page = await browser.newPage({ locale: 'fr-FR', viewport: { width: 1200, height: 820 } })
  const errors = [],
    external = []
  page.on('pageerror', (e) => errors.push(e.message))
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url())
    if (url.hostname === '127.0.0.1' || url.protocol === 'data:') return route.continue()
    external.push(url.hostname)
    return route.abort()
  })
  page.setDefaultTimeout(5000)
  await page.addInitScript(() => {
    let finish, approve
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      unregisterCallback: () => {},
      invoke: async (cmd, args) => {
        if (cmd === 'steam_art') {
          if (args.id === 101 && args.kind === 'library_600x900')
            return 'data:image/jpeg;base64,/9j/AA=='
          if (args.id === 101 && args.kind === 'header')
            return 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw=='
          return null
        }
        if (cmd === 'local_check') {
          window.diagnostics = (window.diagnostics || 0) + 1
          return window.report || {library:true, running:2}
        }
        if (cmd === 'continue_queue') {
          window.continued = true
          return
        }
        if (cmd === 'check_files') return window.missing || []
        if (cmd === 'session_sources') return JSON.parse(sessionStorage.sources || '{}')
        if (cmd === 'launch_at_login') {
          if (args.enabled != null) window.autoStart = args.enabled
          return !!window.autoStart
        }
        if (cmd === 'background') {
          window.trayLabels = [args.open, args.quit]
          return
        }
        if (cmd === 'check_update') {
          window.checked = (window.checked || 0) + 1
          if (window.failCheck) throw new Error('test failure')
          return window.release || null
        }
        if (cmd === 'open_releases') {
          window.opened = true
          return
        }
        if (cmd === 'install_update') {
          if (window.holdDownload) await new Promise(resolve => {window.finishDownload = resolve})
          window.installed = args.version
          return
        }
        if (cmd === 'skip') {
          window.skipped = args.id
          return
        }
        if (cmd === 'stop') {
          finish(false)
          return
        }
        if (cmd === 'confirm_qr') {
          approve(true)
          return
        }
        if (cmd === 'clear_memory') {
          window.cleared = true
          return
        }
        window.lastRecovery = args.recovery
        if (args.action === 'discard') {
          window.discardSource = args.session
          return
        }
        if (args.action === 'forget') {
          window.forgotten = args.session
          return
        }
        window.lastSource = args.session
        window.selection = args.selection
        window.policy = args.policy
        window.saved = args.remember
        window.inventory = args.inventory
        window.notification = args.notification
        window.hasToken = !!args.token
        const send = (e) => args.events.onmessage(e)
        if (sessionStorage.startError) {
          window.nextError = sessionStorage.startError
          sessionStorage.removeItem('startError')
        }
        if (window.nextError) {
          send({ type: 'error', code: window.nextError })
          delete window.nextError
          throw new Error('test error')
        }
        if (args.session === 'qr') {
          if (args.token || args.action !== 'preview') throw new Error('Bad QR request')
          send({ type: 'qr_ready' })
          if (
            !(await new Promise((resolve) => {
              approve = finish = resolve
            }))
          )
            throw new Error('Annulée')
        }
        if (window.holdCheck) {
          send({ type: 'verifying', index: 4, total: 18 })
          await new Promise((resolve) => (finish = resolve))
          return
        }
        if (args.policy?.lookup) return send({type:'lookup',scope:'a'.repeat(64),id:args.policy.lookup,count:0,detail:'confirmed'})
        if (args.policy?.boosters) return send({type:'eligibility',scope:'a'.repeat(64),ids:[505]})
        if (args.policy?.owned) return send({type:'owned',installed:[505,101,103,109],scope:'a'.repeat(64),games:[{id:505,name:'Owned extra',detail:'unlisted'}]})
        if (args.action === 'diagnose')
          send({ type: 'diagnosis', id: 9876, detail: 'missing', count: null })
        const ids = [101, 102, 103, 107, 108, 109, 110, 111]
        const plan = [
          'Solar Drift',
          'Skyline Valley',
          'Paper Trails',
          'Midnight Express',
          'Blue Hour',
          'Northwind',
          'The Silent Islands',
          'Last Light',
        ].map((name, i) => ({
          id: ids[i],
          name,
          installed: [101, 107, 109, 111].includes(ids[i]),
          count: [4, 5, 6, 6, 7, 8, 9, 10][i],
        }))
        const games =
          args.action === 'run' ? args.selection[0].map((id) => plan.find((g) => g.id === id)) : plan
        if (window.partial) {
          send({ type: 'catalog', games: games.slice(0, 3), unknown: 18, private: 1, running: 0 })
          send({ type: 'verifying', index: 2, total: 18 })
          if (!(await new Promise((resolve) => (finish = window.finishPreview = resolve)))) return
        }
        if (args.action === 'preview') {
          send({type:'parsed',broken:1})
          send({type:'library',scope:'a'.repeat(64),rows:[{id:301,name:'Read only',detail:'complete',count:0},{id:302,detail:'hidden'},...plan.map(({id,name,count})=>({id,name,count,detail:'ready'}))],hits:{}})
        }
        send({ type: 'plan', games, unknown: 1, private: 1, excluded: 0, running: window.running ?? 0,
          scope: 'a'.repeat(64), publicIds: ids, cached: Object.keys(args.policy?.counters ?? {}).length,
          counters: {101: [4, Math.floor(Date.now()/1000)]}, boosters: [{id:106, name:'Past Orbit'}],
          checked: 18, resolved: 16, deferred: 3 })
        if (args.action === 'preview' && args.recovery === 'save' && !sessionStorage.noQueue)
          send({ type: 'recovery', ids: [110, 101] })
        if (args.action === 'run') {
          if (window.replay) {
            if (args.session !== 'rust' || args.minutes !== 3) throw new Error('Invalid simulation')
            for (const e of window.replay) send(e)
            await new Promise((resolve) => (finish = resolve))
            return
          }
          const { id, count } = games[0]
          window.emit = send
          send({ type: 'started', id, count })
          if (window.stall) {
            send({type: 'reading', id, count, drops: 0, earned: 0, idle: 1800, seconds: 1800,
              gameSeconds: 1800, timeout: 1800, clock: 'clockStale', playMinutes: 750})
            send({type: 'stalled', id})
            return
          }
          send({
            type: 'reading',
            id,
            count: count - 1,
            rate: 2,
            gameRate: 2,
            seconds: 1800,
            gameSeconds: 1800,
            earned: 1,
            drops: 1,
            idle: 60,
          })
          await new Promise((resolve) => (finish = resolve))
        }
      },
    }
  })
  await page.goto(server.resolvedUrls.local[0])
  const changeSession = page.getByRole('button', { name: /Changer de session$/ })
  const button = (name) => page.getByRole('button', { name, exact: true })
  const click = (name) => button(name).click()
  const tab = (name) => page.locator('nav').getByRole('button', { name, exact: true }).click()
  const source = page.getByLabel('Session Steam', { exact: true })
  const shelf = page.locator('.shelf .book')
  const cover = (name) => shelf.filter({ hasText: name }).click()
  const violations = []
  async function audit(name) {
    if (!(await page.evaluate(() => !!window.axe)))
      await page.addScriptTag({ path: 'node_modules/axe-core/axe.min.js' })
    const issues = await page.evaluate(async () => {
      const result = await window.axe.run(document, {
        runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'] },
      })
      return result.violations.map((v) => [
        v.id,
        v.nodes.map((n) => n.target),
        v.nodes[0].failureSummary,
      ])
    })
    for (const issue of issues) violations.push([name, ...issue])
  }
  const capture = async (name) => {
    await audit(name)
    if (!existsSync('../target')) return
    await page.evaluate(() =>
      Promise.all(Array.from(document.images, (img) => img.decode().catch(() => {}))),
    )
    await page.screenshot({ path: '../target/ui-' + name + '.png', animations: 'disabled' })
  }
  async function fits(width, height) {
    await page.setViewportSize({ width, height })
    const overflow = await page.evaluate(() =>
      Array.from(
        document.querySelectorAll('html,header,footer,.catalog,.entry,.prefs,.page,.inspector'),
      )
        .filter((el) => el.scrollWidth > el.clientWidth + 1)
        .map((el) => el.className || el.tagName),
    )
    assert.deepEqual(
      overflow,
      [],
      width + 'px ' + (await page.locator('html').getAttribute('lang')) + ' ' + overflow,
    )
  }
  const fr = texts.fr
  await button(fr.diag).waitFor()
  assert.equal(await source.locator('option[value="demo"]').count(), 0)
  assert.equal(await page.locator('.poster,img').count(), 0)
  await capture('welcome')
  await click(fr.diag)
  await page.getByText(fr.filesOk).waitFor()
  await page.getByText(fr.parallel).waitFor()
  assert.equal(await page.evaluate(() => window.lastSource), undefined)
  assert.equal(await page.evaluate(() => window.diagnostics), 1)
  await capture('local')
  await page.evaluate(() => (window.report = {library:false,running:null}))
  await click(fr.refresh)
  await page.waitForFunction(() => window.diagnostics === 2)
  assert.equal(await page.getByText(fr.unchecked, {exact:true}).count(), 2)
  await click(fr.back)
  await source.selectOption('new')
  for (const [invalid, message] of [
    ['0123456789abcdef01234567',fr.sessionIdOnly], ['sessionid=test',fr.sessionIdOnly],
    ['76561198000000000',fr.badManual], ['76561198000000000||synthetic; test=x',fr.badManual],
  ]) {
    await page.getByLabel('steamLoginSecure').fill(invalid)
    await page.getByRole('alert').getByText(message).waitFor()
    assert.ok(await button(fr.read).isDisabled())
    assert.equal(await page.evaluate(() => window.lastSource), undefined)
    assert.equal(await page.evaluate((v) => JSON.stringify(localStorage).includes(v),invalid),false)
  }
  await page.getByLabel('steamLoginSecure').fill('0123456789abcdef01234567')
  await fits(780,580)
  await capture('manual')
  await click(fr.qr)
  await fits(1200,820)
  await click(fr.settings)
  assert.equal(await page.getByLabel(fr.rotation, {exact:true}).inputValue(),'60')
  assert.equal(await page.getByLabel(fr.pause).isChecked(),false)
  await click(fr.back)
  await page.evaluate(() => (localStorage.preferences = JSON.stringify({ artwork: false })))
  for (const [rust, desktop, expected] of [
    [false, true, 'desktop'],
    [true, true, 'rust'],
    [false, false, 'qr'],
  ]) {
    await page.evaluate((data) => (sessionStorage.sources = JSON.stringify(data)), { rust, desktop })
    await page.reload()
    await page.waitForFunction((v) => document.querySelector('.method select')?.value === v, expected)
    assert.equal(await page.evaluate(() => window.lastSource), undefined)
    if (expected === 'desktop') {
      await click(fr.read)
      await shelf.first().waitFor()
      assert.deepEqual(await page.evaluate(() => [window.lastSource, window.saved, window.hasToken]), [
        'desktop', false, false,
      ])
      await changeSession.click()
      await source.selectOption('rust')
      await page.evaluate(() => (window.nextError = 'expired'))
      await click(fr.read)
      await page.getByRole('alert').getByText(fr.expired).waitFor()
      assert.equal(await page.evaluate(() => window.lastSource), 'rust')
      assert.equal(await shelf.count(), 0)
      await click(fr.qr)
      assert.equal(await source.inputValue(), 'qr')
    }
  }
  await page.evaluate(() => {
    sessionStorage.sources = JSON.stringify({rust:true, desktop:true})
    localStorage.preferences = JSON.stringify({artwork:false, language:'fr'})
  })
  await page.reload()
  await page.waitForFunction(() => document.querySelector('.method select')?.value === 'rust')
  assert.equal(await page.evaluate(() => window.lastSource), undefined)
  const autoConnect = page.getByLabel(fr.autoConnect, {exact:true})
  await fits(780,580)
  await capture('saved-session')
  await autoConnect.check()
  await page.reload()
  await shelf.first().waitFor()
  assert.deepEqual(await page.evaluate(() => [window.lastSource, window.lastRecovery, window.hasToken, !!window.emit]), ['rust',null,false,false])
  assert.equal(await page.locator('.resume').count(),0)
  await changeSession.click()
  await source.selectOption('new')
  await page.getByLabel('steamLoginSecure').fill('0123456789abcdef01234567')
  await page.getByRole('alert').getByText(fr.sessionIdOnly).waitFor()
  assert.ok(await button(fr.read).isDisabled())
  await capture('manual-saved')
  await click(fr.useSaved)
  await shelf.first().waitFor()
  await tab('Diagnostics')
  await page.getByRole('log').getByText(fr.sessionRestored).waitFor()
  assert.deepEqual(await page.evaluate(() => [window.lastSource,window.hasToken,window.saved,!!window.emit]), ['rust',false,false,false])
  await page.evaluate(() => {
    sessionStorage.sources = JSON.stringify({rust:false, desktop:true})
    localStorage.preferences = JSON.stringify({artwork:false, language:'fr', autoConnect:true, preferSaved:true})
  })
  await page.reload()
  await page.waitForFunction(() => document.querySelector('.method select')?.value === 'desktop')
  assert.equal(await page.evaluate(() => window.lastSource), undefined)
  await page.evaluate(() => {
    sessionStorage.sources = JSON.stringify({rust:null, desktop:null})
    sessionStorage.startError = 'expired'
    localStorage.preferences = JSON.stringify({artwork:false, language:'fr', autoConnect:true, preferSaved:true})
  })
  await page.reload()
  await page.getByRole('alert').getByText(fr.expired).waitFor()
  assert.deepEqual(await page.evaluate(() => [window.lastSource,JSON.parse(localStorage.preferences).autoConnect,!!window.emit]), ['rust',false,false])
  await button(fr.qr).waitFor()
  await fits(1200,820)
  console.log('Saved sign-in, read-only startup, manual recovery and expired session checks passed')
  await page.evaluate(() => {
    sessionStorage.removeItem('sources')
    localStorage.preferences = JSON.stringify({ artwork: false })
  })
  await page.reload()
  await source.selectOption('rust')
  await page.evaluate(() => (window.partial = true))
  await click(fr.read)
  await page.getByText(fr.preliminary, {exact: true}).first().waitFor()
  assert.equal(await shelf.count(), 3)
  assert.equal(await button(fr.start).count(), 0)
  await click(fr.stop)
  await button(fr.read).waitFor()
  assert.equal(await shelf.count(), 0)
  await click(fr.read)
  await shelf.first().waitFor()
  await page.evaluate(() => {window.partial = false; window.finishPreview(true)})
  await button(fr.start).waitFor()
  assert.equal(await shelf.count(), 8)
  await click(fr.toTray)
  assert.deepEqual(await page.evaluate(() => window.trayLabels), [fr.restoreApp, fr.quit])
  await click(fr.settings)
  assert.equal(await page.evaluate(() => window.autoStart), undefined)
  await page.getByLabel(fr.autostart).check()
  assert.equal(await page.evaluate(() => window.autoStart), true)
  await page.getByLabel(fr.autostart).uncheck()
  await page.getByLabel(fr.notify).check()
  await page.getByLabel(fr.localHistory, {exact:true}).check()
  await tab(fr.library)
  await click(fr.start)
  await page.locator('.current').waitFor()
  assert.deepEqual(await page.evaluate(() => [window.inventory, window.notification]), [true, fr.inventoryCount])
  assert.equal(await page.evaluate(() => localStorage.getItem('cardDays')), null)
  await page.evaluate(() => {
    window.emit({type:'inventory',id:101,confirmed:1,added:1,available:true})
    window.emit({type:'inventory',id:101,confirmed:1,added:1,available:true})
  })
  await tab(fr.stats)
  await page.getByText(fr.localHistory, {exact:true}).waitFor()
  assert.deepEqual(await page.evaluate(() => Object.values(JSON.parse(localStorage.cardDays))), [1])
  assert.deepEqual(await page.locator('.confirmed dd').allTextContents(), ['1','1','2'])
  assert.equal(await page.locator('.report tbody tr td').nth(2).innerText(), '1')
  await page.locator('.boosters summary').click()
  await page.locator('.boosters input').fill('Orbit')
  await page.getByText('Past Orbit').waitFor()
  await page.getByText('Past Orbit').scrollIntoViewIfNeeded()
  await capture('stats')
  await click(fr.stop)
  await click(fr.settings)
  await page.getByLabel(fr.localHistory, {exact:true}).uncheck()
  await page.getByLabel(fr.notify).uncheck()
  assert.equal(await page.evaluate(() => localStorage.getItem('cardDays')), null)
  await page.evaluate(() => localStorage.removeItem('preferences'))
  await page.reload()
  await click(fr.settings)
  const auto = page.getByLabel(fr.autoUpdates, { exact: true })
  assert.equal(await auto.isChecked(), false)
  assert.equal(await page.evaluate(() => window.checked), undefined)
  await click(fr.checkUpdates)
  await page.getByText(fr.noUpdates).waitFor()
  await page.evaluate(() => (window.failCheck = true))
  await click(fr.checkUpdates)
  await page.getByText(fr.updateFailed).waitFor()
  await page.evaluate(() => {
    window.failCheck = false
    window.release = { version: '2.0.0', installable: false }
  })
  await click(fr.checkUpdates)
  await page.getByText(fr.available + ' · 2.0.0').waitFor()
  assert.equal(await button(fr.applyUpdate + ' 2.0.0').count(), 0)
  await click(fr.viewRelease)
  assert.ok(await page.evaluate(() => window.opened))
  await page.evaluate(() => (window.release.installable = true))
  await click(fr.checkUpdates)
  const install = fr.applyUpdate + ' 2.0.0'
  await click(install)
  await page.getByText(fr.installConfirm).waitFor()
  await audit('update confirmation')
  await click(fr.cancelAction)
  assert.equal(await page.evaluate(() => window.installed), undefined)
  await click(install)
  await click(install)
  assert.equal(await page.evaluate(() => window.installed), '2.0.0')
  await page.getByLabel(fr.artwork).uncheck()
  await auto.check()
  await page.reload()
  await click(fr.diag)
  await page.getByText(fr.filesOk).waitFor()
  assert.equal(await page.evaluate(() => window.checked), undefined)
  await click(fr.back)
  await source.selectOption('rust')
  await click(fr.read)
  await shelf.first().waitFor()
  await click(fr.refresh)
  assert.equal(await page.evaluate(() => window.checked), 1)
  await click(fr.settings)
  await auto.uncheck()
  await changeSession.click()
  await page.reload()
  await button(fr.diag).waitFor()
  console.log('Update checks passed with isolated fixtures')
  await fits(780, 550)
  await capture('welcome-small')
  await fits(1200, 820)
  await source.selectOption('rust')
  await click(fr.read)
  await shelf.first().waitFor()
  assert.equal(await shelf.count(), 8)
  assert.equal(await page.evaluate(() => window.lastSource), 'rust')
  await capture('library')
  await cover('Paper Trails')
  assert.equal(await page.locator('.inspector h2').innerText(), 'Paper Trails')
  await click('Sélectionner ce jeu seul')
  await tab('File de jeux')
  assert.equal(await page.locator('tbody tr.muted').count(), 7)
  await click('Tout inclure')
  await tab('Bibliothèque')
  await page.keyboard.press('Control+f')
  await page.locator('input[type=search]:focus').waitFor()
  await page.getByRole('searchbox').fill('zzzz')
  await click('Effacer les filtres')
  await page.getByLabel('Délai de rotation').selectOption({ label: '3 min' })
  await click(fr.start)
  await page.locator('footer .current').waitFor()
  await page.evaluate(() => window.emit({type:'activity',id:101,running:2,tracked:true}))
  await page.locator('footer').getByText(new RegExp(fr.tracked)).waitFor()
  await page.locator('.concurrent').getByText(new RegExp(fr.parallel)).waitFor()
  assert.equal(await page.evaluate(() => window.selection[1]), false)
  await capture('parallel')
  await page.waitForFunction(() => document.querySelector('.timer progress')?.value > 60)
  await page.evaluate(() => window.emit({type:'reading',id:101,idle:60,count:3,earned:1,drops:1,rate:2,gameRate:2}))
  await page.waitForFunction(() => document.querySelector('.timer progress')?.value === 60)
  await page.evaluate(() => window.emit({type:'activity',id:101,running:0,tracked:false}))
  await page.locator('footer').getByText(new RegExp(fr.notTracked)).waitFor()
  await page.locator('.concurrent').waitFor({state:'hidden'})
  await cover('Skyline Valley')
  assert.equal(await page.locator('.inspector h2').innerText(), 'Skyline Valley')
  assert.equal(await page.locator('footer .current strong').innerText(), 'Solar Drift')
  await page.locator('footer .current').click()
  assert.equal(await page.locator('.inspector h2').innerText(), 'Solar Drift')
  assert.equal(await page.locator('footer .earned strong').innerText(), '1')
  assert.ok(await changeSession.isDisabled())
  await capture('playing')
  await fits(780, 550)
  await capture('small')
  await tab('File de jeux')
  await fits(780, 550)
  await capture('queue')
  assert.equal(await page.locator('tr.live td:last-child').textContent(), '3')
  await click('Sauter')
  assert.equal(await page.evaluate(() => window.skipped), 101)
  await page.evaluate(() => {
    window.emit({ type: 'skip', id: 101, reason: 'manual' })
    window.emit({ type: 'started', id: 102, count: 5 })
    window.emit({
      type: 'reading',
      id: 102,
      count: 5,
      rate: 2,
      gameRate: 0,
      earned: 0,
      drops: 1,
      idle: 180,
    })
    window.emit({ type: 'stalled', id: 102 })
    window.emit({ type: 'transition' })
    window.emit({ type: 'started', id: 103, count: 6 })
  })
  await page.locator('.warning').getByText(/Délai atteint/).waitFor()
  await page.getByRole('cell',{name:fr.stale}).waitFor()
  await tab('Diagnostics')
  await page
    .getByRole('log')
    .getByText(/Skyline Valley.*Délai atteint/)
    .waitFor()
  await page.evaluate(() => {
    window.emit({ type: 'skip', id: 103, reason: 'paused' })
    window.emit({ type: 'paused' })
  })
  await page.getByText(fr.pausedReason,{exact:true}).first().waitFor()
  await page.evaluate(() => {
    window.emit({ type: 'resumed' })
    window.emit({ type: 'started', id: 103, count: 6, idle: 60 })
  })
  assert.match(await page.locator('.timer').innerText(), /1 min( \d+ s)? sans changement/)
  await page.evaluate(() => window.emit({ type: 'skip', id: 103, reason: 'private' }))
  assert.doesNotMatch(await page.getByRole('log').innerText(), /Paper Trails/)
  await click('Arrêter')
  await page.getByRole('log').getByText('Arrêt demandé').waitFor()
  await tab('Statistiques')
  await page.getByText(/Estimation indicative/).waitFor()
  await audit('statistics')
  await fits(1200, 820)
  assert.deepEqual(external, [])
  await click(fr.settings)
  await page.getByLabel(fr.artwork).check()
  await changeSession.click()
  assert.equal(await page.evaluate(() => window.cleared), true)
  await source.selectOption('rust')
  await page.evaluate(() => (window.nextError = 'noSession'))
  await click('Lire les badges')
  await page
    .getByRole('alert')
    .getByText(/Aucune session/)
    .waitFor()
  await click('QR code Steam')
  await source.selectOption('rust')
  await page.evaluate(() => (window.holdCheck = true))
  await click(fr.read)
  await page.getByText('4 / 18', { exact: true }).waitFor()
  assert.equal(await page.getByRole('progressbar').getAttribute('max'), '18')
  await click(fr.stop)
  await button(fr.read).waitFor()
  assert.equal(await shelf.count(), 0)
  await page.evaluate(() => (window.holdCheck = false))
  await source.selectOption('new')
  assert.ok(await button('Lire les badges').isDisabled())
  await page.getByLabel('steamLoginSecure').fill(' steamLoginSecure=76561198000000000%7c%7Csynthetic ')
  assert.equal(await shelf.count(), 0)
  assert.equal(await button('Démarrer').count(), 0)
  await click('Lire les badges')
  await shelf.first().waitFor()
  await page.locator('.book .fallback').first().waitFor()
  await page.waitForFunction(() => Array.from(document.querySelectorAll('.book img.banner')).some(img => img.naturalWidth === 1))
  await audit('artwork unavailable')
  assert.deepEqual(await page.evaluate(() => [window.lastSource, window.saved, window.hasToken]), [
    'new',
    false,
    true,
  ])
  await page.getByRole('searchbox').fill('102')
  assert.equal(await shelf.count(), 1)
  await page.getByRole('searchbox').fill('')
  await tab('Diagnostics')
  await page.getByRole('log').getByText(/Compteurs confirmés · 16 \/ 18/).waitFor()
  await page.getByRole('log').getByText(/Vérifications différées · 3/).waitFor()
  await click('Vérifier les compteurs')
  await page.getByText(/9876/).waitFor()
  assert.deepEqual(await page.evaluate(() => [window.lastSource, window.hasToken]), ['memory', false])
  await click('Réglages')
  assert.equal(await source.inputValue(), 'memory')
  await source.selectOption('new')
  await page.getByLabel('steamLoginSecure').fill(' steamLoginSecure=76561198000000000%7c%7Csynthetic ')
  await page.getByRole('checkbox').check()
  await click('Lire les badges')
  await shelf.first().waitFor()
  await click('Réglages')
  assert.equal(await source.inputValue(), 'rust')
  assert.equal(await page.evaluate(() => window.saved), true)
  await click('Oublier la session')
  await click('Annuler')
  assert.equal(await page.evaluate(() => window.forgotten), undefined)
  await click('Oublier la session')
  await click('Oublier la session')
  assert.equal(await page.evaluate(() => window.forgotten), 'rust')
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.preferences).preferSaved), false)
  assert.equal(await page.getByRole('checkbox').isChecked(), false)
  await click('Se connecter à Steam')
  await page.getByRole('heading', { name: 'Validez sur votre téléphone' }).waitFor()
  await capture('qr')
  await click('Arrêter')
  await page.getByText('Connexion annulée').waitFor()
  assert.equal(await shelf.count(), 0)
  for (const remember of [false, true]) {
    if (remember) await page.getByRole('checkbox').check()
    await click('Se connecter à Steam')
    await click('Utiliser cette connexion')
    await shelf.first().waitFor()
    await tab('Diagnostics')
    assert.equal(await page.getByRole('log').getByText(fr.sessionStored).count(), remember ? 1 : 0)
    await click('Réglages')
    assert.equal(await source.inputValue(), remember ? 'rust' : 'memory')
    assert.deepEqual(await page.evaluate(() => [window.lastSource, window.saved, window.hasToken]), [
      'qr',
      remember,
      false,
    ])
    await changeSession.click()
  }
  await source.selectOption('rust')
  await click(fr.settings)
  await page.getByLabel(fr.pause).check()
  await click(fr.back)
  await source.selectOption('rust')
  await page.evaluate(() => window.running = 2)
  await click(fr.read)
  await page.getByLabel('Installation', { exact: true }).selectOption('absent')
  assert.equal(await shelf.count(), 4)
  await click('Sélectionner les résultats')
  await tab('File de jeux')
  await click('Placer en tête Blue Hour')
  await click(fr.start)
  await page.locator('tr.live').waitFor()
  assert.match(await page.locator('tr.live').textContent(), /Blue Hour/)
  assert.deepEqual(await page.evaluate(() => window.selection), [[108, 102, 103, 110], true])
  await click(fr.settings)
  await page.evaluate(() => {window.release = {version:'2.3.0',installable:true};window.holdDownload = true})
  await click(fr.checkUpdates)
  await click(fr.applyUpdate + ' 2.3.0')
  await click(fr.applyUpdate + ' 2.3.0')
  await page.getByText(fr.installing,{exact:true}).waitFor()
  await tab('File de jeux')
  assert.match(await page.locator('tr.live').textContent(), /Blue Hour/)
  await page.evaluate(() => window.finishDownload())
  await click(fr.settings)
  await page.getByText(fr.installedUpdate + ' 2.3.0').waitFor()
  await tab('File de jeux')
  assert.match(await page.locator('tr.live').textContent(), /Blue Hour/)
  await click('Arrêter')
  await click('Réglages')
  assert.ok(await page.getByLabel(fr.pause).isChecked())
  await tab(fr.library)
  await click(fr.start)
  await page.locator('tr.live, .current').first().waitFor()
  await page.evaluate(() => window.emit({type:'paused'}))
  await click(fr.continueAnyway)
  assert.equal(await page.evaluate(() => window.continued),true)
  await page.evaluate(() => window.emit({type:'resumed'}))
  await click(fr.stop)
  await click(fr.settings)
  assert.equal(await page.getByLabel(fr.pause).isChecked(),false)
  const resumeSetting = page.getByLabel('Conserver la file en cas d’interruption')
  assert.equal(await resumeSetting.isChecked(), false)
  await audit('settings')
  await resumeSetting.check()
  await page.getByLabel('Afficher les pochettes Steam').uncheck()
  await page.reload()
  await page.waitForFunction(() => document.querySelector('.method select')?.value === 'rust')
  assert.equal(await page.evaluate(() => window.lastSource), undefined)
  external.length = 0
  await source.selectOption('rust')
  await click('Lire les badges')
  await shelf.first().waitFor()
  assert.equal(await page.evaluate(() => window.lastRecovery), 'save')
  assert.equal(await page.locator('.shelf img').count(), 0)
  assert.deepEqual(external, [])
  await changeSession.click()
  await source.selectOption('rust')
  await click(fr.read)
  await page.getByRole('button', { name: /Restaurer la file/ }).click()
  assert.equal(await page.locator('tbody tr').count(), 2)
  assert.match(await page.locator('tbody tr').first().textContent(), /The Silent Islands/)
  assert.equal(await page.locator('tr.live').count(), 0)
  await click('Reprendre')
  await page.locator('tr.live').waitFor()
  assert.deepEqual(await page.evaluate(() => [window.lastRecovery, window.selection]), [
    'resume',
    [[110, 101], false],
  ])
  await click('Arrêter')
  await tab('Diagnostics')
  await page
    .getByRole('log')
    .getByText(/Actualisez pour/)
    .waitFor()
  await click('Réglages')
  await click('Effacer la file sauvegardée')
  await page.getByText(/File sauvegardée effacée/).waitFor()
  assert.equal(await page.evaluate(() => window.discardSource), 'rust')
  await resumeSetting.uncheck()
  await page.waitForFunction(() => JSON.parse(localStorage.preferences).saveSteam === false)
  for (const lang of [...Object.keys(texts).filter((lang) => lang !== 'fr'), 'fr']) {
    await page.locator('.prefs .locale select').selectOption(lang)
    assert.equal(await page.locator('html').getAttribute('lang'), lang)
    await fits(780, 550)
    await tab(texts[lang].library)
    await fits(780, 550)
    await fits(1024, 680)
    await click(texts[lang].settings)
  }
  assert.deepEqual(
    await page.evaluate(() => Object.keys(JSON.parse(localStorage.preferences)).sort()),
    ['artwork', 'autoConnect', 'autoResume', 'autoUpdates', 'cacheEnabled', 'inventoryCheck', 'keepDays', 'language', 'minutes', 'notify', 'pause', 'preferSaved', 'profile', 'saveSteam', 'sort'],
  )
  await page.evaluate(() => (window.missing = ['steam_api64.dll']))
  await click('Vérifier les fichiers')
  await page
    .getByRole('alert')
    .getByText(/steam_api64.dll/)
    .waitFor()
  await tab('Bibliothèque')
  assert.ok(await button('Actualiser').isDisabled())
  await page.evaluate(() => (window.missing = []))
  await click('Vérifier les fichiers')
  await page.getByRole('alert').waitFor({ state: 'hidden' })
  assert.ok(await button('Actualiser').isEnabled())
  if (process.argv[2]) {
    const events = await rotationEvents(process.argv[2])
    await fits(1200, 820)
    await changeSession.click()
    await source.selectOption('rust')
    await click(fr.read)
    await page.evaluate((trace) => (window.replay = trace), events)
    await click(fr.start)
    await page.getByText(/Solar Drift · 3 min · Délai atteint/).waitFor()
    assert.equal(await page.locator('.current strong').innerText(), 'Skyline Valley')
    assert.equal(await page.locator('.earned strong').innerText(), '2')
    assert.equal(await page.locator('.inspector h2').innerText(), 'Skyline Valley')
    await capture('rotation')
    await tab('Diagnostics')
    await page
      .getByRole('log')
      .getByText(/Solar Drift.*Délai atteint.*3 min/)
      .waitFor()
    await capture('diagnostics')
    await click('Arrêter')
    console.log('CLI replay passed: 4 remaining at 180s, rotation, 2 observed drops')
  }
  await page.evaluate(() => {
    sessionStorage.sources = JSON.stringify({rust:true})
    localStorage.clear()
    localStorage.preferences = JSON.stringify({artwork:false})
  })
  await page.reload()
  await click(fr.read)
  await button(fr.start).waitFor()
  assert.equal(await page.evaluate(() => localStorage.getItem('badgeCache')), null)
  await click(fr.settings)
  const profile = page.getByLabel(fr.profile,{exact:true})
  assert.equal(await profile.inputValue(),'balanced')
  await profile.selectOption('large')
  await page.getByLabel(fr.cache,{exact:true}).check()
  await capture('settings')
  await tab(fr.library)
  await click(fr.refresh)
  await button(fr.start).waitFor()
  const stored = await page.evaluate(() => localStorage.badgeCache)
  assert.ok(stored && !stored.includes('Solar Drift'))
  await click(fr.refresh)
  await button(fr.start).waitFor()
  assert.equal(await page.evaluate(() => window.policy.counters[101][0]),4)
  await tab(fr.diag)
  const libraryPanel = page.locator('details').filter({hasText:fr.auditTitle})
  await libraryPanel.locator('summary').click()
  await libraryPanel.getByText(fr.badRows + ' · 1').waitFor()
  await click(fr.loadOwned)
  await libraryPanel.getByText('Owned extra',{exact:false}).waitFor()
  await libraryPanel.getByLabel('AppID',{exact:true}).fill('505')
  await click(fr.lookup)
  await libraryPanel.getByText('AppID 505 · ' + fr.cards + ' · 0').waitFor()
  await libraryPanel.locator('summary').click()
  await tab(fr.catalogue)
  await click(fr.checkBoosters)
  await page.locator('.entry').filter({hasText:'Owned extra'}).click()
  await page.locator('.info').filter({hasText:fr.eligible}).waitFor()
  await page.locator('.chosen .entry').filter({hasText:fr.onDisk}).waitFor()
  await fits(780,550)
  await capture('catalogue-small')
  await fits(1150,760)
  await capture('catalogue')
  await tab(fr.diag)
  await click(fr.check)
  await button(fr.start).waitFor()
  assert.deepEqual(await page.evaluate(() => window.policy.counters),{})
  await tab(fr.library)
  await page.evaluate(() => {window.stall = true})
  await click(fr.start)
  await button(fr.start).waitFor()
  assert.equal(await page.evaluate(() => window.policy.profile),'large')
  await tab(fr.diag)
  await page.getByRole('log').getByText(new RegExp(fr.clockStale)).waitFor()
  await click(fr.settings)
  await profile.selectOption('balanced')
  await tab(fr.library)
  await page.locator('select:has(option[value="few"])').selectOption('few')
  await cover('Solar Drift')
  await click(fr.only)
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.badgeCache).history[101][2]),1)
  await click(fr.start)
  await button(fr.retryNow).waitFor()
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.badgeCache).history[101][2]),2)
  await click(fr.retryNow)
  await click(fr.settings)
  await page.getByLabel(fr.cache,{exact:true}).uncheck()
  assert.equal(await page.evaluate(() => localStorage.getItem('badgeCache')),null)
  await page.getByLabel(fr.checkpoint,{exact:true}).check()
  await page.getByLabel(fr.autoResume,{exact:true}).check()
  await page.evaluate(() => {sessionStorage.noQueue = 'true'})
  await page.reload()
  await button(fr.start).waitFor()
  assert.equal(await page.locator('.resume').count(),0)
  assert.equal(await page.evaluate(() => window.lastRecovery),'save')
  // A deferred game must not stop another saved game from resuming. Never fill
  // the queue with unrelated library games when every saved game is deferred.
  await page.evaluate(() => {
    delete sessionStorage.noQueue
    const now = Math.floor(Date.now() / 1000)
    localStorage.preferences = JSON.stringify({...JSON.parse(localStorage.preferences), cacheEnabled:true})
    localStorage.badgeCache = JSON.stringify({
      scope:'a'.repeat(64), counters:{101:[4,now]},
      history:{110:[360,0,2,9,now], 101:[360,0,2,4,now]},
    })
  })
  await page.reload()
  await button(fr.retryNow).waitFor()
  assert.deepEqual(await page.evaluate(() => window.policy.counters), {})
  assert.equal(await page.locator('.resume').count(),0)
  assert.equal(await page.getByRole('button', {name:/Restaurer la file/}).count(),0)
  await page.evaluate(() => {
    const data = JSON.parse(localStorage.badgeCache)
    delete data.history[101]
    localStorage.badgeCache = JSON.stringify(data)
  })
  await page.reload()
  await page.locator('.resume').waitFor()
  await button(fr.offer + ' · 1').waitFor()
  await page.locator('.resume button').click()
  await click(fr.offer + ' · 1')
  assert.equal(await page.locator('tbody tr').count(),1)
  assert.match(await page.locator('tbody tr').first().textContent(), /Solar Drift/)
  assert.equal(await page.evaluate(() => window.lastRecovery),'save')
  await page.evaluate(() => localStorage.removeItem('badgeCache'))
  await page.reload()
  await page.locator('.resume button').click()
  assert.equal(await page.locator('.resume').count(),0)
  assert.equal(await page.evaluate(() => window.lastRecovery),'save')
  await page.reload()
  await page.locator('.resume').waitFor()
  await page.locator('tr.live').waitFor({timeout:18000})
  assert.deepEqual(await page.evaluate(() => [window.lastRecovery, window.selection]), ['resume',[[110,101],false]])
  await click(fr.stop)
  await button(fr.start).waitFor()
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.preferences).autoResume),false)
  console.log('Profiles, clock, cooldown, cache, boosters and guarded startup passed')
  assert.deepEqual(errors, [])
  assert.deepEqual(violations, [])
  console.log('Automated WCAG A/AA checks passed')
  console.log('Offline library, sign-in, privacy, queue and recovery interactions passed')
} finally {
  await browser.close()
  await server.close()
}
