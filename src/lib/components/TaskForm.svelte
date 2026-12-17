<script lang="ts">
  import type { PetId, RepeatRule, TaskItem } from '../types'
  import PetPicker from './PetPicker.svelte'
  import Toggle from './Toggle.svelte'

  export let initialTask: TaskItem | null = null
  export let defaultPet: PetId = 'cat'
  export let onSave: (task: TaskItem) => void = () => {}
  export let onCancel: () => void = () => {}

  function defaultDueInput(): string {
    const dt = new Date(Date.now() + 30 * 60_000)
    const pad = (n: number) => String(n).padStart(2, '0')
    return `${dt.getFullYear()}-${pad(dt.getMonth() + 1)}-${pad(dt.getDate())}T${pad(dt.getHours())}:${pad(dt.getMinutes())}`
  }

  let title = initialTask?.title ?? ''
  let dueAt = initialTask?.dueAt ? initialTask.dueAt.slice(0, 16) : defaultDueInput()
  let repeat: RepeatRule = initialTask?.repeat ?? 'none'
  let pet: PetId = initialTask?.pet ?? defaultPet
  let reminderEnabled = initialTask?.reminderEnabled ?? true

  function handleSubmit() {
    const clean = title.trim()
    if (!clean) return
    const normalizedDue = dueAt.length === 16 ? `${dueAt}:00` : dueAt
    onSave({
      id: initialTask?.id ?? '',
      title: clean,
      dueAt: normalizedDue,
      repeat,
      pet,
      reminderEnabled,
      done: initialTask?.done ?? false,
      snoozedUntil: null
    })
  }
</script>

<form class="task-form" on:submit|preventDefault={handleSubmit}>
  <h2 class="form-heading">{initialTask ? 'Edit Task' : 'New Task'}</h2>

  <div class="field">
    <label for="task-title">What should your buddy remind you about?</label>
    <input
      id="task-title"
      type="text"
      bind:value={title}
      placeholder="e.g. Drink water, Stretch, Submit report..."
      required
    />
  </div>

  <div class="field-row">
    <div class="field">
      <label for="task-due">Date &amp; Time</label>
      <input id="task-due" type="datetime-local" bind:value={dueAt} required />
    </div>

    <div class="field">
      <label for="task-repeat">Repeat</label>
      <select id="task-repeat" bind:value={repeat}>
        <option value="none">Does not repeat</option>
        <option value="daily">Daily</option>
        <option value="weekly">Weekly</option>
      </select>
    </div>
  </div>

  <div class="field">
    <span class="field-label">Pick a buddy for this reminder</span>
    <PetPicker selected={pet} compact={true} onSelect={(id) => (pet = id)} />
  </div>

  <div class="reminder-row">
    <div>
      <div style="font-weight: 700; font-size: 14px;">Enable Reminder</div>
      <div style="font-size: 12px; color: var(--rd-muted);">Your pet pops up with a gentle bubble when due</div>
    </div>
    <Toggle checked={reminderEnabled} label="Enable reminder" onChange={(v) => (reminderEnabled = v)} />
  </div>

  <div class="form-actions">
    <button type="button" class="btn-secondary" on:click={onCancel}>Cancel</button>
    <button type="submit" class="btn-primary">Save Task</button>
  </div>
</form>

<style>
  .task-form {
    background: var(--rd-surface);
    border-radius: var(--rd-radius);
    padding: 24px;
    box-shadow: var(--rd-shadow-md);
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .form-heading {
    margin: 0;
    font-size: 20px;
    font-weight: 800;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex: 1;
  }

  .field label,
  .field-label {
    font-size: 12.5px;
    font-weight: 700;
    color: var(--rd-muted);
  }

  .field input,
  .field select {
    padding: 10px 14px;
    border-radius: 14px;
    border: 1.5px solid #dbeafe;
    background: var(--rd-secondary);
    font-size: 14px;
    color: var(--rd-text);
    outline: none;
  }

  .field input:focus,
  .field select:focus {
    border-color: var(--rd-accent);
    background: #ffffff;
  }

  .field-row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .reminder-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 14px;
    border-radius: 16px;
    background: var(--rd-secondary);
  }

  .form-actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 4px;
  }

  .btn-primary,
  .btn-secondary {
    border: none;
    border-radius: 999px;
    padding: 10px 20px;
    font-size: 13.5px;
    font-weight: 700;
    cursor: pointer;
  }

  .btn-primary {
    background: var(--rd-accent);
    color: #ffffff;
  }

  .btn-secondary {
    background: var(--rd-bg);
    color: var(--rd-text);
  }
</style>
