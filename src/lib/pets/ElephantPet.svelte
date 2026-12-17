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
  aria-label="Hatti the Elephant"
>
  <g class="pet-tail">
    <path d="M88 86 Q98 84 99 74" stroke="#60a5fa" stroke-width="4" stroke-linecap="round" />
  </g>
  <g class="pet-body">
    <g class="pet-ears">
      <ellipse cx="26" cy="52" rx="16" ry="22" fill="#93c5fd" stroke="#000030" stroke-width="2.5" />
      <ellipse cx="27" cy="53" rx="10" ry="15" fill="#dbeafe" />
      <ellipse cx="94" cy="52" rx="16" ry="22" fill="#93c5fd" stroke="#000030" stroke-width="2.5" />
      <ellipse cx="93" cy="53" rx="10" ry="15" fill="#dbeafe" />
    </g>
    <ellipse cx="60" cy="84" rx="28" ry="22" fill="#bfdbfe" stroke="#000030" stroke-width="2.5" />
    <circle cx="60" cy="50" r="27" fill="#bfdbfe" stroke="#000030" stroke-width="2.5" />
    <ellipse cx="42" cy="55" rx="4.5" ry="2.8" fill="#fbcfe8" />
    <ellipse cx="78" cy="55" rx="4.5" ry="2.8" fill="#fbcfe8" />
    <g class="pet-eyes">
      {#if state === 'sleep'}
        <path d="M43 45 Q48 49 53 45" stroke="#000030" stroke-width="2.5" stroke-linecap="round" />
        <path d="M67 45 Q72 49 77 45" stroke="#000030" stroke-width="2.5" stroke-linecap="round" />
      {:else if state === 'happy' || state === 'celebrate'}
        <path d="M43 46 Q48 40 53 46" stroke="#000030" stroke-width="2.6" stroke-linecap="round" />
        <path d="M67 46 Q72 40 77 46" stroke="#000030" stroke-width="2.6" stroke-linecap="round" />
      {:else}
        <circle cx="48" cy="44" r={state === 'alert' ? 5 : 4} fill="#000030" />
        <circle cx="72" cy="44" r={state === 'alert' ? 5 : 4} fill="#000030" />
        <circle cx="49.5" cy="42.5" r="1.4" fill="#ffffff" />
        <circle cx="73.5" cy="42.5" r="1.4" fill="#ffffff" />
      {/if}
    </g>
    <g class="pet-mouth">
      <path d="M55 53 Q54 70 67 68 Q71 67 70 62" stroke="#000030" stroke-width="7.5" stroke-linecap="round" fill="none" />
      <path d="M55 53 Q54 70 67 68 Q71 67 70 62" stroke="#93c5fd" stroke-width="3.5" stroke-linecap="round" fill="none" />
    </g>
    <ellipse cx="47" cy="102" rx="8" ry="4.5" fill="#93c5fd" stroke="#000030" stroke-width="2" />
    <ellipse cx="73" cy="102" rx="8" ry="4.5" fill="#93c5fd" stroke="#000030" stroke-width="2" />
  </g>
  <text class="pet-zzz" x="86" y="24">zZ</text>
</svg>
