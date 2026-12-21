import { Camera, FileDown, ImageOff, PencilLine, ScanLine, ShieldCheck } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useApp } from './app-context'
import { CameraView, PhotoPicker, PhotoReview } from './camera'
import { Back, CheckBox, Notice, PrivacyLink, Segments, Spinner } from './ui'
import { references } from './model'
import type { Category, Reference } from './model'
import type { Photo } from './images'
import { reason, scan } from './api'

export function CategoryChoice({
  category,
  change,
}: {
  category: Category
  change: (v: Category) => void
}) {
  return (
    <div className="stack small-gap">
      <h3>What are you measuring?</h3>
      <Segments
        label="Garment type"
        value={category}
        onChange={change}
        options={[
          ['top', 'Top or shirt'],
          ['jacket', 'Jacket'],
        ]}
      />
    </div>
  )
}

export function Capture() {
  const { profile, go, dialog, setDraft, setResult, online } = useApp()
  const [category, setCategory] = useState<Category>('top')
  const [reference, setReference] = useState<Reference>('a4')
  const [camera, setCamera] = useState(false)
  const [photo, setPhoto] = useState<Photo>()
  const [tilt, setTilt] = useState<number>()
  const [consent, setConsent] = useState(false)
  const [cropping, setCropping] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const pending = useRef<AbortController | null>(null)
  useEffect(() => () => pending.current?.abort(), [])
  if (!profile) return null
  function replacePhoto(next?: Photo, angle?: number) {
    setPhoto(next)
    setConsent(false)
    setTilt(angle)
    setCamera(false)
    setError('')
  }
  const input = { category, reference, profile }
  const measure = async () => {
    if (!photo || !consent || cropping || busy) return
    const abort = new AbortController()
    pending.current = abort
    setError('')
    setBusy(true)
    try {
      const analysis = await scan(photo.file, category, reference, tilt, abort.signal)
      if (abort.signal.aborted) return
      setDraft({ ...input, scan: analysis, photo: photo.src })
      setResult(null)
      go('edit')
    } catch (e) {
      if (!abort.signal.aborted) setError(reason(e))
    } finally {
      setBusy(false)
    }
  }
  return (
    <div className="content narrow">
      <div className="capture-links row between">
        <Back onClick={() => go('home')}>Home</Back>
        <button className="link" onClick={() => dialog('guide')}>
          View guide
        </button>
      </div>
      <div className="page-heading">
        <div>
          <h1>{photo ? 'Review your photo' : 'Scan a garment'}</h1>
          <p>
            {photo
              ? 'Check the edges and remove anything private.'
              : 'Lay the garment flat, collar at the top, sleeves out.'}
          </p>
        </div>
      </div>
      <div className="split scan-grid">
        {photo ? (
          <PhotoReview
            photo={photo}
            change={(next) => replacePhoto(next, tilt)}
            remove={() => replacePhoto()}
            onCropping={setCropping}
            disabled={busy}
          />
        ) : (
          <div className={'capture-figure example-' + reference}>
            <img
              src={reference === 'target' ? '/samples/camp-scan.jpg' : '/samples/camp.webp'}
              alt={
                'Example flat lay of a shirt beside a ' + references[reference].name.toLowerCase()
              }
            />
            <span className="stage-tag">Example setup</span>
            <span className="example-outline" />
          </div>
        )}
        <div className="stack capture-form">
          <CategoryChoice
            category={category}
            change={(v) => {
              if (!busy) setCategory(v)
            }}
          />
          <div className="stack small-gap">
            <label className="label" htmlFor="object">
              Scale reference
            </label>
            <select
              id="object"
              value={reference}
              disabled={busy}
              onChange={(e) => {
                setReference(e.target.value as Reference)
                setConsent(false)
              }}
            >
              {(Object.keys(references) as Reference[]).map((k) => (
                <option value={k} key={k}>
                  {references[k].name} · {references[k].size}
                </option>
              ))}
            </select>
            {reference === 'target' ? (
              <>
                <a className="link" href="/pocketfit-target.pdf" target="_blank" rel="noreferrer">
                  <FileDown />
                  Print target at 100% scale
                </a>
                <p className="fine">
                  Check both outside edges with a ruler. Printers can shrink the target.
                </p>
              </>
            ) : reference === 'card' ? (
              <Notice>
                Small targets can shift a width by several centimetres. Prefer A4 or the printed
                target. Only use a rigid blank rectangle. Never use a bank card or personal ID.
              </Notice>
            ) : (
              <p className="fine">
                Use a flat, blank A4 sheet. Check the size first. US Letter has different
                dimensions.
              </p>
            )}
          </div>
          {!photo ? (
            <>
              <div className="row actions">
                <button className="btn primary" onClick={() => setCamera(true)}>
                  <Camera />
                  Open camera
                </button>
                <PhotoPicker onPhoto={(next) => replacePhoto(next)} />
              </div>
              <p>
                Place the reference <b>beside</b> the garment with a small gap. Use a contrasting
                surface. Shoot straight down at 1× with the entire top and all four corners in view.
              </p>
              <span className="fine inline">
                <ShieldCheck />
                Review and crop before uploading to PocketFit.
              </span>
            </>
          ) : (
            <>
              <p>
                Make sure you can see the full garment and all four reference corners. Remove folds
                and avoid shadows.
              </p>
              {tilt != null && tilt > 5 && (
                <Notice>
                  Phone tilted {tilt}°. Try taking another shot with the camera level.
                </Notice>
              )}
              <CheckBox
                checked={consent}
                onChange={(v) => {
                  if (!busy) setConsent(v)
                }}
              >
                Only the garment and the {references[reference].size} reference are visible. I agree
                to send this crop to PocketFit for measurement and up to 10 minutes of editing.
              </CheckBox>
              <button
                className="btn primary full"
                onClick={measure}
                disabled={busy || !consent || cropping || !online}
              >
                {busy ? (
                  <Spinner label="Finding the edges" />
                ) : (
                  <>
                    <ScanLine />
                    Measure garment
                  </>
                )}
              </button>
              <PrivacyLink />
            </>
          )}
          {!online && (
            <Notice>New scans need a connection. Your saved closet is available offline.</Notice>
          )}
          {error && <Notice tone="error">{error}</Notice>}
          <div className="divider" />
          <button
            className="link"
            disabled={busy}
            onClick={() => {
              setDraft(input)
              setResult(null)
              go('manual')
            }}
          >
            <PencilLine />
            Enter measurements by hand
          </button>
          <span className="fine inline">
            <ImageOff />
            No photo or scale reference required.
          </span>
        </div>
      </div>
      {camera && <CameraView close={() => setCamera(false)} capture={replacePhoto} />}
    </div>
  )
}
