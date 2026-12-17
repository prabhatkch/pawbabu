<script lang="ts">
  export let title = ''
  export let snoozeMinutes = 5
  export let onDone: () => void = () => {}
  export let onSnooze: () => void = () => {}
  export let onDismiss: () => void = () => {}
</script>

<div class="bubble" role="alertdialog" aria-label="Task reminder">
  <div class="bubble-title">{title}</div>
  <div class="bubble-actions">
    <button type="button" class="btn-done" on:click={onDone}>Done</button>
    <button type="button" class="btn-snooze" on:click={onSnooze}>Snooze {snoozeMinutes}m</button>
    <button type="button" class="btn-dismiss" on:click={onDismiss} aria-label="Dismiss reminder">✕</button>
  </div>
  <div class="bubble-tail"></div>
</div>

<style>
  .bubble {
    background: var(--rd-surface);
    color: var(--rd-text);
    border-radius: 18px;
    padding: 10px 12px;
    box-shadow: var(--rd-shadow-md);
    position: relative;
    width: 214px;
    text-align: center;
    animation: bubble-pop 0.25s cubic-bezier(0.22, 1, 0.36, 1);
  }

  @keyframes bubble-pop {
    from {
      opacity: 0;
      transform: translateY(6px) scale(0.94);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .bubble-title {
    font-size: 13px;
    font-weight: 700;
    line-height: 1.35;
    margin-bottom: 8px;
    word-break: break-word;
  }

  .bubble-actions {
    display: flex;
    gap: 5px;
    justify-content: center;
    align-items: center;
  }

  .bubble-actions button {
    border: none;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 700;
    padding: 5px 9px;
    cursor: pointer;
    transition: transform 0.12s ease, opacity 0.12s ease;
  }

  .bubble-actions button:hover {
    transform: translateY(-1px);
  }

  .btn-done {
    background: var(--rd-success);
    color: #ffffff;
  }

  .btn-snooze {
    background: var(--rd-bg);
    color: var(--rd-primary);
  }

  .btn-dismiss {
    background: var(--rd-secondary);
    color: var(--rd-muted);
    padding: 5px 7px;
  }

  .bubble-tail {
    position: absolute;
    bottom: -6px;
    left: 50%;
    transform: translateX(-50%) rotate(45deg);
    width: 12px;
    height: 12px;
    background: var(--rd-surface);
  }
</style>
