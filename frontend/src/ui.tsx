import { useEffect, useId, useRef, useState } from 'react'
import type { ReactNode } from 'react'
import {
  ArrowLeft,
  Check,
  ChevronDown,
  CircleAlert,
  LoaderCircle,
  LockKeyhole,
  X,
} from 'lucide-react'
import { useApp } from './app-context'
import { bounds, display, rangeText, toCm } from './model'
import type { Zone } from './model'

export function Back({
  children = 'Back',
  onClick,
}: {
  children?: ReactNode
  onClick: () => void
}) {
  return (
    <button className="back link" onClick={onClick} type="button">
      <ArrowLeft />
      {children}
    </button>
  )
}
export function Spinner({ label }: { label: string }) {
  return (
    <span className="loading" role="status">
      <LoaderCircle className="spin" />
      {label}
    </span>
  )
}
export function Notice({
  children,
  tone = 'note',
}: {
  children: ReactNode
  tone?: 'error' | 'note' | 'success'
}) {
  return (
    <div className={'notice ' + tone} role={tone === 'error' ? 'alert' : 'status'}>
      {tone === 'success' ? <Check /> : <CircleAlert />}
      <div>{children}</div>
    </div>
  )
}
export function Modal({
  title,
  children,
  close,
  wide = false,
}: {
  title: string
  children: ReactNode
  close: () => void
  wide?: boolean
}) {
  const ref = useRef<HTMLDialogElement>(null)
  const id = useId()
  useEffect(() => {
    const el = ref.current!
    const before = document.activeElement
    el.showModal()
    const old = document.body.style.overflow
    document.body.style.overflow = 'hidden'
    return () => {
      el.close()
      document.body.style.overflow = old
      if (before instanceof HTMLElement && before.isConnected) before.focus({ preventScroll: true })
    }
  }, [])
  return (
    <dialog
      ref={ref}
      aria-labelledby={id}
      className={wide ? 'modal wide' : 'modal'}
      onCancel={(e) => {
        e.preventDefault()
        close()
      }}
      onClick={(e) => {
        if (e.target === e.currentTarget) close()
      }}
    >
      <div className="modal-body">
        <div className="row between modal-title">
          <h2 id={id}>{title}</h2>
          <button type="button" className="icon-btn" onClick={close} aria-label="Close">
            <X />
          </button>
        </div>
        {children}
      </div>
    </dialog>
  )
}

export function CheckBox({
  checked,
  onChange,
  children,
  required = false,
}: {
  checked: boolean
  onChange: (value: boolean) => void
  children: ReactNode
  required?: boolean
}) {
  return (
    <label className="check">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.currentTarget.checked)}
        required={required}
      />
      <span>{children}</span>
    </label>
  )
}

export function Segments<T extends string>({
  label,
  options,
  value,
  onChange,
  variant = '',
}: {
  label: string
  options: readonly (readonly [T, ReactNode])[]
  value: T
  onChange: (v: T) => void
  variant?: string
}) {
  return (
    <div role="group" aria-label={label} className={'segments ' + variant}>
      {options.map(([key, text]) => (
        <button type="button" key={key} aria-pressed={value === key} onClick={() => onChange(key)}>
          {text}
        </button>
      ))}
    </div>
  )
}
export function UnitSwitch() {
  const { unit, save } = useApp()
  return (
    <Segments
      variant="units"
      label="Measurement units"
      options={[
        ['cm', 'cm'],
        ['in', 'in'],
      ]}
      value={unit}
      onChange={(v) => void save({ unit: v })}
    />
  )
}

interface MeasureProps {
  label: string
  zone: Zone
  value: number | null
  onChange: (cm: number | null) => void
  body?: boolean
  required?: boolean
  hint?: string
  placeholder?: string
  compact?: boolean
}
export function Measurement({
  label,
  zone,
  value,
  onChange,
  body = false,
  required = false,
  hint,
  placeholder,
  compact = false,
}: MeasureProps) {
  const { unit } = useApp()
  const id = useId()
  const [text, setText] = useState<string | null>(null)
  const [min, max] = bounds(zone, body)
  const outside = value !== null && (!Number.isFinite(value) || value < min || value > max)
  const msg = outside ? 'Enter ' + rangeText([min, max], unit) + '.' : hint
  return (
    <div className={'field ' + (compact ? 'compact' : '')}>
      <label className={compact ? 'sr-only' : ''} htmlFor={id}>
        {label}
        {!compact && !required && <span className="muted"> · optional</span>}
      </label>
      <div className={'measure-input ' + (outside ? 'bad' : '')}>
        <input
          type="text"
          inputMode="decimal"
          autoComplete="off"
          placeholder={placeholder ?? '—'}
          id={id}
          value={text ?? (value !== null && Number.isFinite(value) ? display(value, unit) : '')}
          aria-describedby={id + '-desc'}
          required={required}
          aria-invalid={outside}
          onChange={(e) => {
            const v = e.target.value.replace(',', '.')
            if (!/^\d{0,3}(?:\.\d{0,2})?$/.test(v)) return
            setText(v)
            onChange(v === '' ? null : toCm(Number(v), unit))
          }}
          onBlur={() => setText(null)}
        />
        <span>{unit}</span>
      </div>
      <span id={id + '-desc'} className={outside ? 'field-error' : 'field-hint'}>
        <span className="sr-only">{unit}. </span>
        {msg}
      </span>
    </div>
  )
}

export function PrivacyLink() {
  const { dialog } = useApp()
  return (
    <button type="button" className="link privacy-link" onClick={() => dialog('privacy')}>
      <LockKeyhole />
      How we handle your data
    </button>
  )
}
export function Fold({
  title,
  children,
  open = false,
}: {
  title: ReactNode
  children: ReactNode
  open?: boolean
}) {
  return (
    <details className="fold" open={open || undefined}>
      <summary>
        {title}
        <ChevronDown />
      </summary>
      <div className="fold-body">{children}</div>
    </details>
  )
}
