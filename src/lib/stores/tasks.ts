import { writable } from 'svelte/store'
import type { TaskItem } from '../types'
import { invokeCommand } from './bridge'
import { settingsStore } from './settings'
import type { AppData } from '../types'

export const tasksStore = writable<TaskItem[]>([])

export async function refreshAppData(): Promise<AppData> {
  const data = await invokeCommand<AppData>('get_app_data')
  tasksStore.set(data.tasks)
  settingsStore.set(data.settings)
  return data
}

export async function saveTask(task: TaskItem): Promise<void> {
  const data = await invokeCommand<AppData>('save_task', { task })
  tasksStore.set(data.tasks)
  settingsStore.set(data.settings)
}

export async function deleteTask(taskId: string): Promise<void> {
  const data = await invokeCommand<AppData>('delete_task', { taskId })
  tasksStore.set(data.tasks)
}

export async function toggleTaskReminder(taskId: string): Promise<void> {
  const data = await invokeCommand<AppData>('toggle_task_reminder', { taskId })
  tasksStore.set(data.tasks)
}

export async function completeTask(taskId: string): Promise<void> {
  const data = await invokeCommand<AppData>('complete_task', { taskId })
  tasksStore.set(data.tasks)
}

export async function snoozeTask(taskId: string, minutes?: number): Promise<void> {
  const data = await invokeCommand<AppData>('snooze_task', { taskId, minutes })
  tasksStore.set(data.tasks)
}

export async function dismissReminder(taskId: string): Promise<void> {
  const data = await invokeCommand<AppData>('dismiss_reminder', { taskId })
  tasksStore.set(data.tasks)
}
