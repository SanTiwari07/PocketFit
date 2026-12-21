import { useEffect, useRef, useState } from 'react'
import { Camera, Crop as CropIcon, Crosshair, RotateCcw, Upload, X } from 'lucide-react'
import { drawPhoto, loadPhoto, pointer, cropCorner, full, tiltFromAngles } from './images'
import type { Crop, Photo } from './images'
import { reason } from './api'
import { Modal, Notice, Spinner } from './ui'

export function PhotoPicker({
  label = 'Upload photo',
  onPhoto,
  disabled = false,
}: {
  label?: string
  onPhoto: (image: Photo) => void
  disabled?: boolean
}) {
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)
  const ref = useRef<HTMLInputElement>(null)
  return (
    <>
      <input
        hidden
        ref={ref}
        aria-label={label + ' file'}
        type="file"
        accept="image/jpeg,image/png,image/webp"
        onChange={async (e) => {
          const file = e.target.files?.[0]
          e.target.value = ''
          if (!file) return
          setLoading(true)
          setError('')
          try {
            onPhoto(await loadPhoto(file))
          } catch (e) {
            setError(reason(e))
          } finally {
            setLoading(false)
          }
        }}
      />
      <button
        type="button"
        className="btn secondary"
        disabled={disabled || loading}
        onClick={() => ref.current?.click()}
      >
        {loading ? (
          <Spinner label="Preparing" />
        ) : (
          <>
            <Upload />
            {label}
          </>
        )}
      </button>
      {error && <Notice tone="error">{error}</Notice>}
    </>
  )
}

export function CameraView({
  close,
  capture,
}: {
  close: () => void
  capture: (photo: Photo, tilt?: number) => void
}) {
  const video = useRef<HTMLVideoElement>(null)
  const [error, setError] = useState('')
  const [ready, setReady] = useState(false)
  const [level, setLevel] = useState<'inactive' | 'active' | 'denied' | 'missing'>('inactive')
  const [tilt, setTilt] = useState<number>()
  const [busy, setBusy] = useState(false)
  useEffect(() => {
    if (error) return
    let alive = true
    let stream: MediaStream | undefined
    const frame = video.current
    const stop = () => {
      alive = false
      stream?.getTracks().forEach((track) => track.stop())
      if (frame) frame.srcObject = null
    }
    const interrupted = () => {
      if (!alive) return
      stop()
      setError('Camera stopped. Reopen it or choose a photo to continue.')
    }
    const onVisibility = () => {
      if (document.hidden) interrupted()
    }
    const open = async () => {
      if (!navigator.mediaDevices?.getUserMedia) {
        setError(
          'Camera access needs a supported browser on HTTPS or localhost. You can upload a photo instead.',
        )
        return
      }
      try {
        const result = await navigator.mediaDevices.getUserMedia({
          audio: false,
          video: {
            facingMode: { ideal: 'environment' },
            width: { ideal: 2048 },
            height: { ideal: 2048 },
          },
        })
        if (!alive || !video.current) {
          result.getTracks().forEach((t) => t.stop())
          return
        }
        stream = result
        for (const track of stream.getVideoTracks()) {
          track.addEventListener('ended', interrupted)
        }
        video.current.srcObject = result
        await video.current.play()
      } catch (e) {
        if (alive)
          setError(
            e instanceof DOMException && e.name === 'NotAllowedError'
              ? 'Camera permission was denied. Use a photo or allow camera access in your browser.'
              : 'Camera unavailable. Close any other camera apps or upload a photo.',
          )
      }
    }
    document.addEventListener('visibilitychange', onVisibility)
    window.addEventListener('pagehide', interrupted)
    void open()
    return () => {
      document.removeEventListener('visibilitychange', onVisibility)
      window.removeEventListener('pagehide', interrupted)
      stream?.getVideoTracks().forEach((track) => track.removeEventListener('ended', interrupted))
      if (alive) stop()
    }
  }, [error])
  useEffect(() => {
    if (level !== 'active' || error) return
    let seen = false
    const listener = (event: DeviceOrientationEvent) => {
      const result = tiltFromAngles(event.beta, event.gamma)
      if (result != null) {
        seen = true
        setTilt(Math.round(result))
      }
    }
    window.addEventListener('deviceorientation', listener)
    const timer = setTimeout(() => {
      if (!seen) setLevel('missing')
    }, 3000)
    return () => {
      window.removeEventListener('deviceorientation', listener)
      clearTimeout(timer)
    }
  }, [level, error])
  const activateLevel = async () => {
    if (!window.DeviceOrientationEvent) {
      setLevel('missing')
      return
    }
    const sensor = window.DeviceOrientationEvent as typeof DeviceOrientationEvent & {
      requestPermission?: () => Promise<string>
    }
    try {
      const result = await sensor.requestPermission?.()
      setLevel(result && result !== 'granted' ? 'denied' : 'active')
    } catch {
      setLevel('denied')
    }
  }
  return (
    <Modal title="Line up your shot" close={close} wide>
      <p>
        Keep the whole garment and four reference corners in frame. Use the main lens at 1× and hold
        the phone parallel to the table.
      </p>
      {!error && (
        <div className="camera">
          <video
            autoPlay
            muted
            playsInline
            ref={video}
            aria-label="Live camera"
            onPlaying={() => setReady(true)}
          />
          <span className="reticle">
            <i />
            <i />
            <i />
            <i />
          </span>
          {!ready && <Spinner label="Waiting for camera" />}
        </div>
      )}
      {error ? (
        <>
          <Notice tone="error">{error}</Notice>
          <button className="btn secondary" onClick={close}>
            Back to photo options
          </button>
        </>
      ) : (
        <>
          <div className="row between level">
            {level === 'inactive' ? (
              <button className="link" onClick={activateLevel}>
                <Crosshair />
                Enable level
              </button>
            ) : level === 'active' ? (
              <span>
                {tilt == null
                  ? 'Reading level…'
                  : `${tilt}° · ${tilt < 6 ? 'Nearly level' : 'Straighten the phone'}`}
              </span>
            ) : (
              <span>
                {level === 'denied' ? 'Level permission denied' : 'Level unavailable'}. Align by
                eye.
              </span>
            )}
            <button
              className="btn primary"
              disabled={busy || !ready}
              onClick={async () => {
                const frame = video.current
                if (!frame || busy) return
                setBusy(true)
                try {
                  const next = await drawPhoto(frame, frame.videoWidth, frame.videoHeight)
                  if (video.current === frame && frame.srcObject) capture(next, tilt)
                } catch (e) {
                  setError(reason(e))
                } finally {
                  setBusy(false)
                }
              }}
            >
              <Camera />
              Capture
            </button>
          </div>
          <small>Level is a guide for a horizontal surface only.</small>
        </>
      )}
    </Modal>
  )
}

export function PhotoReview({
  photo,
  change,
  remove,
  portrait = false,
  disabled = false,
  onCropping,
}: {
  photo: Photo
  change: (next: Photo) => void
  remove: () => void
  portrait?: boolean
  disabled?: boolean
  onCropping?: (v: boolean) => void
}) {
  const frame = useRef<HTMLDivElement>(null)
  const image = useRef<HTMLImageElement>(null)
  const [coords, setCoords] = useState<Crop>(full)
  const [editing, setEditing] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const setEdit = (value: boolean) => {
    setEditing(value)
    setCoords(full)
    setError('')
    onCropping?.(value)
  }
  const [l, t, r, b] = coords
  const handles: [[number, number], [number, number], [number, number], [number, number]] = [
    [l, t],
    [r, t],
    [r, b],
    [l, b],
  ]
  return (
    <div className="review">
      <div className="crop-stage" ref={frame}>
        <img
          ref={image}
          src={photo.src}
          alt={portrait ? 'Portrait ready to review' : 'Garment photo ready to review'}
          draggable={false}
        />
        {editing && (
          <>
            <div
              className="crop-box"
              style={{
                left: l * 100 + '%',
                top: t * 100 + '%',
                width: (r - l) * 100 + '%',
                height: (b - t) * 100 + '%',
              }}
            />
            {handles.map(([x, y], i) => (
              <button
                type="button"
                className="handle crop-handle"
                key={i}
                aria-label={'Crop corner ' + (i + 1) + '. Use arrow keys to move.'}
                style={{ left: x * 100 + '%', top: y * 100 + '%' }}
                onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
                onPointerMove={(e) => {
                  if (e.currentTarget.hasPointerCapture(e.pointerId))
                    setCoords(cropCorner(coords, i, pointer(e, frame.current!)))
                }}
                onKeyDown={(e) => {
                  if (!e.key.startsWith('Arrow')) return
                  e.preventDefault()
                  setCoords(
                    cropCorner(coords, i, [
                      x + (e.key === 'ArrowLeft' ? -0.01 : e.key === 'ArrowRight' ? 0.01 : 0),
                      y + (e.key === 'ArrowUp' ? -0.01 : e.key === 'ArrowDown' ? 0.01 : 0),
                    ]),
                  )
                }}
              />
            ))}
          </>
        )}
      </div>
      <div className="row between">
        {editing ? (
          <>
            <button type="button" disabled={busy} className="link" onClick={() => setEdit(false)}>
              Cancel crop
            </button>
            <button
              type="button"
              className="btn secondary small"
              disabled={busy}
              onClick={async () => {
                const img = image.current!
                setBusy(true)
                try {
                  change(await drawPhoto(img, img.naturalWidth, img.naturalHeight, coords))
                  setEdit(false)
                } catch (e) {
                  setError(reason(e))
                } finally {
                  setBusy(false)
                }
              }}
            >
              <CropIcon />
              Apply crop
            </button>
          </>
        ) : (
          <>
            <button
              type="button"
              className="link"
              disabled={disabled}
              onClick={() => setEdit(true)}
            >
              <CropIcon />
              Crop
            </button>
            <button type="button" className="link" disabled={disabled} onClick={remove}>
              {portrait ? (
                <>
                  <X />
                  Remove photo
                </>
              ) : (
                <>
                  <RotateCcw />
                  Retake or replace
                </>
              )}
            </button>
          </>
        )}
      </div>
      {error && <Notice tone="error">{error}</Notice>}
    </div>
  )
}
