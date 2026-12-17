<script lang="ts">
  export let checked = false
  export let label = ''
  export let onChange: (next: boolean) => void = () => {}

  function toggle() {
    onChange(!checked)
  }
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="paw-toggle"
  class:is-on={checked}
  on:click={toggle}
>
  <span class="paw-toggle-knob"></span>
</button>

<style>
  .paw-toggle {
    width: 46px;
    height: 26px;
    border-radius: 999px;
    border: none;
    background: #cbd5e1;
    padding: 3px;
    cursor: pointer;
    position: relative;
    transition: background 0.2s ease;
    flex-shrink: 0;
  }

  .paw-toggle.is-on {
    background: var(--rd-accent);
  }

  .paw-toggle-knob {
    display: block;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #ffffff;
    box-shadow: 0 1px 4px rgba(0, 0, 48, 0.2);
    transition: transform 0.2s ease;
  }

  .paw-toggle.is-on .paw-toggle-knob {
    transform: translateX(20px);
  }
</style>
