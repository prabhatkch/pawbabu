let audioCtx: AudioContext | null = null

/**
 * Plays a soft, friendly two-note chime using the Web Audio API.
 * Works 100% offline with zero bundled audio files.
 */
export function playReminderChime(enabled: boolean): void {
  if (!enabled || typeof window === 'undefined') return
  try {
    const AudioContextCtor = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext
    if (!AudioContextCtor) return
    if (!audioCtx) audioCtx = new AudioContextCtor()
    if (audioCtx.state === 'suspended') {
      void audioCtx.resume()
    }

    const now = audioCtx.currentTime
    const notes = [587.33, 880] // D5 -> A5 gentle interval

    notes.forEach((freq, idx) => {
      if (!audioCtx) return
      const osc = audioCtx.createOscillator()
      const gain = audioCtx.createGain()
      const start = now + idx * 0.14

      osc.type = 'sine'
      osc.frequency.setValueAtTime(freq, start)

      gain.gain.setValueAtTime(0.0001, start)
      gain.gain.exponentialRampToValueAtTime(0.08, start + 0.03)
      gain.gain.exponentialRampToValueAtTime(0.0001, start + 0.35)

      osc.connect(gain)
      gain.connect(audioCtx.destination)

      osc.start(start)
      osc.stop(start + 0.38)
    })
  } catch {
    // Ignore audio errors if blocked by OS policy
  }
}
