<script lang="ts">
  import type { PetId, PetState } from '../types'
  import { PET_REGISTRY } from '../pets/registry'
  import PetAvatar from '../pets/PetAvatar.svelte'

  export let selected: PetId = 'cat'
  export let compact = false
  export let onSelect: (id: PetId) => void = () => {}

  let hovered: PetId | null = null

  function getState(id: PetId): PetState {
    if (hovered === id) return 'happy'
    if (selected === id) return 'idle'
    return 'idle'
  }
</script>

<div class="pet-grid" class:is-compact={compact}>
  {#each PET_REGISTRY as pet}
    <button
      type="button"
      class="pet-card"
      class:is-selected={selected === pet.id}
      on:click={() => onSelect(pet.id)}
      on:mouseenter={() => (hovered = pet.id)}
      on:mouseleave={() => (hovered = null)}
    >
      <div class="pet-preview">
        <PetAvatar pet={pet.id} state={getState(pet.id)} size={compact ? 58 : 84} />
      </div>
      <div class="pet-name">{pet.name}</div>
      {#if !compact}
        <div class="pet-tagline">{pet.tagline}</div>
      {/if}
      {#if selected === pet.id}
        <span class="pet-badge">Selected</span>
      {/if}
    </button>
  {/each}
</div>

<style>
  .pet-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px;
  }

  .pet-grid.is-compact {
    gap: 10px;
  }

  .pet-card {
    background: var(--rd-surface);
    border: 2px solid transparent;
    border-radius: var(--rd-radius);
    padding: 14px 10px;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    cursor: pointer;
    box-shadow: var(--rd-shadow-sm);
    position: relative;
    transition: transform 0.16s ease, box-shadow 0.16s ease, border-color 0.16s ease;
  }

  .pet-grid.is-compact .pet-card {
    padding: 10px 8px;
    border-radius: 16px;
  }

  .pet-card:hover {
    transform: translateY(-2px);
    box-shadow: var(--rd-shadow-md);
  }

  .pet-card.is-selected {
    border-color: var(--rd-accent);
    background: var(--rd-secondary);
  }

  .pet-preview {
    margin-bottom: 6px;
  }

  .pet-name {
    font-size: 13.5px;
    font-weight: 700;
    color: var(--rd-text);
  }

  .pet-grid.is-compact .pet-name {
    font-size: 12px;
  }

  .pet-tagline {
    font-size: 12px;
    color: var(--rd-muted);
    margin-top: 2px;
  }

  .pet-badge {
    margin-top: 8px;
    font-size: 11px;
    font-weight: 700;
    color: #ffffff;
    background: var(--rd-accent);
    padding: 3px 10px;
    border-radius: 999px;
  }
</style>
