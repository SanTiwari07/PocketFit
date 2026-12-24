import {
  ArrowRight,
  ChevronLeft,
  ChevronRight,
  MoveHorizontal,
  ScanLine,
  Shirt,
  Play,
  Ruler,
  Bookmark,
  LockKeyhole,
  ArrowUpRight,
} from 'lucide-react'
import { useState } from 'react'
import { useApp } from './app-context'
import { distance, samples, verdicts } from './model'
import { GarmentPicker } from './look'
import type { SampleId, SavedItem } from './model'

export function GarmentThumb({ item }: { item: SavedItem }) {
  const photo = item.thumbnail ?? (item.sample ? `/samples/${item.sample}.webp` : null)
  return photo ? (
    <img src={photo} className="thumb" alt="" />
  ) : (
    <span className="thumb">
      <Shirt />
    </span>
  )
}
export function Recent({ item }: { item: SavedItem }) {
  const { go } = useApp()
  return (
    <button className="recent" onClick={() => go(`item/${item.id}`)}>
      <GarmentThumb item={item} />
      <span>
        <b>{item.name}</b>
        <small>
          {item.sample ? 'Sample · ' : ''}
          {verdicts[item.fit.verdict]}
        </small>
      </span>
      <ChevronRight />
    </button>
  )
}

function SampleStage({ id, change }: { id: SampleId; change: (id: SampleId) => void }) {
  const { sample, unit } = useApp()
  const current = samples[id]
  const other = id === 'camp' ? 'stripe' : 'camp'
  const { chestLine, lengthLine } = current
  const middle = (line: number[][], axis: number) => (line[0][axis] + line[1][axis]) / 20 + '%'
  return (
    <figure className="stage" aria-label="Example garment scan">
      <button type="button" className="stage-image" onClick={() => sample(id)}>
        <span className="sr-only">Open {current.name}. </span>
        <img
          key={id}
          src={`/samples/${id}.webp`}
          fetchPriority="high"
          width="1254"
          height="1254"
          alt={current.alt}
        />
        <span className="reticle">
          <i />
          <i />
          <i />
          <i />
        </span>
        <span className="stage-overlay">
          <svg viewBox="0 0 1000 1000" className="stage-lines" aria-hidden="true">
            <path d={`M ${chestLine.join(' L ')} M ${lengthLine.join(' L ')}`} />
            {[...chestLine, ...lengthLine].map(([x, y]) => (
              <circle key={x + '-' + y} cx={x} cy={y} r="9" />
            ))}
          </svg>
          <span className="stage-dim chest" style={{ top: middle(chestLine, 1) }}>
            <span className="sr-only">Flat chest width </span>
            {distance(current.width, unit)}
          </span>
          <span className="stage-dim long" style={{ left: middle(lengthLine, 0) }}>
            <span className="sr-only">Length </span>
            {distance(current.length, unit)}
          </span>
        </span>
        <span className="stage-tag">
          <ScanLine />
          Sample scan
        </span>
      </button>
      <figcaption>
        <span aria-live="polite">{current.name}</span>
        <div className="stage-switch">
          <button className="icon-btn" aria-label="Previous sample" onClick={() => change(other)}>
            <ChevronLeft />
          </button>
          <button className="icon-btn" aria-label="Next sample" onClick={() => change(other)}>
            <ChevronRight />
          </button>
        </div>
      </figcaption>
    </figure>
  )
}

export function Home() {
  const { start, sample, items, profile, go, unit, dialog } = useApp()
  const [id, setId] = useState<SampleId>('camp')
  return (
    <div className="home">
      <section className="hero">
        <div className="hero-intro">
          {profile && (
            <button className="profile-shortcut link" onClick={() => go('profile')}>
              <Ruler />
              {profile.name || 'My profile'} · {distance(profile.measurements.chest, unit)}{' '}
              {profile.kind === 'body' ? 'chest' : 'flat width'}
              <ChevronRight />
            </button>
          )}
          <h1>
            See the look.
            <br />
            <em>Check the fit.</em>
          </h1>
          <p>
            Measure a top from a photo and see how it compares with your size or a favourite shirt.
          </p>
        </div>
        <SampleStage id={id} change={setId} />
        <div className="hero-actions">
          <div className="row actions">
            <button className="btn primary" onClick={start}>
              <ScanLine />
              Scan a garment
            </button>
            <button className="btn secondary" onClick={() => sample(id)}>
              <Play />
              Try a sample
            </button>
          </div>
          <button className="hero-hint link" onClick={() => dialog('privacy')}>
            <LockKeyhole />
            No account needed. Your closet stays on this device.
          </button>
        </div>
      </section>
      <section className="home-secondary">
        <h2>Try on clothes</h2>
        <p className="fine">Pick one to see its style on a photo. No measuring needed.</p>
        <GarmentPicker choose={(garment) => go(`look/${garment.id}`)} />
      </section>
      {items.length > 0 ? (
        <section className="home-secondary">
          <div className="row between">
            <h2>Recent finds</h2>
            <button className="link" onClick={() => go('closet')}>
              View closet <ArrowRight />
            </button>
          </div>
          <div className="recent-grid">
            {items.slice(0, 3).map((i) => (
              <Recent key={i.id} item={i} />
            ))}
          </div>
        </section>
      ) : (
        <section className="home-secondary">
          <div className="row between">
            <h2>How it works</h2>
            <button className="link" onClick={() => dialog('guide')}>
              Measuring guide <ArrowUpRight />
            </button>
          </div>
          <div className="how">
            <div>
              <Ruler />
              <div>
                <h3>Set your reference</h3>
                <p>Use a chest measurement or a top you already love.</p>
              </div>
            </div>
            <div>
              <MoveHorizontal />
              <div>
                <h3>Measure the garment</h3>
                <p>Scan it beside a scale target or enter the numbers by hand.</p>
              </div>
            </div>
            <div>
              <Bookmark />
              <div>
                <h3>Compare your finds</h3>
                <p>See where you have room and save options side by side.</p>
              </div>
            </div>
          </div>
        </section>
      )}
    </div>
  )
}
