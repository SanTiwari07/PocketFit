import { useState } from 'react'
import { reason } from './api'
import { loadPhoto } from './images'
import type { Photo } from './images'
import { Notice } from './ui'

// Fictional adults made with an image model, so nobody has to share their own photo.
const people = [
  ['mira', 'Mira'],
  ['luca', 'Luca'],
  ['nia', 'Nia'],
  ['samir', 'Samir'],
  ['june', 'June'],
  ['hana', 'Hana'],
  ['rowan', 'Rowan'],
  ['eli', 'Eli'],
  ['alex', 'Alex'],
] as const

export function SamplePeople({ onPhoto }: { onPhoto: (photo: Photo) => void }) {
  const [loading, setLoading] = useState('')
  const [error, setError] = useState('')
  async function choose(id: string) {
    setLoading(id)
    setError('')
    try {
      const response = await fetch(`/people/${id}.jpg`)
      if (!response.ok) throw new Error('Missing sample photo')
      onPhoto(await loadPhoto(await response.blob()))
    } catch (e) {
      setError(reason(e))
    } finally {
      setLoading('')
    }
  }
  return (
    <>
      <div className="sample-people" role="group" aria-label="AI-generated sample people">
        {people.map(([id, name]) => (
          <button
            key={id}
            type="button"
            disabled={!!loading}
            aria-busy={loading === id}
            onClick={() => void choose(id)}
          >
            <img src={`/people/${id}-small.webp`} alt="" width="240" height="360" />
            {name}
          </button>
        ))}
      </div>
      <small>These people are AI-generated. Pick one, or use your own AI-generated photo.</small>
      {error && <Notice tone="error">{error}</Notice>}
    </>
  )
}
