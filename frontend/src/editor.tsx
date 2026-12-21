import { ArrowRight, Check, PencilLine, RefreshCw, Ruler, Undo2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useApp } from './app-context'
import { Back, CheckBox, Fold, Measurement, Notice, Segments, Spinner, UnitSwitch } from './ui'
import {
  bounds,
  distance,
  emptyDimensions,
  invalid,
  mapZones,
  references,
  samples,
  zoneHelp,
  zoneNames,
  zones,
} from './model'
import type {
  Category,
  Dimensions,
  Garment,
  GarmentInput,
  Geometry,
  Scan,
  Stretch,
  Zone,
} from './model'
import * as api from './api'
import { CategoryChoice } from './capture'
import { defaultCorners, measurePreview } from './geometry'
import { Landmarks } from './landmarks'
import type { Selection } from './landmarks'

function StretchChoice({ value, change }: { value: Stretch; change: (v: Stretch) => void }) {
  return (
    <div className="stack small-gap">
      <h3>Does the fabric stretch?</h3>
      <Segments
        label="Fabric stretch"
        value={value}
        onChange={change}
        options={[
          ['none', 'No'],
          ['stretch', 'Yes'],
          ['unknown', 'Not sure'],
        ]}
      />
    </div>
  )
}

function Diagnostics({ scan }: { scan: Scan }) {
  return (
    <Fold title="Scan details">
      <p>
        Confidence is {scan.confidence}. A photo cannot confirm the fabric is flat. The ± values are
        estimates, not guaranteed limits.
      </p>
      <dl className="numbers">
        <div>
          <dt>Photo</dt>
          <dd>
            {scan.width} × {scan.height} px
          </dd>
        </div>
        {Object.entries(scan.diagnostics)
          .filter(([, val]) => val != null)
          .map(([key, value]) => (
            <div key={key}>
              <dt>{key.replaceAll('_', ' ')}</dt>
              <dd>{typeof value === 'number' ? Number(value.toFixed(3)) : String(value)}</dd>
            </div>
          ))}
      </dl>
      {scan.cutout && (
        <>
          <h3>Garment cutout</h3>
          <img
            className="cutout"
            src={scan.cutout}
            alt="Prepared garment on white. Check that the reference is gone."
          />
        </>
      )}
    </Fold>
  )
}

const initGeometry = (scan: Scan, ref: GarmentInput['reference']): Geometry => ({
  lines: scan.lines,
  corners: scan.corners ?? defaultCorners(scan.width, scan.height, ref),
})

export function Editor({ input, manual }: { input: GarmentInput; manual: boolean }) {
  const { unit, go, dialog, online, result, setResult, setDraft } = useApp()
  const { photo, reference, sample, profile } = input
  const scan = manual ? undefined : input.scan
  const original = useRef(scan)
  const [selection, setSelection] = useState<Selection>(scan?.corners ? 'chest' : 'scale')
  const [geometry, setGeometry] = useState(() => (scan ? initGeometry(scan, reference) : null))
  const [dirty, setDirty] = useState(false)
  const [category, setCategory] = useState<Category>(input.category)
  const [stretch, setStretch] = useState<Stretch>(
    result?.garment.stretch ?? (sample ? 'none' : 'unknown'),
  )
  const [overrides, setOverrides] = useState<Dimensions>(result?.overrides ?? emptyDimensions)
  const [busy, setBusy] = useState<'update' | 'fit' | null>(null)
  const [reviewed, setReviewed] = useState(false)
  const [error, setError] = useState('')
  const controller = useRef<AbortController | null>(null)
  useEffect(() => () => controller.current?.abort(), [])
  const preview = dirty && geometry ? measurePreview(geometry, reference) : scan?.measurements
  const measured = mapZones((z) => overrides[z] ?? preview?.[z] ?? null)
  const uncertainty = mapZones((z) => (overrides[z] != null ? 0.5 : (scan?.uncertainty[z] ?? null)))
  const hasScan = !!scan && !!photo && !!geometry
  const invalidZone = invalid(measured)
  const changeValue = (zone: Zone, value: number | null) => {
    setOverrides((prev) => ({ ...prev, [zone]: value }))
    setError('')
    setReviewed(false)
  }
  function update(next: Geometry) {
    setGeometry(next)
    setDirty(true)
    setReviewed(false)
    setError('')
  }
  function manualEntry() {
    setDraft({ category, profile, reference })
    setResult(null)
    go('manual', true)
  }
  async function apply() {
    if (!scan || !geometry || busy) return
    setBusy('update')
    setError('')
    const abort = new AbortController()
    controller.current = abort
    try {
      const checked = await api.correct(scan.id, geometry, abort.signal)
      if (abort.signal.aborted) return
      setDraft({ ...input, scan: checked })
      setGeometry(initGeometry(checked, reference))
      setDirty(false)
      setSelection(checked.corners ? 'chest' : 'scale')
    } catch (e) {
      if (!abort.signal.aborted) setError(api.reason(e))
    } finally {
      setBusy(null)
    }
  }
  async function calculate() {
    if (busy || dirty) return
    if (invalidZone) {
      const range = bounds(invalidZone)
      setError(
        `Check ${zoneNames[invalidZone].toLowerCase()}. Enter a value between ${distance(range[0], unit)} and ${distance(range[1], unit)}.`,
      )
      return
    }
    const garment: Garment = {
      category,
      stretch,
      measurements: measured,
      uncertainty,
      source: sample
        ? 'sample'
        : manual
          ? 'manual'
          : zones.some((z) => overrides[z] != null)
            ? 'mixed'
            : 'scan',
    }
    setBusy('fit')
    setError('')
    const abort = new AbortController()
    controller.current = abort
    try {
      const fit = await api.checkFit(profile, garment, abort.signal)
      if (abort.signal.aborted) return
      const adjusted = { ...input, category }
      setDraft(adjusted)
      setResult({ ...adjusted, fit, garment, overrides })
      go('result')
    } catch (e) {
      if (!abort.signal.aborted) setError(api.reason(e))
    } finally {
      setBusy(null)
    }
  }
  const fields = zones.map((z) => (
    <div
      key={z}
      className={manual ? 'manual-zone' : 'measure-row ' + (selection === z ? 'active' : '')}
    >
      {!manual && (
        <button
          type="button"
          className="measure-pick"
          aria-pressed={selection === z}
          onClick={() => setSelection(z)}
        >
          <span>{zoneNames[z]}</span>
          <small>
            {overrides[z] != null
              ? 'Tape override'
              : dirty
                ? 'Unsaved estimate'
                : scan?.uncertainty[z] != null
                  ? 'Photo ± ' + distance(scan.uncertainty[z], unit)
                  : 'Tape needed'}
          </small>
        </button>
      )}
      <div className="field-actions">
        <Measurement
          key={unit + z}
          label={zoneNames[z]}
          zone={z}
          compact={!manual}
          value={overrides[z]}
          required={manual && z === 'chest'}
          onChange={(v) => changeValue(z, v)}
          hint={manual ? zoneHelp[z] : undefined}
          placeholder={
            manual
              ? undefined
              : preview?.[z] != null
                ? distance(preview[z], unit).split(' ')[0]
                : '—'
          }
        />
        {!manual && overrides[z] !== null && (
          <button
            type="button"
            className="icon-btn"
            aria-label={'Restore scanned ' + zoneNames[z]}
            onClick={() => changeValue(z, null)}
          >
            <Undo2 />
          </button>
        )}
      </div>
    </div>
  ))
  return (
    <div className={'content ' + (manual ? 'narrow' : 'editor-content')}>
      <Back onClick={() => go(sample ? 'home' : 'scan')}>{sample ? 'Home' : 'Scan again'}</Back>
      <div className="page-heading">
        <div>
          <h1>{sample ? samples[sample].name : manual ? 'Measure by hand' : 'Check the scan'}</h1>
          <p>
            {sample
              ? 'Sample garment and fictional profile. The scale is simulated.'
              : manual
                ? 'Measure the garment laid flat. Only the chest width is required.'
                : 'Check your reference first. Then adjust the points or type in tape readings.'}
          </p>
        </div>
        <UnitSwitch />
      </div>
      <div className={'split ' + (manual ? 'manual-grid' : 'editor-grid')}>
        {hasScan ? (
          <Landmarks
            photo={photo}
            scan={scan}
            geometry={geometry}
            selection={selection}
            select={setSelection}
            update={update}
            reset={() => {
              if (original.current) update(initGeometry(original.current, reference))
            }}
            measurements={preview ?? emptyDimensions()}
            unit={unit}
            disabled={!!busy}
          />
        ) : (
          <aside className="manual-info stack">
            <CategoryChoice category={category} change={setCategory} />
            <StretchChoice value={stretch} change={setStretch} />
            <div className="callout">
              <Ruler />
              <h3>{profile.kind === 'reference' ? 'Favourite top' : 'Body measurement'}</h3>
              <p>
                {profile.kind === 'reference'
                  ? 'Compare flat width directly with your saved ' +
                    distance(profile.measurements.chest, unit) +
                    ' top.'
                  : 'For your ' +
                    distance(profile.measurements.chest, unit) +
                    ' chest, we’ll double the flat width to estimate room around the body.'}
              </p>
              <button className="link" type="button" onClick={() => dialog('guide')}>
                How to measure <ArrowRight />
              </button>
            </div>
          </aside>
        )}
        <form
          className="stack measure-form"
          onSubmit={(e) => {
            e.preventDefault()
            if (dirty) void apply()
            else void calculate()
          }}
        >
          {hasScan && (
            <>
              <div className="reference-head row between">
                <span>
                  {references[reference].name} · {references[reference].size}
                </span>
                <button type="button" className="link" onClick={() => setSelection('scale')}>
                  Check scale
                </button>
              </div>
              {(!scan.corners || scan.warnings.length > 0) && !dirty && (
                <Notice>
                  {!scan.corners && <b>Mark the four corners, starting along a long edge. </b>}
                  {scan.warnings.join(' ')}
                </Notice>
              )}
              {dirty && (
                <Notice>
                  These are provisional values. Apply the changes to check the scale and update the
                  error estimates.
                </Notice>
              )}
            </>
          )}
          {hasScan && reference === 'card' && (
            <Notice>
              Experimental scale. Confirm the chest with a tape or repeat with a larger reference
              before relying on this result.
            </Notice>
          )}
          <div className={manual ? 'stack' : 'measure-table'} inert={!!busy}>
            {fields}
          </div>
          {hasScan && (
            <>
              <p className="fine">
                {selection === 'scale'
                  ? 'Use the full outer edges. A small error can change the entire scan.'
                  : zoneHelp[selection]}{' '}
                Type a tape reading to replace a photo estimate.
              </p>
              <StretchChoice value={stretch} change={setStretch} />
              <Diagnostics scan={scan} />
            </>
          )}
          {!manual && !sample && !dirty && (
            <CheckBox checked={reviewed} onChange={setReviewed} required>
              I checked the reference, fabric and measuring points.
            </CheckBox>
          )}
          {error && <Notice tone="error">{error}</Notice>}
          {!online && <Notice>Connect to PocketFit to check these measurements.</Notice>}
          {dirty ? (
            <button type="submit" className="btn primary full" disabled={!!busy || !online}>
              {busy ? (
                <Spinner label="Checking scale" />
              ) : (
                <>
                  <RefreshCw />
                  Apply changes
                </>
              )}
            </button>
          ) : (
            <button
              type="submit"
              className="btn primary full"
              disabled={!!busy || !online || (!manual && !sample && !reviewed)}
            >
              {busy ? (
                <Spinner label="Checking fit" />
              ) : (
                <>
                  {sample ? 'Check sample fit' : 'Check fit'}
                  <ArrowRight />
                </>
              )}
            </button>
          )}
          {hasScan && !sample && (
            <button className="link" type="button" disabled={!!busy} onClick={manualEntry}>
              <PencilLine />
              Start over with tape readings
            </button>
          )}
          {sample && (
            <p className="fine inline">
              <Check />
              No real photo or try-on credit needed.
            </p>
          )}
        </form>
      </div>
    </div>
  )
}
