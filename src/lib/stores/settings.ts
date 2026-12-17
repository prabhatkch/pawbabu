import { writable } from 'svelte/store'
import type { AppData, AppSettings } from '../types'
import { DEFAULT_APP_DATA, invokeCommand } from './bridge'

export const settingsStore = writable<AppSettings>({ ...DEFAULT_APP_DATA.settings })

export async function updateSettings(next: AppSettings): Promise<void> {
  const data = await invokeCommand<AppData>('update_settings', { settings: next })
  settingsStore.set(data.settings)
}

export async function openManagerWindow(): Promise<void> {
  await invokeCommand<void>('open_manager_window')
}

export async function triggerTestReminder(): Promise<void> {
  await invokeCommand<void>('trigger_test_reminder')
}
