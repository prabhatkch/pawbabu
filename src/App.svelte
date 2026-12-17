<script lang="ts">
  import PetWindow from './routes/PetWindow.svelte'
  import ManagerWindow from './routes/ManagerWindow.svelte'

  const params = new URLSearchParams(typeof window !== 'undefined' ? window.location.search : '')
  const windowMode = params.get('window') === 'pet' ? 'pet' : 'manager'
</script>

{#if windowMode === 'pet'}
  <PetWindow />
{:else}
  <ManagerWindow />
{/if}
