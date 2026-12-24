import { useEffect, useRef, useState } from 'react'
import {
  ArrowRight,
  Bookmark,
  Check,
  ChevronDown,
  LockKeyhole,
  PencilLine,
  RotateCcw,
  ScanLine,
  Ruler,
} from 'lucide-react'
import { useApp } from './app-context'
import { Back, CheckBox, Modal, Notice, Spinner, UnitSwitch } from './ui'
import { distance, rangeText, sampleProfiles, samples, states, verdicts, zoneNames } from './model'
import type { Fit, FitZone, Job, Profile, Result, SavedItem, Unit } from './model'
import { TryOn } from './tryon'
import { makeId } from './store'
import { dataUrl } from './images'
import * as api from './api'

function Interval({ zone, unit }: { zone: FitZone; unit: Unit }) {
  const { target, uncertainty: u, difference: d } = zone
  if (!target || u == null || d == null) return null
  const min = Math.min(target[0], d - u, 0) - 1
  const max = Math.max(target[1], d + u, 0) + 1
  const pct = (v: number) => (v / (max - min)) * 100 + '%'
  return (
    <div className="range">
      <div className="range-track" aria-hidden="true">
        <span
          className="desired"
          style={{ left: pct(target[0] - min), width: pct(target[1] - target[0]) }}
        />
        <span className="observed" style={{ left: pct(d - u - min), width: pct(2 * u) }} />
        <span className="pin" style={{ left: pct(d - min) }} />
      </div>
      <div className="row between fine">
        <span>Preferred difference</span>
        <b>{rangeText(target, unit)}</b>
      </div>
      <div className="row between fine">
        <span>Estimated difference</span>
        <b>
          {distance(d, unit)} ± {distance(u, unit)}
        </b>
      </div>
    </div>
  )
}

type FitSummary = Pick<SavedItem, 'kind' | 'garment' | 'fit' | 'overrides' | 'sample'>

export function FitBreakdown({ summary }: { summary: FitSummary }) {
  const { unit } = useApp()
  const { fit, kind, garment, overrides, sample } = summary
  const body = kind === 'body'
  return (
    <div className="breakdown">
      <div className="row between">
        <h2>Area by area</h2>
        <UnitSwitch />
      </div>
      <p className="fine">
        {body
          ? 'The flat chest width is doubled to estimate circumference.'
          : 'Both garments are compared flat, seam to seam.'}
      </p>
      {fit.zones.map((z) => {
        const name = z.zone === 'chest' && body ? 'Chest' : zoneNames[z.zone]
        const source =
          overrides[z.zone] != null
            ? 'Tape'
            : sample
              ? 'Sample photo'
              : garment.measurements[z.zone] != null
                ? 'Scan'
                : 'Missing'
        return (
          <details
            key={z.zone}
            className={'zone status-' + z.status}
            open={z.zone === 'chest' || undefined}
          >
            <summary>
              <span>
                <b>{name}</b>
                <small>
                  {distance(z.actual, unit)}{' '}
                  {z.baseline != null ? 'vs ' + distance(z.baseline, unit) : ''}
                </small>
              </span>
              <span className="inline">
                <span className="status-text">{states[z.status]}</span>
                <ChevronDown />
              </span>
            </summary>
            <div className="zone-body">
              <p>{z.explanation}</p>
              <Interval zone={z} unit={unit} />
              <p className="fine">
                {source} · {zoneNames[z.zone]} {distance(garment.measurements[z.zone], unit)}
                {garment.uncertainty[z.zone] != null
                  ? ' ± ' + distance(garment.uncertainty[z.zone], unit)
                  : ''}
              </p>
            </div>
          </details>
        )
      })}
      <p className="fine">
        Preferred ranges are provisional. The fit estimate can change with fabric, cut and layering.
      </p>
    </div>
  )
}

export function Verdict({ fit }: { fit: Fit }) {
  return (
    <div className={'verdict v-' + fit.verdict}>
      <div className="inline eyebrow">
        {fit.verdict === 'suitable' ? (
          <Check />
        ) : fit.verdict === 'uncertain' ? (
          <RotateCcw />
        ) : (
          <Ruler />
        )}{' '}
        {fit.confidence[0].toUpperCase() + fit.confidence.slice(1)} confidence
      </div>
      <h1>{verdicts[fit.verdict]}</h1>
      <p>{fit.explanation}</p>
    </div>
  )
}

function SaveItem({ result, job, close }: { result: Result; job: Job | null; close: () => void }) {
  const { items, save, go, notify } = useApp()
  const { garment, overrides, fit, profile, sample, scan } = result
  const [name, setName] = useState(
    sample ? samples[sample].name : garment.category === 'jacket' ? 'Jacket' : 'Top',
  )
  const [note, setNote] = useState('')
  const [photo, setPhoto] = useState(false)
  const [keep, setKeep] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  return (
    <Modal title="Save to closet" close={close}>
      <form
        className="stack"
        onSubmit={async (e) => {
          e.preventDefault()
          if (!name.trim() || busy) return
          setBusy(true)
          setError('')
          try {
            let preview: string | undefined
            if (keep && job?.image && job.mode !== 'mock') {
              const response = await fetch(job.image, {
                cache: 'no-store',
                credentials: 'same-origin',
              })
              if (!response.ok || !response.headers.get('content-type')?.startsWith('image/'))
                throw new Error()
              preview = await dataUrl(await response.blob())
            }
            const item: SavedItem = {
              id: makeId(),
              time: Date.now(),
              name: name.trim(),
              note: note.trim(),
              sample,
              garment,
              fit,
              overrides,
              kind: profile.kind,
              thumbnail: photo ? (scan?.cutout ?? undefined) : undefined,
              preview,
            }
            if (await save({ items: [item, ...items] })) {
              close()
              go('closet')
              notify('Saved to your closet.')
            } else
              setError(
                'Couldn’t save to this browser. Check available storage or try without photos.',
              )
          } catch {
            setError('The preview is unavailable. Uncheck it to save the measurements alone.')
          } finally {
            setBusy(false)
          }
        }}
      >
        <label className="field">
          Item name
          <input required maxLength={56} value={name} onChange={(e) => setName(e.target.value)} />
        </label>
        <label className="field">
          Price or note <span className="muted">· optional</span>
          <input
            maxLength={100}
            placeholder="e.g. ₹850, stall 14"
            value={note}
            onChange={(e) => setNote(e.target.value)}
          />
        </label>
        {!sample && scan?.cutout && (
          <CheckBox checked={photo} onChange={setPhoto}>
            Include the garment cutout.
          </CheckBox>
        )}
        {job?.image && job.mode !== 'mock' && (
          <CheckBox checked={keep} onChange={setKeep}>
            Keep the generated portrait on this device until I delete it.
          </CheckBox>
        )}
        <p className="fine inline">
          <LockKeyhole />
          This will store the measurements used, fit result and note in this browser.{' '}
          {sample ? 'The sample image is included.' : ''}
        </p>
        {error && <Notice tone="error">{error}</Notice>}
        <button className="btn primary full" disabled={busy || !name.trim()}>
          {busy ? (
            <Spinner label="Saving" />
          ) : (
            <>
              <Bookmark />
              Save item
            </>
          )}
        </button>
      </form>
    </Modal>
  )
}

function SampleProfiles({ result }: { result: Result }) {
  const { unit, setResult, setDraft } = useApp()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const active = useRef<AbortController | null>(null)
  useEffect(() => () => active.current?.abort(), [])
  async function switchProfile(profile: Profile) {
    if (busy) return
    setBusy(true)
    setError('')
    const controller = new AbortController()
    active.current = controller
    try {
      const fit = await api.checkFit(profile, result.garment, controller.signal)
      if (controller.signal.aborted) return
      setResult({ ...result, profile, fit })
      setDraft({
        category: result.category,
        photo: result.photo,
        scan: result.scan,
        reference: result.reference,
        sample: result.sample,
        profile,
      })
    } catch (e) {
      setError(api.reason(e))
    } finally {
      setBusy(false)
    }
  }
  return (
    <div className="test-profiles">
      <h3>Try a different chest size</h3>
      <p className="fine">Fictional profiles with sample tape readings and fit preferences.</p>
      <div className="profiles" role="group" aria-label="Sample profiles">
        {sampleProfiles.map((p, i) => (
          <button
            key={p.name}
            disabled={busy}
            onClick={() => void switchProfile(p)}
            aria-pressed={result.profile.name === p.name}
          >
            <span
              className="portrait"
              aria-hidden="true"
              style={{ backgroundPosition: i * 50 + '% center' }}
            />
            <span>
              {p.name}
              <small>{distance(p.measurements.chest, unit)}</small>
              <small>{p.preference}</small>
            </span>
          </button>
        ))}
      </div>
      {error && <Notice tone="error">{error}</Notice>}
    </div>
  )
}

export function ResultPage({ result }: { result: Result }) {
  const { go, start, sample: begin, unit } = useApp()
  const [saving, setSaving] = useState(false)
  const [job, setJob] = useState<Job | null>(null)
  const { sample, scan, garment, profile, fit } = result
  const edit = () => go(scan ? 'edit' : 'manual', true)
  const displayImage = sample ? `/samples/${sample}.webp` : scan?.cutout || result.photo
  return (
    <div className="content result-content">
      <Back onClick={edit}>Measurements</Back>
      <div className="split result-grid">
        <div className="result-intro">
          <div className="row between">
            <div className="fine overline">
              {sample
                ? 'Sample · ' + samples[sample].name
                : (garment.category === 'top' ? 'Top' : 'Jacket') + ' · ' + garment.source}
            </div>
            <button className="link" onClick={edit}>
              <PencilLine />
              Edit
            </button>
          </div>
          <Verdict fit={fit} />
          {(scan?.confidence === 'low' || result.reference === 'card') &&
            result.overrides.chest == null && (
              <p className="scan-caveat">
                The photo scale has limited precision. Confirm the chest with a tape before buying.
              </p>
            )}
          <div className="actions row">
            <button className="btn primary" onClick={() => setSaving(true)}>
              <Bookmark />
              Save to closet
            </button>
            {sample ? (
              <button
                className="btn secondary"
                onClick={() => begin(sample === 'camp' ? 'stripe' : 'camp')}
              >
                Next sample
                <ArrowRight />
              </button>
            ) : (
              <button className="btn secondary" onClick={start}>
                <ScanLine />
                New scan
              </button>
            )}
          </div>
        </div>
        <div className="result-media">
          {displayImage && (
            <img
              className="result-photo"
              src={displayImage}
              alt="Garment used for this fit check"
            />
          )}
          <div className="meta-pair">
            <span>
              Flat chest width<b>{distance(garment.measurements.chest, unit)}</b>
            </span>
            <span>
              {profile.kind === 'body' ? 'Estimated around' : 'Favourite width'}
              <b>
                {distance(
                  profile.kind === 'body'
                    ? garment.measurements.chest! * 2
                    : profile.measurements.chest,
                  unit,
                )}
              </b>
            </span>
          </div>
          {sample && <SampleProfiles result={result} />}
          <TryOn
            category={result.category}
            cutout={result.scan?.cutout}
            name={result.sample ? samples[result.sample].name : ''}
            fit={result.fit}
            kind={result.profile.kind}
            job={job}
            change={setJob}
          />
        </div>
        <div className="result-body">
          <FitBreakdown
            summary={{ fit, kind: profile.kind, garment, overrides: result.overrides, sample }}
          />
        </div>
      </div>
      {saving && <SaveItem result={result} job={job} close={() => setSaving(false)} />}
    </div>
  )
}
