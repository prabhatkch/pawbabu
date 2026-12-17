<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import type { PetId, PetState, ReminderPayload } from '../lib/types'
  import { isTauriEnv, subscribeEvents } from '../lib/stores/bridge'
  import { completeTask, dismissReminder, refreshAppData, snoozeTask, tasksStore } from '../lib/stores/tasks'
  import { openManagerWindow, settingsStore, updateSettings } from '../lib/stores/settings'
  import { playReminderChime } from '../lib/sound'
  import PetAvatar from '../lib/pets/PetAvatar.svelte'
  import Bubble from '../lib/components/Bubble.svelte'

  let activeReminder: ReminderPayload | null = null
  let petState: PetState = 'idle'
  let sleepTimer: ReturnType<typeof setTimeout> | null = null
  let celebrateTimer: ReturnType<typeof setTimeout> | null = null
  let unsub: (() => void) | null = null

  $: petSizePx =
    $settingsStore.petSize === 'small' ? 96 : $settingsStore.petSize === 'large' ? 152 : 124

  $: currentPet = (activeReminder?.pet ?? $settingsStore.defaultPet) as PetId

  $: if ($settingsStore.dnd && !activeReminder && petState !== 'celebrate') {
    petState = 'sleep'
  } else if (!$settingsStore.dnd && petState === 'sleep' && !activeReminder) {
    petState = 'idle'
  }

  function resetSleepTimer() {
    if (sleepTimer) clearTimeout(sleepTimer)
    if (!activeReminder && !$settingsStore.dnd && petState !== 'celebrate') {
      petState = 'idle'
    }
    sleepTimer = setTimeout(() => {
      if (!activeReminder && petState !== 'celebrate') {
        petState = 'sleep'
      }
    }, 45_000)
  }

  async function startDrag() {
    resetSleepTimer()
    if (!isTauriEnv()) return
    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window')
      await getCurrentWindow().startDragging()
    } catch {
      // Ignore drag errors
    }
  }

  function formatBubbleTitle(rawTitle: string): string {
    const name = ($settingsStore.userName || '').trim()
    if (!name) return rawTitle
    return `Hey ${name}! ${rawTitle}`
  }

  function handleReminder(payload: ReminderPayload) {
    activeReminder = {
      ...payload,
      title: formatBubbleTitle(payload.title)
    }
    petState = 'alert'
    playReminderChime($settingsStore.sound)
  }

  async function handleDone() {
    if (!activeReminder) return
    const id = activeReminder.taskId
    activeReminder = null
    petState = 'celebrate'
    if (id !== 'preview') {
      await completeTask(id)
    }
    if (celebrateTimer) clearTimeout(celebrateTimer)
    celebrateTimer = setTimeout(() => {
      petState = $settingsStore.dnd ? 'sleep' : 'idle'
      resetSleepTimer()
    }, 2200)
  }

  async function handleSnooze() {
    if (!activeReminder) return
    const id = activeReminder.taskId
    activeReminder = null
    petState = $settingsStore.dnd ? 'sleep' : 'idle'
    if (id !== 'preview') {
      await snoozeTask(id, $settingsStore.snoozeMinutes)
    }
    resetSleepTimer()
  }

  async function handleDismiss() {
    if (!activeReminder) return
    const id = activeReminder.taskId
    activeReminder = null
    petState = $settingsStore.dnd ? 'sleep' : 'idle'
    if (id !== 'preview') {
      await dismissReminder(id)
    }
    resetSleepTimer()
  }

  async function handleHidePet(e: MouseEvent) {
    e.stopPropagation()
    await updateSettings({ ...$settingsStore, petVisible: false })
  }

  onMount(async () => {
    document.body.classList.add('is-pet-window')
    await refreshAppData()
    unsub = await subscribeEvents(
      (data) => {
        tasksStore.set(data.tasks)
        settingsStore.set(data.settings)
      },
      (payload) => handleReminder(payload)
    )
    resetSleepTimer()
  })

  onDestroy(() => {
    if (unsub) unsub()
    if (sleepTimer) clearTimeout(sleepTimer)
    if (celebrateTimer) clearTimeout(celebrateTimer)
  })
</script>

<main class="pet-stage">
  <div class="bubble-slot">
    {#if activeReminder}
      <Bubble
        title={activeReminder.title}
        snoozeMinutes={$settingsStore.snoozeMinutes}
        onDone={handleDone}
        onSnooze={handleSnooze}
        onDismiss={handleDismiss}
      />
    {/if}
  </div>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="pet-hitbox"
    on:mousedown={startDrag}
    on:dblclick={() => openManagerWindow()}
    on:mouseenter={() => {
      if (!activeReminder && petState !== 'celebrate') petState = 'happy'
    }}
    on:mouseleave={() => {
      if (!activeReminder && petState !== 'celebrate') {
        petState = $settingsStore.dnd ? 'sleep' : 'idle'
      }
    }}
    title="Drag to move • Double-click to open Pawbabu"
  >
    <button
      type="button"
      class="pet-hide-btn"
      title="Hide pet from screen (re-enable anytime from tray or Settings)"
      aria-label="Hide pet from screen"
      on:mousedown|stopPropagation
      on:click={handleHidePet}
    >
      ✕
    </button>
    <PetAvatar pet={currentPet} state={petState} size={petSizePx} />
  </div>
</main>

<style>
  .pet-stage {
    width: 100vw;
    height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    padding-bottom: 10px;
    background: transparent;
  }

  .bubble-slot {
    min-height: 82px;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    margin-bottom: 4px;
  }

  .pet-hitbox {
    position: relative;
    cursor: grab;
    display: flex;
    align-items: center;
    justify-content: center;
    filter: drop-shadow(0 8px 14px rgba(0, 0, 48, 0.14));
  }

  .pet-hide-btn {
    position: absolute;
    top: -4px;
    right: -4px;
    width: 22px;
    height: 22px;
    border-radius: 999px;
    border: none;
    background: rgba(0, 0, 48, 0.72);
    color: #ffffff;
    font-size: 11px;
    font-weight: 700;
    cursor: pointer;
    opacity: 0;
    transition: opacity 0.16s ease, transform 0.16s ease;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .pet-hitbox:hover .pet-hide-btn {
    opacity: 1;
  }

  .pet-hide-btn:hover {
    transform: scale(1.1);
    background: #ef4444;
  }

  .pet-hitbox:active {
    cursor: grabbing;
  }
</style>
