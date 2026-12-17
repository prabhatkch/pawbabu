import type { AppData, AppSettings, ReminderPayload, TaskItem } from '../types'

const PREVIEW_KEY = 'pawbabu_preview_v1'

export const DEFAULT_APP_DATA: AppData = {
  settings: {
    defaultPet: 'cat',
    snoozeMinutes: 5,
    autostart: false,
    dnd: false,
    sound: true,
    petSize: 'medium',
    petVisible: true,
    userName: ''
  },
  tasks: []
}

export function isTauriEnv(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

function readPreviewData(): AppData {
  if (typeof localStorage === 'undefined') return structuredClone(DEFAULT_APP_DATA)
  try {
    const raw = localStorage.getItem(PREVIEW_KEY)
    if (!raw) return structuredClone(DEFAULT_APP_DATA)
    const parsed = JSON.parse(raw) as Partial<AppData>
    return {
      settings: { ...DEFAULT_APP_DATA.settings, ...(parsed.settings ?? {}) },
      tasks: Array.isArray(parsed.tasks) ? parsed.tasks : []
    }
  } catch {
    return structuredClone(DEFAULT_APP_DATA)
  }
}

function writePreviewData(data: AppData): void {
  if (typeof localStorage === 'undefined') return
  localStorage.setItem(PREVIEW_KEY, JSON.stringify(data))
  window.dispatchEvent(new CustomEvent('pawbabu-preview-update', { detail: data }))
}

export async function invokeCommand<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauriEnv()) {
    const { invoke } = await import('@tauri-apps/api/core')
    return invoke<T>(cmd, args)
  }

  // Browser preview fallback
  const data = readPreviewData()
  switch (cmd) {
    case 'get_app_data':
      return data as unknown as T
    case 'save_task': {
      const incoming = args?.task as TaskItem
      const task: TaskItem = {
        ...incoming,
        id: incoming.id || (typeof crypto !== 'undefined' && crypto.randomUUID ? crypto.randomUUID() : `task-${Date.now()}`)
      }
      const idx = data.tasks.findIndex((t) => t.id === task.id)
      if (idx >= 0) data.tasks[idx] = task
      else data.tasks.push(task)
      writePreviewData(data)
      return data as unknown as T
    }
    case 'delete_task': {
      const id = String(args?.taskId ?? '')
      data.tasks = data.tasks.filter((t) => t.id !== id)
      writePreviewData(data)
      return data as unknown as T
    }
    case 'toggle_task_reminder': {
      const id = String(args?.taskId ?? '')
      const t = data.tasks.find((item) => item.id === id)
      if (t) t.reminderEnabled = !t.reminderEnabled
      writePreviewData(data)
      return data as unknown as T
    }
    case 'complete_task': {
      const id = String(args?.taskId ?? '')
      const t = data.tasks.find((item) => item.id === id)
      if (t) {
        if (t.repeat === 'daily' || t.repeat === 'weekly') {
          const dt = new Date(t.dueAt)
          if (!Number.isNaN(dt.getTime())) {
            dt.setDate(dt.getDate() + (t.repeat === 'daily' ? 1 : 7))
            const pad = (n: number) => String(n).padStart(2, '0')
            t.dueAt = `${dt.getFullYear()}-${pad(dt.getMonth() + 1)}-${pad(dt.getDate())}T${pad(dt.getHours())}:${pad(dt.getMinutes())}:00`
          }
          t.snoozedUntil = null
          t.done = false
        } else {
          t.done = !t.done
          t.snoozedUntil = null
        }
      }
      writePreviewData(data)
      return data as unknown as T
    }
    case 'snooze_task': {
      const id = String(args?.taskId ?? '')
      const mins = Number(args?.minutes ?? data.settings.snoozeMinutes) || 5
      const t = data.tasks.find((item) => item.id === id)
      if (t) {
        const dt = new Date(Date.now() + mins * 60_000)
        const pad = (n: number) => String(n).padStart(2, '0')
        t.snoozedUntil = `${dt.getFullYear()}-${pad(dt.getMonth() + 1)}-${pad(dt.getDate())}T${pad(dt.getHours())}:${pad(dt.getMinutes())}:${pad(dt.getSeconds())}`
      }
      writePreviewData(data)
      return data as unknown as T
    }
    case 'dismiss_reminder': {
      const id = String(args?.taskId ?? '')
      const t = data.tasks.find((item) => item.id === id)
      if (t) {
        t.reminderEnabled = false
        t.snoozedUntil = null
      }
      writePreviewData(data)
      return data as unknown as T
    }
    case 'update_settings': {
      data.settings = args?.settings as AppSettings
      writePreviewData(data)
      return data as unknown as T
    }
    case 'trigger_test_reminder': {
      const payload: ReminderPayload = {
        taskId: 'preview',
        title: 'Time to stretch! 🐾',
        pet: data.settings.defaultPet,
        dueAt: new Date().toISOString()
      }
      window.dispatchEvent(new CustomEvent('pawbabu-preview-reminder', { detail: payload }))
      return undefined as unknown as T
    }
    default:
      return undefined as unknown as T
  }
}

export async function subscribeEvents(
  onData: (data: AppData) => void,
  onReminder: (payload: ReminderPayload) => void
): Promise<() => void> {
  if (isTauriEnv()) {
    const { listen } = await import('@tauri-apps/api/event')
    const unlistenData = await listen<AppData>('pawbabu://data-updated', (e) => onData(e.payload))
    const unlistenRem = await listen<ReminderPayload>('pawbabu://reminder', (e) => onReminder(e.payload))
    return () => {
      unlistenData()
      unlistenRem()
    }
  }

  const handleData = (e: Event) => onData((e as CustomEvent<AppData>).detail)
  const handleRem = (e: Event) => onReminder((e as CustomEvent<ReminderPayload>).detail)
  window.addEventListener('pawbabu-preview-update', handleData)
  window.addEventListener('pawbabu-preview-reminder', handleRem)
  return () => {
    window.removeEventListener('pawbabu-preview-update', handleData)
    window.removeEventListener('pawbabu-preview-reminder', handleRem)
  }
}
