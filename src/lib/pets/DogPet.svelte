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
  aria-label="Babu the Pup"
>
  <g class="pet-tail">
    <path d="M87 82 C102 74, 105 58, 96 52" stroke="#2563eb" stroke-width="8" stroke-linecap="round" />
  </g>
  <g class="pet-body">
    <ellipse cx="60" cy="84" rx="28" ry="22" fill="#E0EDFF" stroke="#000030" stroke-width="2.5" />
    <path d="M40 72 Q60 78 80 72" stroke="#2563eb" stroke-width="5" stroke-linecap="round" />
    <circle cx="60" cy="76" r="4" fill="#60a5fa" stroke="#000030" stroke-width="1.8" />
    <g class="pet-ears">
      <ellipse cx="32" cy="52" rx="9" ry="18" transform="rotate(14 32 52)" fill="#3a3a6a" stroke="#000030" stroke-width="2.5" />
      <ellipse cx="88" cy="52" rx="9" ry="18" transform="rotate(-14 88 52)" fill="#3a3a6a" stroke="#000030" stroke-width="2.5" />
    </g>
    <circle cx="60" cy="50" r="27" fill="#f4f8ff" stroke="#000030" stroke-width="2.5" />
    <ellipse cx="60" cy="58" rx="13" ry="10" fill="#E0EDFF" />
    <ellipse cx="42" cy="56" rx="4" ry="2.5" fill="#fbcfe8" />
    <ellipse cx="78" cy="56" rx="4" ry="2.5" fill="#fbcfe8" />
    <g class="pet-eyes">
      {#if state === 'sleep'}
        <path d="M43 47 Q48 51 53 47" stroke="#000030" stroke-width="2.5" stroke-linecap="round" />
        <path d="M67 47 Q72 51 77 47" stroke="#000030" stroke-width="2.5" stroke-linecap="round" />
      {:else if state === 'happy' || state === 'celebrate'}
        <path d="M43 48 Q48 42 53 48" stroke="#000030" stroke-width="2.6" stroke-linecap="round" />
        <path d="M67 48 Q72 42 77 48" stroke="#000030" stroke-width="2.6" stroke-linecap="round" />
      {:else}
        <circle cx="48" cy="46" r={state === 'alert' ? 5.2 : 4.2} fill="#000030" />
        <circle cx="72" cy="46" r={state === 'alert' ? 5.2 : 4.2} fill="#000030" />
        <circle cx="49.5" cy="44.5" r="1.5" fill="#ffffff" />
        <circle cx="73.5" cy="44.5" r="1.5" fill="#ffffff" />
      {/if}
    </g>
    <g class="pet-mouth">
      <ellipse cx="60" cy="54" rx="4.5" ry="3.2" fill="#000030" />
      <path d="M54 60 Q60 66 66 60" stroke="#000030" stroke-width="2.2" stroke-linecap="round" fill="none" />
      {#if state === 'happy' || state === 'alert' || state === 'celebrate'}
        <path d="M58 63 Q60 69 62 63" fill="#fbcfe8" stroke="#000030" stroke-width="1.5" />
      {/if}
    </g>
    <ellipse cx="48" cy="102" rx="7.5" ry="4.5" fill="#f4f8ff" stroke="#000030" stroke-width="2" />
    <ellipse cx="72" cy="102" rx="7.5" ry="4.5" fill="#f4f8ff" stroke="#000030" stroke-width="2" />
  </g>
  <text class="pet-zzz" x="88" y="26">zZ</text>
</svg>
