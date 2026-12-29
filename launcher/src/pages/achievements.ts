// The Achievements page: all 54, how far the player is, and how the in-game
// notice looks and sounds. Everything comes from the file the game keeps on
// this PC (src-tauri/src/achievements.rs); nothing is sent anywhere.
// Adapted from Tequila v0.8.2 (launcher/src/trophies/trophies.ts), GPL-3.0-or-later.

import { type Achievement, type Achievements, listAchievements } from '../api/achievements'
import { backendText } from '../backend-text'
import { icons } from '../controls'
import { getLanguage } from '../i18n'
import { renderFieldByKey, tx } from '../render'
import { state } from '../state'
import { esc } from '../ui'
import { type Page, views } from '../views'
import catalog from './achievements/names.json' with { type: 'json' }
import './achievements.css'

type Filter = 'all' | 'unlocked' | 'locked'

/** The game does not say how these are earned. */
const SECRET = [46, 47, 48, 49]
/** Worth this much or more: one of the few gold ones. */
const RARE = 50
/** How loud the game plays the chime (`LARP_ACHIEVEMENT_VOLUME`, as in src-tauri/src/config.rs). */
const VOLUMES: Record<string, number> = { off: 0, low: 0.25, normal: 0.5, high: 0.85 }
const OPTIONS = ['achievements', 'achievementSize', 'achievementPlace', 'achievementVolume']

const names = catalog.names as unknown as Record<string, [string, string][]>
const worth: number[] = catalog.worth
const totalPoints = worth.reduce((sum, points) => sum + points, 0)

let found: Achievements | undefined
let failed: string | undefined
let loading = false
let request = 0
let filter: Filter = 'all'

function nameOf(id: number): [string, string] {
  return (names[getLanguage()] ?? names.en)[id - 1] ?? names.en[id - 1]
}

function redraw(): void {
  if (state.tab === 'Achievements') views.renderPane()
}

/** Reads the game's file again (opening the page, a session that ended, another data folder). */
export async function refreshAchievements(): Promise<void> {
  const mine = ++request
  if (!state.config.paths.dataDir) {
    found = undefined
    failed = undefined
    loading = false
    redraw()
    return
  }
  loading = true
  try {
    const next = await listAchievements(state.config)
    if (mine !== request) return
    found = next
    failed = undefined
  } catch (error) {
    if (mine !== request) return
    found = undefined
    failed = String(error)
  }
  loading = false
  redraw()
}

export function runAchievementsAction(name: string, button?: HTMLButtonElement): void {
  if (name === 'achievements-filter' && button?.dataset.filter) {
    filter = button.dataset.filter as Filter
    redraw()
    document.querySelector<HTMLElement>(`[data-action="achievements-filter"][data-filter="${filter}"]`)?.focus()
  } else if (name === 'achievements-refresh') {
    void refreshAchievements()
  }
}

/** The chime as the game makes it (larp-hle `achievements/sound.rs`), at the chosen volume. */
export function previewAchievementSound(): void {
  const volume = VOLUMES[state.config.launch.achievementVolume] ?? VOLUMES.normal
  const Context = globalThis.AudioContext
  if (!volume || !Context) return
  try {
    const audio = new Context()
    const end = audio.currentTime + 1.3
    const out = audio.createGain()
    out.gain.value = volume * 0.5
    out.connect(audio.destination)
    for (const [pitch, start] of [[659.25, 0], [830.61, 0.09], [987.77, 0.18]]) {
      for (const [multiple, level] of [[1, 1], [2, 0.18]]) {
        const tone = audio.createOscillator()
        const gain = audio.createGain()
        const at = audio.currentTime + start
        tone.frequency.value = pitch * multiple
        gain.gain.setValueAtTime(0, at)
        gain.gain.linearRampToValueAtTime(level, at + 0.006)
        gain.gain.setTargetAtTime(0, at + 0.006, 0.32)
        tone.connect(gain).connect(out)
        tone.start(at)
        tone.stop(end)
      }
    }
    window.setTimeout(() => void audio.close(), 1500)
  } catch {
    // No sound device: the setting still saves.
  }
}

function card(id: number, achievement: Achievement | undefined): string {
  const percent = achievement?.percent ?? 0
  const got = percent >= 100
  const hidden = SECRET.includes(id) && !got
  const [name, about] = hidden ? [tx('Secret achievement'), tx('Keep playing to find out what it is.')] : nameOf(id).map(esc)
  const points = worth[id - 1]
  let foot = ''
  if (got) {
    const day = achievement?.unlockedAt && new Date(achievement.unlockedAt * 1000)
      .toLocaleDateString(getLanguage(), { day: 'numeric', month: 'long', year: 'numeric' })
    foot = `<p class="ach-when">${day ? tx('Unlocked on {0}', day) : tx('Already in your save')}</p>`
  } else if (percent > 0) {
    foot = `<div class="ach-far" aria-hidden="true"><i style="width:${percent}%"></i></div><span class="ach-percent" data-no-i18n>${percent}%</span>`
  }
  return `
    <article class="ach-card${got ? ' is-got' : ''}${points >= RARE ? ' is-rare' : ''}">
      <span class="ach-icon">${icons.achievements}</span>
      <div class="ach-text">
        <h3 data-no-i18n>${name}</h3>
        <p data-no-i18n>${about}</p>
        ${foot ? `<div class="ach-foot">${foot}</div>` : ''}
      </div>
      <span class="ach-points" data-no-i18n>${points}<small>G</small></span>
    </article>`
}

function note(): string {
  const said = !state.config.paths.dataDir ? undefined
    : failed ? [tx('Could not read your achievements.'), esc(backendText(failed))]
    : !found || found.recorded ? undefined
    : state.config.launch.achievements
      ? [tx('Nothing recorded yet.'), tx('Start the game and load your save: what it already has shows up here within a minute.')]
      : [tx('Achievements are off.'), tx('Turn them on, then start the game once: what your save already has shows up here within a minute.')]
  if (!said) return ''
  return `<div class="callout" role="note"><div class="callout-body"><span class="callout-icon">${icons.info}</span>
    <p class="callout-text"><strong>${said[0]}</strong> <span>${said[1]}</span></p></div></div>`
}

function render(): string {
  const of = new Map(found?.achievements.map(achievement => [achievement.id, achievement]))
  const percent = (id: number) => of.get(id)?.percent ?? 0
  const ids = worth.map((_, i) => i + 1)
  const got = ids.filter(id => percent(id) >= 100)
  const points = got.reduce((sum, id) => sum + worth[id - 1], 0)
  const shown = ids
    .filter(id => filter === 'all' || (filter === 'unlocked') === percent(id) >= 100)
    // The newest unlocks first, then the nearest to it, then the game's order.
    .sort((a, b) => percent(b) - percent(a) || (of.get(b)?.unlockedAt ?? 0) - (of.get(a)?.unlockedAt ?? 0) || a - b)
  const choice = (value: Filter, label: string, count: number) =>
    `<button type="button" class="seg-btn" role="radio" data-action="achievements-filter" data-filter="${value}"
      aria-checked="${filter === value}" tabindex="${filter === value ? 0 : -1}"><span>${label}</span> <span class="ach-count" data-no-i18n>${count}</span></button>`
  const dataDir = state.config.paths.dataDir
  return `
    <div class="achievements-page">
      <section class="page-head ach-head" aria-labelledby="achievements-heading">
        <div class="ach-summary">
          <h1 id="achievements-heading" tabindex="-1">${tx('{0} of {1} unlocked', got.length, ids.length)}</h1>
          <p>${tx('{0} of {1} points', points, totalPoints)}${loading ? ` · ${tx('Loading achievements…')}` : ''}</p>
          <div class="ach-meter" role="progressbar" aria-valuemin="0" aria-valuemax="${totalPoints}" aria-valuenow="${points}"
            aria-label="${tx('{0} of {1} points', points, totalPoints)}"><i style="width:${(points / totalPoints) * 100}%"></i></div>
        </div>
        <div class="runtime-actions">
          ${dataDir
            ? `<button type="button" class="btn ghost" data-action="achievements-refresh"${loading ? ' disabled' : ''}>${tx('Refresh')}</button>`
            : `<button type="button" class="btn sm" data-jump-settings="launcher" data-focus-path="dataDir">${tx('Choose data folder')}</button>`}
        </div>
      </section>
      ${note()}
      <section class="ach-options" aria-labelledby="ach-notice-heading">
        <div class="card-head"><h2 class="card-title" id="ach-notice-heading">${tx('In-game notice')}</h2></div>
        <p class="setting-desc ach-private">${tx('Kept in your data folder on this PC. Nothing is sent anywhere.')}</p>
        <div class="flat-rows">${OPTIONS.map(renderFieldByKey).join('')}</div>
      </section>
      <section class="ach-list" aria-labelledby="ach-list-heading">
        <div class="card-head ach-list-head">
          <h2 class="card-title" id="ach-list-heading">${tx('Achievements')}</h2>
          <div class="segmented" role="radiogroup" aria-label="${tx('Show')}">
            ${choice('all', tx('All'), ids.length)}${choice('unlocked', tx('Unlocked'), got.length)}${choice('locked', tx('Locked'), ids.length - got.length)}
          </div>
        </div>
        ${shown.length ? `<div class="ach-grid">${shown.map(id => card(id, of.get(id))).join('')}</div>`
          : `<p class="ach-empty">${tx('Nothing here yet.')}</p>`}
      </section>
    </div>`
}

const achievementsPage: Page = {
  render,
  restoreFocus: true,
}

export { achievementsPage }
