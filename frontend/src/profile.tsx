import { useState } from 'react'
import {
  ArrowRight,
  BookOpen,
  Check,
  ExternalLink,
  FileDown,
  LockKeyhole,
  Ruler,
  ShieldCheck,
  Shirt,
  Trash2,
} from 'lucide-react'
import { useApp } from './app-context'
import {
  Back,
  CheckBox,
  Fold,
  Measurement,
  Modal,
  Notice,
  PrivacyLink,
  Segments,
  UnitSwitch,
} from './ui'
import { distance, emptyDimensions, invalid, zoneHelp, zoneNames, zones } from './model'
import type { Profile, Zone } from './model'
import * as api from './api'

export function Privacy() {
  return (
    <div className="prose">
      <h3>This device</h3>
      <p>
        Your profile and saved comparisons live in this browser. Anyone with access to it may see
        them. Keep a garment image or a generated preview only if you choose to. We don’t save the
        original portrait in your closet.
      </p>
      <h3>Fit checks</h3>
      <p>
        PocketFit sends your measurements to its server to compare them. A scan also sends your
        approved crop for image processing. The original scan is kept temporarily for edits for up
        to 10 minutes. Keep faces, payment cards, IDs and private details out of view.
      </p>
      <h3>Optional style preview</h3>
      <p>
        Only a live preview sends photos to Clothsy. You must be at least 18, be the only person
        pictured and have permission to use both images. Clothsy may keep uploads for 35 days and
        review copies of the person, product and result for 90 days, including failed attempts.
        Result links expire after 24 hours. A style preview cannot establish physical fit.
      </p>
      <p>
        Clearing this device cannot remove provider copies. Contact{' '}
        <a href="mailto:support@fabricvton.com">Clothsy support</a> for early deletion. See{' '}
        <a href="https://clothsyai.fabricvton.com/tos" target="_blank" rel="noreferrer">
          developer terms <ExternalLink />
        </a>{' '}
        and{' '}
        <a href="https://clothsyai.fabricvton.com/docs/api/images" target="_blank" rel="noreferrer">
          upload retention <ExternalLink />
        </a>
        .
      </p>
      <p>
        Use Settings to clear this device. Removing your profile alone preserves your saved
        comparisons, including the numbers used for them.
      </p>
    </div>
  )
}

export function Guide() {
  return (
    <div className="prose">
      <img
        className="guide-picture"
        alt="A top laid flat with a rectangular scale target beside the shoulder"
        src="/samples/camp-scan.jpg"
      />
      <h3>Start with a flat top</h3>
      <p>
        Button or zip it up. Smooth the fabric without stretching it. Put it on a plain, contrasting
        surface, collar at the top and sleeves out.
      </p>
      <h3>Add a known size</h3>
      <p>
        Place a blank A4 sheet or a ruler-checked printed target beside the top. Keep a gap. Both
        must lie on the same flat surface, with all four corners visible. Small rectangles magnify
        errors. Never use an ID or payment card.
      </p>
      <a href="/pocketfit-target.pdf" className="link" target="_blank" rel="noreferrer">
        <FileDown />
        Print a 150 × 100 mm target
      </a>
      <h3>Stand directly above it</h3>
      <p>
        Use the main lens, even light and no zoom. Include the full garment. After scanning, check
        the corners and drag the measuring points into place.
      </p>
      <h3>Check the seams</h3>
      {zones.map((z) => (
        <p key={z}>
          <b>{zoneNames[z]}. </b>
          {zoneHelp[z]}
        </p>
      ))}
      <p className="fine">
        The estimates assume a flat surface. A fold, a tilted camera or the wrong reference can
        change the result. If in doubt, use a tape.
      </p>
    </div>
  )
}

function TapeGuide({ zone, body }: { zone: Zone; body: boolean }) {
  const { dialog } = useApp()
  const lines = {
    chest: 'M84 145 H236',
    shoulder: 'M88 53 H232',
    length: 'M191 36 V277',
    sleeve: 'M232 53 L301 111',
  }
  return (
    <aside className="tape-panel">
      {body && zone === 'chest' ? (
        <img
          className="portrait-strip"
          alt="Three illustrated adult shoppers"
          src="/samples/shoppers.webp"
        />
      ) : (
        <svg
          className="diagram"
          viewBox="0 0 320 300"
          role="img"
          aria-label={zoneNames[zone] + ' on a shirt'}
        >
          <path
            d="M128 34Q160 46 192 34L232 53 301 111 258 152 236 132 240 277Q160 283 80 277L84 132 62 152 19 111 88 53Z"
            fill="#fffdf6"
            stroke="#416c5c"
            strokeWidth="2"
          />
          <path
            d="M128 34Q160 78 192 34M118 39Q160 95 202 39M88 53Q106 97 84 132M232 53Q214 97 236 132M80 269Q160 275 240 269M25 105 68 146M295 105 252 146"
            fill="none"
            stroke="#98b1a4"
            strokeWidth="1.5"
          />
          <path
            d={lines[zone]}
            fill="none"
            stroke="#ad4f28"
            strokeWidth="4"
            strokeLinecap="round"
            strokeDasharray="5 5"
          />
        </svg>
      )}
      <div>
        <h3>{body && zone === 'chest' ? 'Measure around your chest' : zoneNames[zone]}</h3>
        <p>
          {body && zone === 'chest'
            ? 'Wrap the tape around the fullest part of your chest, under your arms. Keep it level, snug and comfortable. Breathe normally.'
            : body && zone === 'shoulder'
              ? 'Measure straight across your back between the two shoulder points.'
              : zoneHelp[zone]}
        </p>
        <button type="button" className="link" onClick={() => dialog('guide')}>
          <BookOpen />
          Measuring guide
        </button>
      </div>
    </aside>
  )
}

export function ProfileForm({ setup }: { setup: boolean }) {
  const { profile, unit, save, go, notify } = useApp()
  const initial: Profile = profile ?? {
    name: '',
    kind: 'body',
    preference: 'regular',
    measurements: emptyDimensions(),
  }
  const [value, setValue] = useState(initial)
  const [focus, setFocus] = useState<Zone>('chest')
  const [adult, setAdult] = useState(!!profile)
  const [consent, setConsent] = useState(!!profile)
  const [extra, setExtra] = useState(zones.slice(1).some((z) => initial.measurements[z] != null))
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const body = value.kind === 'body'
  const measurement = (z: Zone) => {
    const labels = {
      chest: body ? 'Chest circumference' : 'Flat chest width',
      shoulder: 'Shoulder width',
      length: body ? 'Preferred top length' : 'Body length',
      sleeve: body ? 'Preferred sleeve length' : 'Sleeve length',
    }
    return (
      <div key={z} onFocus={() => setFocus(z)}>
        <Measurement
          key={unit + value.kind + z}
          zone={z}
          body={body}
          required={z === 'chest'}
          label={labels[z]}
          value={value.measurements[z]}
          hint={
            z === 'chest'
              ? body
                ? 'All the way around, under your arms.'
                : 'Across the front only. Do not double it.'
              : undefined
          }
          placeholder={
            z === 'chest' ? 'e.g. ' + distance(body ? 96 : 53, unit).split(' ')[0] : undefined
          }
          onChange={(cm) =>
            setValue({ ...value, measurements: { ...value.measurements, [z]: cm } })
          }
        />
      </div>
    )
  }
  return (
    <div className="content narrow">
      <Back onClick={() => go('home')}>Home</Back>
      <div className="page-heading">
        <div>
          <h1>{profile ? 'My profile' : 'Set your fit profile'}</h1>
          <p>
            {profile
              ? 'Update what PocketFit compares against.'
              : 'Start with one measurement. No body photo required.'}
          </p>
        </div>
        <UnitSwitch />
      </div>
      <div className="split settings-grid">
        <form
          className="stack"
          onSubmit={async (e) => {
            e.preventDefault()
            if (invalid(value.measurements, body)) {
              setError('Check the measurement ranges before saving.')
              return
            }
            if (!consent || !adult) {
              setError('Confirm both choices to save a profile.')
              return
            }
            setBusy(true)
            const ok = await save({ profile: { ...value, name: value.name.trim() } })
            setBusy(false)
            if (ok) {
              go(setup ? 'scan' : 'home', true)
              notify(
                ok === 'temporary'
                  ? 'Using a temporary profile until this page closes.'
                  : 'Fit profile saved on this device.',
              )
            }
          }}
        >
          <section className="stack small-gap">
            <h3>Compare with</h3>
            <Segments
              label="Profile type"
              options={[
                [
                  'body',
                  <>
                    <Ruler />
                    My body
                  </>,
                ],
                [
                  'reference',
                  <>
                    <Shirt />A favourite top
                  </>,
                ],
              ]}
              value={value.kind}
              onChange={(kind) => {
                if (kind !== value.kind) {
                  setValue({
                    ...value,
                    kind,
                    measurements: initial.kind === kind ? initial.measurements : emptyDimensions(),
                  })
                  setFocus('chest')
                }
              }}
            />
          </section>
          {measurement('chest')}
          {body ? (
            <section className="stack small-gap">
              <h3>How do you like your tops?</h3>
              <Segments
                label="Fit preference"
                options={[
                  ['slim', 'Slim'],
                  ['regular', 'Regular'],
                  ['relaxed', 'Relaxed'],
                ]}
                value={value.preference}
                onChange={(preference) => setValue({ ...value, preference })}
              />
            </section>
          ) : (
            <p className="muted">
              We’ll compare flat measurements directly with your favourite top, without adding extra
              room.
            </p>
          )}
          <div className="extra-fields">
            <button
              type="button"
              className="link"
              aria-expanded={extra}
              onClick={() => setExtra(!extra)}
            >
              {extra ? '− Hide optional measurements' : '+ Add shoulder, length or sleeve'}
            </button>
            {extra && <div className="stack">{zones.slice(1).map(measurement)}</div>}
          </div>
          <label className="field">
            Nickname <span className="muted">· optional</span>
            <input
              type="text"
              maxLength={32}
              value={value.name}
              onChange={(e) => setValue({ ...value, name: e.target.value })}
              placeholder="For this device only"
            />
          </label>
          {!profile && (
            <div className="checks">
              <CheckBox required checked={adult} onChange={setAdult}>
                I’m 18 or older.
              </CheckBox>
              <CheckBox required checked={consent} onChange={setConsent}>
                Save this profile in my browser. I agree to send measurements to PocketFit for fit
                checks. Photos need a separate choice.
              </CheckBox>
            </div>
          )}
          <PrivacyLink />
          {error && <Notice tone="error">{error}</Notice>}
          <button className="btn primary full" disabled={busy}>
            {setup ? 'Save & scan' : 'Save profile'}
            {setup ? <ArrowRight /> : <Check />}
          </button>
          {profile && (
            <button type="button" className="link muted" onClick={() => go('settings')}>
              Manage saved data
            </button>
          )}
        </form>
        <TapeGuide zone={focus} body={body} />
      </div>
    </div>
  )
}

export function Settings() {
  const { profile, go, erase, save, notify, items, setDraft, setResult } = useApp()
  const [action, setAction] = useState<'everything' | 'profile' | null>(null)
  const [busy, setBusy] = useState(false)
  return (
    <div className="content reading">
      <Back onClick={() => go('home')}>Home</Back>
      <h1>Settings & privacy</h1>
      <div className="setting">
        <span>
          <b>Measurement units</b>
          <small>Saved values stay in centimetres.</small>
        </span>
        <UnitSwitch />
      </div>
      <div className="setting">
        <span>
          <b>Fit profile</b>
          <small>{profile ? profile.name || 'On this device' : 'No profile yet'}</small>
        </span>
        <button className="btn secondary small" onClick={() => go('profile')}>
          {profile ? 'Edit profile' : 'Set up'}
        </button>
      </div>
      <div className="setting">
        <span>
          <b>My closet</b>
          <small>{items.length} saved</small>
        </span>
        <button className="btn secondary small" onClick={() => go('closet')}>
          Open closet
        </button>
      </div>
      <Fold
        title={
          <span className="inline">
            <ShieldCheck />
            Photos and consent
          </span>
        }
      >
        <Privacy />
      </Fold>
      <Fold title="About PocketFit">
        <p>Made by Team Peach · Sanskar Tiwari and Shambhavi Patil.</p>
        <p>
          Fit ranges are provisional. The example garments and people are synthetic. Check a real
          garment with a tape before buying.
        </p>
        {import.meta.env.PROD && (
          <a className="link" target="_blank" rel="noreferrer" href="/notices.txt">
            Open-source notices <ExternalLink />
          </a>
        )}
      </Fold>
      <section className="section stack">
        <h2>Clear data</h2>
        <p className="muted">
          Anyone using this browser may see locally saved information. Removing a profile leaves
          past comparisons in your closet.
        </p>
        {profile && (
          <button className="link danger" onClick={() => setAction('profile')}>
            <Trash2 />
            Remove profile
          </button>
        )}
        <button className="link danger" onClick={() => setAction('everything')}>
          <Trash2 />
          Clear all PocketFit data
        </button>
      </section>
      {action && (
        <Modal
          title={action === 'profile' ? 'Remove your profile?' : 'Clear everything?'}
          close={() => setAction(null)}
        >
          <p>
            {action === 'profile'
              ? 'Delete the saved profile and your current scan. Existing closet comparisons keep the measurements used at the time.'
              : 'Your profile, current scan and all saved items will be removed from this browser. This cannot be undone.'}
          </p>
          <p className="inline fine">
            <LockKeyhole />
            This does not erase any copies held by Clothsy.
          </p>
          <div className="row end">
            <button className="btn secondary" onClick={() => setAction(null)}>
              Cancel
            </button>
            <button
              className="btn destructive"
              disabled={busy}
              onClick={async () => {
                setBusy(true)
                if (action === 'everything') await erase()
                else if (await save({ profile: null })) {
                  setDraft(null)
                  setResult(null)
                  await api
                    .clearSession()
                    .then(() => notify('Profile removed.'))
                    .catch(() =>
                      notify('Profile removed here. Temporary scans will expire on the server.'),
                    )
                }
                setBusy(false)
                setAction(null)
              }}
            >
              {action === 'profile' ? 'Remove profile' : 'Clear all'}
            </button>
          </div>
        </Modal>
      )}
    </div>
  )
}
