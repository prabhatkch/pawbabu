import type { PetId, PetMeta } from '../types'

/**
 * Self-contained pet registry.
 * Future bonus pet packs can register additional entries without changing app logic.
 */
export const PET_REGISTRY: PetMeta[] = [
  {
    id: 'cat',
    name: 'Momo the Cat',
    tagline: 'Cozy & watchful',
    accent: '#2563eb',
    badgeBg: '#E0EDFF'
  },
  {
    id: 'dog',
    name: 'Babu the Pup',
    tagline: 'Loyal & cheerful',
    accent: '#3a3a6a',
    badgeBg: '#f4f8ff'
  },
  {
    id: 'elephant',
    name: 'Hatti the Elephant',
    tagline: 'Never forgets a task',
    accent: '#2563eb',
    badgeBg: '#dbeafe'
  },
  {
    id: 'panda',
    name: 'Poko the Panda',
    tagline: 'Calm & focused',
    accent: '#000030',
    badgeBg: '#E0EDFF'
  },
  {
    id: 'mouse',
    name: 'Chiku the Mouse',
    tagline: 'Quick & nimble',
    accent: '#60a5fa',
    badgeBg: '#eff6ff'
  },
  {
    id: 'deer',
    name: 'Mriga the Deer',
    tagline: 'Gentle & serene',
    accent: '#1d4ed8',
    badgeBg: '#dbeafe'
  }
]

export function getPetMeta(id: PetId): PetMeta {
  return PET_REGISTRY.find((p) => p.id === id) ?? PET_REGISTRY[0]
}
