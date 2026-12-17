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
  aria-label="Mriga the Deer"
>
  <g class="pet-tail">
    <ellipse cx="89" cy="84" rx="6" ry="4.5" fill="#ffffff" stroke="#000030" stroke-width="2" />
  </g>
  <g class="pet-body">
    <g class="pet-ears">
      <path d="M44 26 L40 12 M42 18 L34 15" stroke="#3a3a6a" stroke-width="3" stroke-linecap="round" />
      <path d="M76 26 L80 12 M78 18 L86 15" stroke="#3a3a6a" stroke-width="3" stroke-linecap="round" />
      <ellipse cx="32" cy="40" rx="10" ry="6" transform="rotate(-25 32 40)" fill="#bfdbfe" stroke="#000030" stroke-width="2.2" />
      <ellipse cx="88" cy="40" rx="10" ry="6" transform="rotate(25 88 40)" fill="#bfdbfe" stroke="#000030" stroke-width="2.2" />
    </g>
    <ellipse cx="60" cy="84" rx="26" ry="21" fill="#dbeafe" stroke="#000030" stroke-width="2.5" />
    <circle cx="50" cy="80" r="2.5" fill="#ffffff" />
    <circle cx="68" cy="78" r="2.5" fill="#ffffff" />
    <circle cx="60" cy="88" r="2" fill="#ffffff" />
    <circle cx="60" cy="52" r="26" fill="#dbeafe" stroke="#000030" stroke-width="2.5" />
    <ellipse cx="60" cy="60" rx="13" ry="9.5" fill="#f4f8ff" />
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
      <ellipse cx="60" cy="56" rx="4" ry="2.8" fill="#2563eb" />
      <path d="M55 61 Q60 65 65 61" stroke="#000030" stroke-width="2" stroke-linecap="round" fill="none" />
    </g>
    <ellipse cx="48" cy="102" rx="6.5" ry="4" fill="#3a3a6a" />
    <ellipse cx="72" cy="102" rx="6.5" ry="4" fill="#3a3a6a" />
  </g>
  <text class="pet-zzz" x="88" y="24">zZ</text>
</svg>
