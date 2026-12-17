<script lang="ts">
  import type { TaskItem } from '../types'
  import { getPetMeta } from '../pets/registry'
  import PetAvatar from '../pets/PetAvatar.svelte'
  import Toggle from './Toggle.svelte'

  export let task: TaskItem
  export let onToggleReminder: (id: string) => void = () => {}
  export let onComplete: (id: string) => void = () => {}
  export let onEdit: (task: TaskItem) => void = () => {}
  export let onDelete: (id: string) => void = () => {}

  $: petMeta = getPetMeta(task.pet)

  function formatDue(raw: string): string {
    const dt = new Date(raw)
    if (Number.isNaN(dt.getTime())) return raw
    return dt.toLocaleString(undefined, {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: '2-digit'
    })
  }
</script>

<div class="task-card" class:is-done={task.done}>
  <button
    type="button"
    class="task-check"
    aria-label={task.done ? 'Mark incomplete' : 'Mark complete'}
    on:click={() => onComplete(task.id)}
  >
    {#if task.done}✓{/if}
  </button>

  <div class="task-pet" title={petMeta.name}>
    <PetAvatar pet={task.pet} state={task.done ? 'happy' : 'idle'} size={48} />
  </div>

  <div class="task-info">
    <div class="task-title">{task.title}</div>
    <div class="task-meta">
      <span>{formatDue(task.dueAt)}</span>
      {#if task.repeat !== 'none'}
        <span class="meta-pill">{task.repeat}</span>
      {/if}
      {#if task.snoozedUntil}
        <span class="meta-pill is-snoozed">snoozed</span>
      {/if}
    </div>
  </div>

  <div class="task-controls">
    <Toggle
      checked={task.reminderEnabled}
      label={`Toggle reminder for ${task.title}`}
      onChange={() => onToggleReminder(task.id)}
    />
    <button type="button" class="icon-btn" title="Edit task" on:click={() => onEdit(task)}>✎</button>
    <button type="button" class="icon-btn is-del" title="Delete task" on:click={() => onDelete(task.id)}>✕</button>
  </div>
</div>

<style>
  .task-card {
    background: var(--rd-surface);
    border-radius: var(--rd-radius);
    padding: 14px 16px;
    display: flex;
    align-items: center;
    gap: 12px;
    box-shadow: var(--rd-shadow-sm);
    transition: transform 0.15s ease, opacity 0.15s ease;
  }

  .task-card:hover {
    transform: translateY(-1px);
    box-shadow: var(--rd-shadow-md);
  }

  .task-card.is-done {
    opacity: 0.65;
  }

  .task-check {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: 2px solid var(--rd-accent);
    background: transparent;
    color: #ffffff;
    font-size: 13px;
    font-weight: 800;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .task-card.is-done .task-check {
    background: var(--rd-success);
    border-color: var(--rd-success);
  }

  .task-pet {
    width: 48px;
    height: 48px;
    border-radius: 14px;
    background: var(--rd-secondary);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .task-info {
    flex: 1;
    min-width: 0;
  }

  .task-title {
    font-size: 15px;
    font-weight: 700;
    color: var(--rd-text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .task-card.is-done .task-title {
    text-decoration: line-through;
  }

  .task-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--rd-muted);
    margin-top: 3px;
  }

  .meta-pill {
    background: var(--rd-bg);
    color: var(--rd-accent);
    padding: 2px 8px;
    border-radius: 999px;
    font-weight: 700;
    font-size: 11px;
    text-transform: capitalize;
  }

  .meta-pill.is-snoozed {
    background: #fef3c7;
    color: #b45309;
  }

  .task-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .icon-btn {
    border: none;
    background: var(--rd-secondary);
    color: var(--rd-muted);
    width: 30px;
    height: 30px;
    border-radius: 10px;
    cursor: pointer;
    font-size: 13px;
    font-weight: 700;
  }

  .icon-btn:hover {
    background: var(--rd-bg);
    color: var(--rd-text);
  }

  .icon-btn.is-del:hover {
    background: #fee2e2;
    color: #dc2626;
  }
</style>
