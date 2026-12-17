<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import type { AppSettings, PetId, PetSize, TaskItem } from '../lib/types'
  import { subscribeEvents } from '../lib/stores/bridge'
  import {
    completeTask,
    deleteTask,
    refreshAppData,
    saveTask,
    tasksStore,
    toggleTaskReminder
  } from '../lib/stores/tasks'
  import { settingsStore, triggerTestReminder, updateSettings } from '../lib/stores/settings'
  import PetPicker from '../lib/components/PetPicker.svelte'
  import PetAvatar from '../lib/pets/PetAvatar.svelte'
  import TaskCard from '../lib/components/TaskCard.svelte'
  import TaskForm from '../lib/components/TaskForm.svelte'
  import Toggle from '../lib/components/Toggle.svelte'

  type Tab = 'tasks' | 'pets' | 'settings'
  let activeTab: Tab = 'tasks'
  let showTaskForm = false
  let editingTask: TaskItem | null = null
  let unsub: (() => void) | null = null

  function openNewTask() {
    editingTask = null
    showTaskForm = true
    activeTab = 'tasks'
  }

  function openEditTask(task: TaskItem) {
    editingTask = task
    showTaskForm = true
    activeTab = 'tasks'
  }

  async function handleSaveTask(task: TaskItem) {
    await saveTask(task)
    showTaskForm = false
    editingTask = null
  }

  async function patchSettings(partial: Partial<AppSettings>) {
    await updateSettings({ ...$settingsStore, ...partial })
  }

  async function handleSelectDefaultPet(id: PetId) {
    await patchSettings({ defaultPet: id })
  }

  onMount(async () => {
    document.body.classList.add('is-manager-window')
    await refreshAppData()
    unsub = await subscribeEvents(
      (data) => {
        tasksStore.set(data.tasks)
        settingsStore.set(data.settings)
      },
      () => {}
    )
  })

  onDestroy(() => {
    if (unsub) unsub()
  })
</script>

<div class="manager-shell">
  <header class="topbar">
    <div class="brand">
      <span class="brand-dot"><PetAvatar pet={$settingsStore.defaultPet} state="idle" size={34} /></span>
      <div>
        <div class="brand-title-row">
          <h1>Pawbabu</h1>
          <span class="readime-pill">by Readime</span>
        </div>
        <p>
          {$settingsStore.userName?.trim()
            ? `Hi ${$settingsStore.userName.trim()} — your gentle desktop task buddy`
            : 'Your gentle desktop task buddy'}
        </p>
      </div>
    </div>

    <nav class="tabs" aria-label="Main sections">
      <button
        type="button"
        class="tab-btn"
        class:active={activeTab === 'tasks'}
        on:click={() => {
          activeTab = 'tasks'
          showTaskForm = false
        }}
      >
        Tasks
      </button>
      <button
        type="button"
        class="tab-btn"
        class:active={activeTab === 'pets'}
        on:click={() => (activeTab = 'pets')}
      >
        Pets
      </button>
      <button
        type="button"
        class="tab-btn"
        class:active={activeTab === 'settings'}
        on:click={() => (activeTab = 'settings')}
      >
        Settings
      </button>
    </nav>
  </header>

  <main class="content">
    {#if $settingsStore.dnd}
      <div class="dnd-banner">
        <span>🌙 Do Not Disturb is on — your buddy is resting quietly.</span>
        <button type="button" on:click={() => patchSettings({ dnd: false })}>Resume</button>
      </div>
    {/if}

    {#if activeTab === 'tasks'}
      {#if showTaskForm}
        <TaskForm
          initialTask={editingTask}
          defaultPet={$settingsStore.defaultPet}
          onSave={handleSaveTask}
          onCancel={() => {
            showTaskForm = false
            editingTask = null
          }}
        />
      {:else}
        <div class="section-head">
          <div>
            <h2>Your Reminders</h2>
            <p>{$tasksStore.filter((t) => !t.done).length} upcoming tasks</p>
          </div>
          <button type="button" class="btn-add" on:click={openNewTask}>+ Add Task</button>
        </div>

        {#if $tasksStore.length === 0}
          <div class="empty-state">
            <div style="font-size: 36px; margin-bottom: 8px;">🐾</div>
            <h3>No tasks yet</h3>
            <p>Add a task in under 30 seconds and pick a buddy to remind you.</p>
            <button type="button" class="btn-add" on:click={openNewTask}>+ Add Your First Task</button>
          </div>
        {:else}
          <div class="task-list">
            {#each $tasksStore as task (task.id)}
              <TaskCard
                {task}
                onToggleReminder={toggleTaskReminder}
                onComplete={completeTask}
                onEdit={openEditTask}
                onDelete={deleteTask}
              />
            {/each}
          </div>
        {/if}
      {/if}
    {:else if activeTab === 'pets'}
      <div class="section-head">
        <div>
          <h2>Choose Your Default Buddy</h2>
          <p>Hover to see them wiggle, tap to set as your desktop friend.</p>
        </div>
        <button type="button" class="btn-secondary" on:click={triggerTestReminder}>
          Test Reminder Bubble
        </button>
      </div>

      <PetPicker selected={$settingsStore.defaultPet} onSelect={handleSelectDefaultPet} />
    {:else}
      <div class="section-head">
        <div>
          <h2>Settings</h2>
          <p>Customize how Pawbabu behaves on your desktop.</p>
        </div>
      </div>

      <div class="settings-card">
        <div class="setting-row">
          <div>
            <div class="setting-title">Your name</div>
            <div class="setting-sub">Your pet will call you by this name in reminders</div>
          </div>
          <input
            type="text"
            class="setting-input"
            placeholder="e.g. Prabhat"
            value={$settingsStore.userName}
            on:input={(e) => patchSettings({ userName: e.currentTarget.value })}
          />
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Show desktop pet</div>
            <div class="setting-sub">Hide your pet from the screen anytime (reminders still notify you)</div>
          </div>
          <Toggle
            checked={$settingsStore.petVisible}
            label="Show desktop pet"
            onChange={(v) => patchSettings({ petVisible: v })}
          />
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Launch at login</div>
            <div class="setting-sub">Start Pawbabu automatically when you sign in</div>
          </div>
          <Toggle
            checked={$settingsStore.autostart}
            label="Launch at login"
            onChange={(v) => patchSettings({ autostart: v })}
          />
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Do Not Disturb</div>
            <div class="setting-sub">Pause all reminder popups and let your pet sleep</div>
          </div>
          <Toggle
            checked={$settingsStore.dnd}
            label="Do Not Disturb"
            onChange={(v) => patchSettings({ dnd: v })}
          />
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Reminder sound</div>
            <div class="setting-sub">Play a soft chime when a reminder pops up</div>
          </div>
          <Toggle
            checked={$settingsStore.sound}
            label="Reminder sound"
            onChange={(v) => patchSettings({ sound: v })}
          />
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Snooze length</div>
            <div class="setting-sub">How long to wait when you click Snooze</div>
          </div>
          <select
            class="setting-select"
            value={$settingsStore.snoozeMinutes}
            on:change={(e) => patchSettings({ snoozeMinutes: Number(e.currentTarget.value) })}
          >
            <option value={5}>5 minutes</option>
            <option value={10}>10 minutes</option>
            <option value={15}>15 minutes</option>
          </select>
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Pet size</div>
            <div class="setting-sub">Adjust how big your desktop buddy appears</div>
          </div>
          <select
            class="setting-select"
            value={$settingsStore.petSize}
            on:change={(e) => patchSettings({ petSize: e.currentTarget.value as PetSize })}
          >
            <option value="small">Small</option>
            <option value="medium">Medium</option>
            <option value="large">Large</option>
          </select>
        </div>
      </div>

      <div class="about-card">
        <strong>Pawbabu v0.1.5 • Made by Readime</strong>
        <span>100% local &amp; private — readime.com</span>
      </div>
    {/if}
  </main>
</div>

<style>
  .manager-shell {
    max-width: 780px;
    margin: 0 auto;
    padding: 22px 24px 40px;
  }

  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
    margin-bottom: 22px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .brand-dot {
    width: 44px;
    height: 44px;
    border-radius: 14px;
    background: var(--rd-surface);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 22px;
    box-shadow: var(--rd-shadow-sm);
  }

  .brand h1 {
    margin: 0;
    font-size: 21px;
    font-weight: 800;
  }

  .brand-title-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .readime-pill {
    font-size: 11px;
    font-weight: 700;
    color: var(--rd-accent);
    background: var(--rd-surface);
    padding: 2px 9px;
    border-radius: 999px;
    box-shadow: var(--rd-shadow-sm);
  }

  .brand p {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: var(--rd-muted);
  }

  .tabs {
    background: var(--rd-surface);
    padding: 4px;
    border-radius: 999px;
    display: inline-flex;
    gap: 4px;
    box-shadow: var(--rd-shadow-sm);
  }

  .tab-btn {
    border: none;
    background: transparent;
    color: var(--rd-muted);
    font-size: 13px;
    font-weight: 700;
    padding: 8px 18px;
    border-radius: 999px;
    cursor: pointer;
    transition: background 0.15s ease, color 0.15s ease;
  }

  .tab-btn.active {
    background: var(--rd-primary);
    color: #ffffff;
  }

  .dnd-banner {
    background: var(--rd-surface);
    border-radius: var(--rd-radius);
    padding: 12px 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 18px;
    font-size: 13.5px;
    font-weight: 700;
    box-shadow: var(--rd-shadow-sm);
  }

  .dnd-banner button {
    border: none;
    background: var(--rd-accent);
    color: #ffffff;
    border-radius: 999px;
    padding: 6px 14px;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .section-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-bottom: 16px;
  }

  .section-head h2 {
    margin: 0;
    font-size: 19px;
    font-weight: 800;
  }

  .section-head p {
    margin: 2px 0 0;
    font-size: 13px;
    color: var(--rd-muted);
  }

  .btn-add {
    border: none;
    border-radius: 999px;
    background: var(--rd-accent);
    color: #ffffff;
    padding: 10px 20px;
    font-size: 13.5px;
    font-weight: 700;
    cursor: pointer;
    box-shadow: var(--rd-shadow-sm);
  }

  .btn-secondary {
    border: none;
    border-radius: 999px;
    background: var(--rd-surface);
    color: var(--rd-primary);
    padding: 9px 16px;
    font-size: 13px;
    font-weight: 700;
    cursor: pointer;
    box-shadow: var(--rd-shadow-sm);
  }

  .task-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .empty-state {
    background: var(--rd-surface);
    border-radius: var(--rd-radius);
    padding: 46px 24px;
    text-align: center;
    box-shadow: var(--rd-shadow-sm);
  }

  .empty-state h3 {
    margin: 0 0 6px;
    font-size: 18px;
  }

  .empty-state p {
    margin: 0 0 18px;
    font-size: 13.5px;
    color: var(--rd-muted);
  }

  .settings-card {
    background: var(--rd-surface);
    border-radius: var(--rd-radius);
    padding: 8px 20px;
    box-shadow: var(--rd-shadow-sm);
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 16px 0;
    border-bottom: 1px solid #eef2ff;
  }

  .setting-row:last-child {
    border-bottom: none;
  }

  .setting-title {
    font-size: 14.5px;
    font-weight: 700;
  }

  .setting-sub {
    font-size: 12.5px;
    color: var(--rd-muted);
    margin-top: 2px;
  }

  .setting-select,
  .setting-input {
    padding: 8px 12px;
    border-radius: 12px;
    border: 1.5px solid #dbeafe;
    background: var(--rd-secondary);
    color: var(--rd-text);
    font-weight: 600;
    font-size: 13px;
  }

  .setting-input {
    width: 170px;
  }

  .about-card {
    margin-top: 16px;
    background: var(--rd-surface);
    border-radius: var(--rd-radius);
    padding: 16px 20px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px;
    font-size: 13px;
    color: var(--rd-muted);
    box-shadow: var(--rd-shadow-sm);
  }

  .about-card strong {
    color: var(--rd-text);
  }
</style>
