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
  aria-label="Chiku the Mouse"
>
  <g class="pet-tail">
    <path d="M86 88 C104 92, 110 72, 100 62" stroke="#60a5fa" stroke-width="4" stroke-linecap="round" />
  </g>
  <g class="pet-body">
    <g class="pet-ears">
      <circle cx="34" cy="30" r="14" fill="#dbeafe" stroke="#000030" stroke-width="2.5" />
      <circle cx="34" cy="30" r="8" fill="#fbcfe8" />
      <circle cx="86" cy="30" r="14" fill="#dbeafe" stroke="#000030" stroke-width="2.5" />
      <circle cx="86" cy="30" r="8" fill="#fbcfe8" />
    </g>
    <ellipse cx="60" cy="84" rx="25" ry="20" fill="#f4f8ff" stroke="#000030" stroke-width="2.5" />
    <ellipse cx="60" cy="52" rx="26" ry="24" fill="#f4f8ff" stroke="#000030" stroke-width="2.5" />
    <line x1="28" y1="54" x2="40" y2="56" stroke="#3a3a6a" stroke-width="1.6" stroke-linecap="round" />
    <line x1="27" y1="60" x2="40" y2="60" stroke="#3a3a6a" stroke-width="1.6" stroke-linecap="round" />
    <line x1="92" y1="54" x2="80" y2="56" stroke="#3a3a6a" stroke-width="1.6" stroke-linecap="round" />
    <line x1="93" y1="60" x2="80" y2="60" stroke="#3a3a6a" stroke-width="1.6" stroke-linecap="round" />
    <g class="pet-eyes">
      {#if state === 'sleep'}
        <path d="M43 48 Q48 52 53 48" stroke="#000030" stroke-width="2.4" stroke-linecap="round" />
        <path d="M67 48 Q72 52 77 48" stroke="#000030" stroke-width="2.4" stroke-linecap="round" />
      {:else}
        <circle cx="48" cy="48" r={state === 'alert' ? 5 : 4} fill="#000030" />
        <circle cx="72" cy="48" r={state === 'alert' ? 5 : 4} fill="#000030" />
        <circle cx="49.5" cy="46.5" r="1.4" fill="#ffffff" />
        <circle cx="73.5" cy="46.5" r="1.4" fill="#ffffff" />
      {/if}
    </g>
    <g class="pet-mouth">
      <circle cx="60" cy="56" r="3.6" fill="#2563eb" />
      <path d="M55 62 Q60 66 65 62" stroke="#000030" stroke-width="2" stroke-linecap="round" fill="none" />
    </g>
    <ellipse cx="48" cy="102" rx="6.5" ry="4" fill="#bfdbfe" stroke="#000030" stroke-width="2" />
    <ellipse cx="72" cy="102" rx="6.5" ry="4" fill="#bfdbfe" stroke="#000030" stroke-width="2" />
  </g>
  <text class="pet-zzz" x="88" y="22">zZ</text>
</svg>
