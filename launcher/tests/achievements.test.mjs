import assert from 'node:assert/strict'
import { registerHooks } from 'node:module'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { launcherScript, modules } from './launcher-source.mjs'
import catalog from '../src/pages/achievements/names.json' with { type: 'json' }

registerHooks({
  resolve(specifier, context, next) {
    return next(specifier.startsWith('.') && !/\.[jt]s$/.test(specifier) ? specifier + '.ts' : specifier, context)
  },
})
const { esc } = await import('../src/ui.ts')

const page = modules.find(file => file.fileName === 'pages/achievements.ts')
const source = launcherScript(page.statements
  .filter(node => !ts.isImportDeclaration(node) && !ts.isExportDeclaration(node))
  .map(node => node.getText().replace(/^export /, '')).join('\n'))

function fixture(read) {
  const app = {
    tab: 'Achievements', redraws: 0, catalog, esc,
    config: { paths: { dataDir: 'D:\\data' }, launch: { achievements: false, achievementVolume: 'normal' } },
    icons: { achievements: '<svg/>', info: '<i/>' },
    tx: (text, ...args) => esc(text.replace(/\{(\d)\}/g, (_, i) => args[i])),
    getLanguage: () => 'en', backendText: String, renderFieldByKey: key => `[${key}]`,
    renderPane() { app.redraws++ },
    listAchievements: config => read(config),
    document: { querySelector: () => null },
  }
  runInNewContext(source, app)
  return app
}

test('the page lists all 54 and tells why nothing is there yet', async () => {
  const app = fixture(async () => ({ recorded: false, achievements: [] }))
  assert.equal(catalog.worth.length, 54)
  assert.equal(catalog.worth.reduce((a, b) => a + b, 0), 1000)
  for (const list of Object.values(catalog.names)) assert.equal(list.length, 54)
  await app.refreshAchievements()
  let html = app.render()
  assert.match(html, /0 of 54 unlocked/)
  assert.match(html, /0 of 1000 points/)
  assert.match(html, /Achievements are off\./)
  for (const key of ['achievements', 'achievementSize', 'achievementPlace', 'achievementVolume']) assert.ok(html.includes(`[${key}]`), key)
  assert.equal(html.match(/class="ach-card/g).length, 54)
  app.config.launch.achievements = true
  html = app.render()
  assert.match(html, /Nothing recorded yet\./)
  assert.doesNotMatch(html, /Achievements are off/)
  // Without a data folder there is nothing to read: the page points to it.
  app.config.paths.dataDir = ''
  await app.refreshAchievements()
  html = app.render()
  assert.match(html, /data-focus-path="dataDir"/)
  assert.doesNotMatch(html, /callout/)
})

test('unlocked ones come first, secrets stay secret and the filter narrows the list', async () => {
  const app = fixture(async () => ({
    recorded: true,
    achievements: [
      { id: 2, percent: 100, unlockedAt: 1_798_310_619 },
      { id: 6, percent: 100, unlockedAt: null },
      { id: 46, percent: 50, unlockedAt: null },
    ],
  }))
  await app.refreshAchievements()
  assert.equal(app.redraws, 1)
  const html = app.render()
  assert.match(html, /2 of 54 unlocked/)
  assert.match(html, /70 of 1000 points/)
  assert.doesNotMatch(html, /callout/)
  const cards = html.match(/<article[\s\S]*?<\/article>/g)
  assert.match(cards[0], /Paradise lost/)
  assert.match(cards[0], /Unlocked on .*2026/)
  assert.match(cards[1], /class="ach-card is-got is-rare"/)
  assert.match(cards[1], /Already in your save/)
  assert.match(cards[2], /Secret achievement/)
  assert.match(cards[2], /width:50%/)
  assert.ok(!html.includes(catalog.names.en[45][0]), 'a secret one is not named before it is earned')
  app.runAchievementsAction('achievements-filter', { dataset: { filter: 'locked' } })
  const locked = app.render()
  assert.equal(locked.match(/class="ach-card/g).length, 52)
  assert.doesNotMatch(locked, /Paradise lost/)
  assert.match(locked, /data-filter="locked"\s+aria-checked="true"/)
  app.runAchievementsAction('achievements-filter', { dataset: { filter: 'unlocked' } })
  assert.equal(app.render().match(/class="ach-card/g).length, 2)
})

test('a late read never replaces a newer one, and a broken file is shown as an error', async () => {
  const pending = Promise.withResolvers()
  let next = () => pending.promise
  const app = fixture(() => next())
  const older = app.refreshAchievements()
  next = async () => ({ recorded: true, achievements: [{ id: 3, percent: 100, unlockedAt: null }] })
  await app.refreshAchievements()
  pending.resolve({ recorded: true, achievements: [] })
  await older
  assert.match(app.render(), /1 of 54 unlocked/)
  next = async () => { throw new Error('D:\\data\\7952987A\\achievements.json cannot be read <x>') }
  await app.refreshAchievements()
  const html = app.render()
  assert.match(html, /Could not read your achievements\./)
  assert.ok(html.includes('cannot be read &lt;x&gt;'))
  assert.match(html, /0 of 54 unlocked/)
})
