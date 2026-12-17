export type PetId = 'cat' | 'dog' | 'elephant' | 'panda' | 'mouse' | 'deer'

export type PetState = 'idle' | 'blink' | 'happy' | 'alert' | 'sleep' | 'celebrate'

export type RepeatRule = 'none' | 'daily' | 'weekly'

export type PetSize = 'small' | 'medium' | 'large'

export interface PetMeta {
  id: PetId
  name: string
  tagline: string
  accent: string
  badgeBg: string
}

export interface TaskItem {
  id: string
  title: string
  dueAt: string
  repeat: RepeatRule
  pet: PetId
  reminderEnabled: boolean
  done: boolean
  snoozedUntil: string | null
}

export interface AppSettings {
  defaultPet: PetId
  snoozeMinutes: number
  autostart: boolean
  dnd: boolean
  sound: boolean
  petSize: PetSize
  petVisible: boolean
  userName: string
}

export interface AppData {
  settings: AppSettings
  tasks: TaskItem[]
}

export interface ReminderPayload {
  taskId: string
  title: string
  pet: PetId
  dueAt: string
}
