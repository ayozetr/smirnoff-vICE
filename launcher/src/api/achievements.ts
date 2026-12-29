import { invoke } from '@tauri-apps/api/core'
import type { Config } from '../types'

// What the game recorded on this PC (src-tauri/src/achievements.rs). Dates are Unix seconds.
export interface Achievement {
  id: number
  percent: number
  /** None when it was already in the save before it was recorded. */
  unlockedAt: number | null
}

export interface Achievements {
  /** The game has written its achievements down at least once. */
  recorded: boolean
  achievements: Achievement[]
}

export function listAchievements(config: Config): Promise<Achievements> {
  return invoke<Achievements>('list_achievements', { config })
}
