import { useState } from 'react'
import { useApp } from './app-context'
import { generatedGarments, realGarments } from './garments'
import type { TryOnGarment } from './garments'
import type { Job } from './model'
import { TryOn } from './tryon'
import { Back } from './ui'

interface PickerProps {
  current?: string
  disabled?: boolean
  choose: (garment: TryOnGarment) => void
}

function Garments({
  list,
  current,
  disabled = false,
  choose,
}: PickerProps & { list: TryOnGarment[] }) {
  return (
    <div className="garment-picker">
      {list.map((garment) => (
        <button
          key={garment.id}
          type="button"
          aria-pressed={current ? garment.id === current : undefined}
          disabled={disabled}
          onClick={() => choose(garment)}
        >
          <img src={`/garments/${garment.id}-small.webp`} alt="" width="420" height="420" />
          <span>{garment.name}</span>
        </button>
      ))}
    </div>
  )
}

export function GarmentPicker(props: PickerProps) {
  return (
    <>
      <h3 className="garment-group">Real clothes</h3>
      <Garments list={realGarments} {...props} />
      <h3 className="garment-group">AI-generated samples</h3>
      <Garments list={generatedGarments} {...props} />
    </>
  )
}

export function Look({ garment }: { garment: TryOnGarment }) {
  const { go } = useApp()
  // Finished previews stay available while switching between garments on this page.
  const [jobs, setJobs] = useState<Partial<Record<string, Job | null>>>({})
  const [busy, setBusy] = useState(false)
  return (
    <div className="content narrow">
      <Back onClick={() => go('home')}>Home</Back>
      <div className="page-heading">
        <div>
          <h1>Try on clothes</h1>
          <p>Choose a garment, then see the style on a photo.</p>
        </div>
      </div>
      <GarmentPicker
        current={garment.id}
        disabled={busy}
        choose={(next) => go(`look/${next.id}`, true)}
      />
      <div className="look">
        <figure>
          <img src={`/garments/${garment.id}.jpg`} alt={garment.alt} />
          <figcaption>
            <b>{garment.name}</b>
            {garment.photo ? (
              <small>
                Real garment. Photo by {garment.photo.credit} on{' '}
                <a href={garment.photo.source} target="_blank" rel="noreferrer">
                  Unsplash
                </a>
                . Background and labels removed.
              </small>
            ) : garment.own ? (
              <small>
                Our own garment, photographed on a phone. Background and labels removed.
              </small>
            ) : (
              <small>AI-generated sample. This is not a real product.</small>
            )}
          </figcaption>
        </figure>
        <TryOn
          key={garment.id}
          standalone
          category={garment.category}
          cutout={`/garments/${garment.id}.jpg`}
          name={garment.name}
          job={jobs[garment.id] ?? null}
          change={(job) => setJobs((all) => ({ ...all, [garment.id]: job }))}
          onBusy={setBusy}
        />
      </div>
    </div>
  )
}
