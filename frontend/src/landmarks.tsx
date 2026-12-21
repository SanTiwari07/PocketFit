import { useRef, useState } from 'react'
import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  Check,
  Focus,
  RotateCcw,
  ZoomIn,
  ZoomOut,
} from 'lucide-react'
import { clamp, pointer } from './images'
import { distance, zoneNames, zones } from './model'
import type { Dimensions, Geometry, Point, Scan, Unit, Zone } from './model'
import { Segments } from './ui'

export type Selection = Zone | 'scale'
type Props = {
  photo: string
  scan: Scan
  unit: Unit
  measurements: Dimensions
  geometry: Geometry
  update: (next: Geometry) => void
  selection: Selection
  select: (sel: Selection) => void
  reset: () => void
  disabled: boolean
}
const arrows: Record<string, Point> = {
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
}
const icons = [ArrowLeft, ArrowUp, ArrowDown, ArrowRight]
const directions = ['ArrowLeft', 'ArrowUp', 'ArrowDown', 'ArrowRight']

export function Landmarks({
  photo,
  scan,
  unit,
  measurements,
  geometry,
  update,
  selection,
  select,
  reset,
  disabled,
}: Props) {
  const viewport = useRef<HTMLDivElement>(null)
  const frame = useRef<HTMLDivElement>(null)
  const [zoom, setZoom] = useState(1)
  const [active, setActive] = useState(0)
  const [placing, setPlacing] = useState<Point[] | null>(null)
  const { width: w, height: h } = scan
  const { lines, corners } = geometry
  const scale = selection === 'scale'
  const pts = scale ? corners : lines[selection]
  const index = Math.min(active, pts.length - 1)
  const toPos = ([x, y]: Point) => ({ left: (x / w) * 100 + '%', top: (y / h) * 100 + '%' })
  function move(i: number, [x, y]: Point) {
    const pos: Point = [clamp(x, 1, w - 2), clamp(y, 1, h - 2)]
    if (scale) {
      const next = structuredClone(corners)
      next[i] = pos
      update({ ...geometry, corners: next })
    } else {
      const next = structuredClone(lines)
      next[selection][i] = pos
      update({ ...geometry, lines: next })
    }
  }
  const nudge = (i: number, dir: string, step = 1) => {
    const [dx, dy] = arrows[dir]
    move(i, [pts[i][0] + dx * step, pts[i][1] + dy * step])
  }
  function zoomTo(level: number) {
    setZoom(level)
    const [x, y] = pts[index]
    requestAnimationFrame(() => {
      const el = viewport.current
      if (el)
        el.scrollTo({
          left: (el.scrollWidth * x) / w - el.clientWidth / 2,
          top: (el.scrollHeight * y) / h - el.clientHeight / 2,
        })
    })
  }
  function choose(sel: Selection) {
    setPlacing(null)
    setActive(0)
    if (zoom !== 1) zoomTo(1)
    select(sel)
  }
  return (
    <div className="landmarks">
      <div className="editor-tools row between">
        <Segments
          label="Edit mode"
          value={scale ? 'scale' : 'lines'}
          options={[
            ['lines', 'Garment'],
            ['scale', 'Reference'],
          ]}
          onChange={(value) => choose(value === 'scale' ? 'scale' : 'chest')}
        />
        <div className="inline">
          <button
            type="button"
            className="icon-btn"
            aria-label="Zoom out"
            disabled={zoom === 1}
            onClick={() => zoomTo(zoom - 1)}
          >
            <ZoomOut />
          </button>
          <button
            type="button"
            className="icon-btn"
            aria-label="Zoom in"
            disabled={zoom === 4}
            onClick={() => zoomTo(zoom + 1)}
          >
            <ZoomIn />
          </button>
          <button
            type="button"
            className="icon-btn"
            aria-label="Reset points"
            disabled={disabled}
            onClick={() => {
              setPlacing(null)
              zoomTo(1)
              reset()
            }}
          >
            <RotateCcw />
          </button>
        </div>
      </div>
      <div
        className="editor-viewport"
        ref={viewport}
        style={{ aspectRatio: String(clamp(w / h, 0.8, 1.55)) }}
      >
        <div className="editor-stage" style={{ width: zoom * 100 + '%', height: zoom * 100 + '%' }}>
          <div
            ref={frame}
            className="edit-frame"
            style={{
              aspectRatio: `${w} / ${h}`,
              width: 'min(100%, ' + (w / h) * zoom * 100 + 'cqh)',
            }}
          >
            <img alt="Flat garment with editable measurement lines" src={photo} draggable={false} />
            <svg className="drawing" viewBox={`0 0 ${w} ${h}`} aria-hidden="true">
              {!placing && (
                <polygon
                  className={scale ? 'scale selected' : 'scale'}
                  points={corners.map((p) => p.join(',')).join(' ')}
                />
              )}
              {!scale &&
                zones.map((z) => {
                  const [[x1, y1], [x2, y2]] = lines[z]
                  return (
                    <g key={z} className={selection === z ? 'selected' : ''}>
                      <line className="shadow" x1={x1} y1={y1} x2={x2} y2={y2} />
                      <line x1={x1} y1={y1} x2={x2} y2={y2} />
                    </g>
                  )
                })}
            </svg>
            {placing ? (
              <button
                type="button"
                className="place-target"
                aria-label={'Mark reference corner ' + (placing.length + 1)}
                onClick={(e) => {
                  if (e.detail === 0) return
                  const next = [...placing, pointer(e, frame.current!, w, h)]
                  if (next.length === 4) {
                    update({ ...geometry, corners: [next[0], next[1], next[2], next[3]] })
                    setPlacing(null)
                  } else setPlacing(next)
                }}
              >
                {placing.map((p, i) => (
                  <span key={i} className="placed" style={toPos(p)}>
                    {i + 1}
                  </span>
                ))}
              </button>
            ) : (
              pts.map((p, i) => (
                <button
                  type="button"
                  key={selection + i}
                  className={'handle ' + (index === i ? 'selected' : '')}
                  disabled={disabled}
                  aria-label={
                    (scale ? 'Reference corner' : zoneNames[selection] + ' point') +
                    ' ' +
                    (i + 1) +
                    '. Use arrow keys to move.'
                  }
                  style={toPos(p)}
                  onFocus={() => setActive(i)}
                  onPointerDown={(e) => {
                    e.currentTarget.setPointerCapture(e.pointerId)
                    setActive(i)
                  }}
                  onPointerMove={(e) => {
                    if (e.currentTarget.hasPointerCapture(e.pointerId))
                      move(i, pointer(e, frame.current!, w, h))
                  }}
                  onKeyDown={(e) => {
                    if (arrows[e.key]) {
                      e.preventDefault()
                      nudge(i, e.key, e.shiftKey ? 10 : 1)
                    }
                  }}
                >
                  <span>{scale ? i + 1 : ''}</span>
                </button>
              ))
            )}
            {!scale &&
              zones.map((z) => {
                const [a, b] = lines[z]
                if (measurements[z] === null) return null
                // Keep the length tag away from the crossing at the underarms.
                const fraction = z === 'length' ? 0.76 : z === 'chest' ? 0.39 : 0.5
                const x = a[0] + (b[0] - a[0]) * fraction
                const y = a[1] + (b[1] - a[1]) * fraction
                return (
                  <button
                    className={'line-tag ' + (selection === z ? 'active' : '')}
                    type="button"
                    key={z}
                    aria-label={'Edit ' + zoneNames[z] + ', ' + distance(measurements[z], unit)}
                    style={toPos([clamp(x, w * 0.125, w * 0.875), clamp(y, h * 0.07, h * 0.93)])}
                    onClick={() => choose(z)}
                  >
                    {distance(measurements[z], unit)}
                  </button>
                )
              })}
          </div>
        </div>
      </div>
      {scale && (
        <div className="taps">
          {placing ? (
            <p role="status">
              Tap corner {placing.length + 1} of 4. Start along the long edge, then go around in
              order.
            </p>
          ) : (
            <p>Match the outside corners, starting with a long edge.</p>
          )}
          <button
            type="button"
            className="link"
            disabled={disabled}
            onClick={() => setPlacing(placing ? null : [])}
          >
            {placing ? <Check /> : <Focus />}
            {placing ? 'Cancel' : 'Tap four corners'}
          </button>
        </div>
      )}
      {!placing && (
        <div className="nudge row between">
          <label>
            {scale ? 'Corner' : 'Point'}
            <select
              aria-label="Point to adjust"
              value={index}
              onChange={(e) => setActive(Number(e.target.value))}
            >
              {pts.map((_, i) => (
                <option key={i} value={i}>
                  {i + 1}
                </option>
              ))}
            </select>
          </label>
          <div className="inline">
            {icons.map((Icon, i) => (
              <button
                type="button"
                className="icon-btn"
                key={i}
                disabled={disabled}
                aria-label={'Nudge ' + directions[i].slice(5).toLowerCase()}
                onClick={() => nudge(index, directions[i])}
              >
                <Icon />
              </button>
            ))}
          </div>
        </div>
      )}
      <p className="fine">
        Drag a point or use the arrows for a one-pixel adjustment. Zoom in for small details.
      </p>
    </div>
  )
}
