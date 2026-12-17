<script lang="ts">
  import type { PetState } from '../types'
  export let state: PetState = 'idle'
  export let size = 120
</script>

<svg
  class={`pet-svg state-${state}`}
  width={size}
  height={size}
  viewBox="0 0 120 120"
  fill="none"
  xmlns="http://www.w3.org/2000/svg"
  aria-label="Poko the Panda"
>
  <g class="pet-tail">
    <circle cx="88" cy="88" r="6" fill="#000030" />
  </g>
  <g class="pet-body">
    <g class="pet-ears">
      <circle cx="35" cy="29" r="10" fill="#000030" />
      <circle cx="85" cy="29" r="10" fill="#000030" />
    </g>
    <ellipse cx="60" cy="84" rx="28" ry="22" fill="#ffffff" stroke="#000030" stroke-width="2.5" />
    <path d="M35 76 Q60 85 85 76" stroke="#000030" stroke-width="8" stroke-linecap="round" />
    <circle cx="60" cy="50" r="27" fill="#ffffff" stroke="#000030" stroke-width="2.5" />
    <ellipse cx="47" cy="48" rx="8" ry="9.5" transform="rotate(-14 47 48)" fill="#000030" />
    <ellipse cx="73" cy="48" rx="8" ry="9.5" transform="rotate(14 73 48)" fill="#000030" />
    <ellipse cx="41" cy="58" rx="4.5" ry="2.6" fill="#fbcfe8" />
    <ellipse cx="79" cy="58" rx="4.5" ry="2.6" fill="#fbcfe8" />
    <g class="pet-eyes">
      {#if state === 'sleep'}
        <path d="M43 48 Q47 51 51 48" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round" />
        <path d="M69 48 Q73 51 77 48" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round" />
      {:else}
        <circle cx="47" cy="48" r={state === 'alert' ? 3.5 : 2.8} fill="#ffffff" />
        <circle cx="73" cy="48" r={state === 'alert' ? 3.5 : 2.8} fill="#ffffff" />
      {/if}
    </g>
    <g class="pet-mouth">
      <ellipse cx="60" cy="55" rx="4" ry="2.6" fill="#000030" />
      <path d="M55 60 Q60 64 65 60" stroke="#000030" stroke-width="2.2" stroke-linecap="round" fill="none" />
    </g>
    <ellipse cx="47" cy="102" rx="8" ry="4.5" fill="#000030" />
    <ellipse cx="73" cy="102" rx="8" ry="4.5" fill="#000030" />
  </g>
  <text class="pet-zzz" x="88" y="24">zZ</text>
</svg>
