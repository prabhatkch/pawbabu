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
  aria-label="Momo the Cat"
>
  <g class="pet-tail">
    <path d="M88 86 C104 82, 108 62, 98 54" stroke="#3a3a6a" stroke-width="8" stroke-linecap="round" />
  </g>
  <g class="pet-body">
    <ellipse cx="60" cy="84" rx="28" ry="22" fill="#f4f8ff" stroke="#000030" stroke-width="2.5" />
    <ellipse cx="60" cy="87" rx="15" ry="12" fill="#E0EDFF" />
    <g class="pet-ears">
      <path d="M34 42 L28 18 L50 30 Z" fill="#f4f8ff" stroke="#000030" stroke-width="2.5" stroke-linejoin="round" />
      <path d="M35 37 L32 24 L45 31 Z" fill="#fbcfe8" />
      <path d="M86 42 L92 18 L70 30 Z" fill="#f4f8ff" stroke="#000030" stroke-width="2.5" stroke-linejoin="round" />
      <path d="M85 37 L88 24 L75 31 Z" fill="#fbcfe8" />
    </g>
    <circle cx="60" cy="52" r="27" fill="#f4f8ff" stroke="#000030" stroke-width="2.5" />
    <path d="M55 27 L60 35 L65 27" stroke="#60a5fa" stroke-width="3" stroke-linecap="round" />
    <ellipse cx="42" cy="58" rx="4.5" ry="2.8" fill="#fbcfe8" />
    <ellipse cx="78" cy="58" rx="4.5" ry="2.8" fill="#fbcfe8" />
    <g class="pet-eyes">
      {#if state === 'sleep'}
        <path d="M42 50 Q47 54 52 50" stroke="#000030" stroke-width="2.5" stroke-linecap="round" />
        <path d="M68 50 Q73 54 78 50" stroke="#000030" stroke-width="2.5" stroke-linecap="round" />
      {:else if state === 'happy' || state === 'celebrate'}
        <path d="M42 51 Q47 45 52 51" stroke="#000030" stroke-width="2.6" stroke-linecap="round" />
        <path d="M68 51 Q73 45 78 51" stroke="#000030" stroke-width="2.6" stroke-linecap="round" />
      {:else}
        <circle cx="47" cy="49" r={state === 'alert' ? 5.2 : 4.2} fill="#000030" />
        <circle cx="73" cy="49" r={state === 'alert' ? 5.2 : 4.2} fill="#000030" />
        <circle cx="48.5" cy="47.5" r="1.5" fill="#ffffff" />
        <circle cx="74.5" cy="47.5" r="1.5" fill="#ffffff" />
      {/if}
    </g>
    <g class="pet-mouth">
      <polygon points="57,55 63,55 60,59" fill="#2563eb" />
      <path d="M54 61 Q57 65 60 60 Q63 65 66 61" stroke="#000030" stroke-width="2.2" stroke-linecap="round" fill="none" />
    </g>
    <ellipse cx="48" cy="102" rx="7" ry="4.5" fill="#bfdbfe" stroke="#000030" stroke-width="2" />
    <ellipse cx="72" cy="102" rx="7" ry="4.5" fill="#bfdbfe" stroke="#000030" stroke-width="2" />
  </g>
  <text class="pet-zzz" x="86" y="28">zZ</text>
</svg>
