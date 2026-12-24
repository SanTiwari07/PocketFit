import { createRoot } from 'react-dom/client'
import { useCallback, useEffect, useRef, useState } from 'react'
import {
  Bookmark,
  BookOpen,
  Check,
  CircleUserRound,
  Home as House,
  Menu,
  ScanLine,
  Settings2,
  WifiOff,
  X,
} from 'lucide-react'
import { AppContext } from './app-context'
import type { AppState, DialogName, Screen } from './app-context'
import { Home } from './home'
import { Guide, Privacy, ProfileForm, Settings } from './profile'
import { Capture } from './capture'
import { Editor } from './editor'
import { ResultPage } from './result'
import { Closet, Compare, Item } from './closet'
import { Look } from './look'
import { tryOnGarments } from './garments'
import { Modal, Notice, Spinner } from './ui'
import { defaults, readLibrary, saveLibrary, wipeLibrary, StaleSnapshot } from './store'
import type { Library, Snapshot } from './store'
import { sampleProfiles } from './model'
import type { GarmentInput, Health, Result, SampleId } from './model'
import * as api from './api'
import './styles.css'

function screenFromURL(): Screen {
  const hash = location.hash.slice(1)
  return /^(?:home|profile|setup|scan|manual|edit|result|closet|settings|compare|(?:item|compare)\/[a-f0-9]{32}|look\/[a-z-]{1,40})$/.test(
    hash,
  )
    ? (hash as Screen)
    : 'home'
}

function Page({ state }: { state: AppState }) {
  const { screen, profile, draft, result, items, go } = state
  if (screen === 'home') return <Home />
  if (screen === 'settings') return <Settings />
  if (screen === 'setup' || screen === 'profile')
    return <ProfileForm key={screen} setup={screen === 'setup'} />
  if (screen === 'scan') return profile ? <Capture /> : <ProfileForm setup />
  if (screen === 'closet') return <Closet />
  if (screen.startsWith('item/')) {
    const item = items.find((i) => i.id === screen.slice(5))
    if (item) return <Item item={item} />
  }
  if (screen.startsWith('look/')) {
    const garment = tryOnGarments.find((g) => g.id === screen.slice(5))
    if (garment) return <Look garment={garment} />
  }
  if (screen === 'compare' || screen.startsWith('compare/'))
    return <Compare key={screen} first={screen.split('/')[1]} />
  if ((screen === 'edit' && draft?.scan) || (screen === 'manual' && draft))
    return <Editor key={screen + draft.scan?.id} input={draft} manual={screen === 'manual'} />
  if (screen === 'result' && result)
    return <ResultPage key={result.scan?.id ?? 'manual'} result={result} />
  return (
    <div className="content reading stack">
      <h1>That view has closed</h1>
      <p>
        Unsaved photos and fit checks are cleared when you reload. You can still find saved items in
        your closet.
      </p>
      <div className="row">
        <button className="btn primary" onClick={() => go('home', true)}>
          Home
        </button>
        <button className="btn secondary" onClick={() => go('closet', true)}>
          My closet
        </button>
      </div>
    </div>
  )
}

function Header({ state }: { state: AppState }) {
  const { screen, go, dialog, start, profile } = state
  const [menu, setMenu] = useState(false)
  const closet = ['closet', 'compare', 'item'].includes(screen.split('/')[0])
  const scan = ['setup', 'scan', 'edit', 'manual', 'result'].includes(screen)
  const page = (match: boolean) => (match ? 'page' : undefined)
  const first = profile?.name.trim()[0]
  return (
    <>
      <header className="site-header">
        <div className="header-inner">
          <button className="brand" aria-label="PocketFit home" onClick={() => go('home')}>
            <img alt="" width={38} height={38} src="/pocket.svg" />
            PocketFit
          </button>
          <nav className="desktop-nav" aria-label="Main navigation">
            <button aria-current={page(screen === 'home')} onClick={() => go('home')}>
              Home
            </button>
            <button aria-current={page(scan)} onClick={start}>
              Scan
            </button>
            <button aria-current={page(closet)} onClick={() => go('closet')}>
              My closet
            </button>
          </nav>
          <div className="header-actions">
            <button
              className="header-profile"
              aria-current={page(screen === 'profile')}
              onClick={() => go('profile')}
            >
              {first ? <span className="avatar">{first.toUpperCase()}</span> : <CircleUserRound />}
              <span>{profile?.name || 'My profile'}</span>
            </button>
            <button
              className="icon-btn desktop-settings"
              aria-label="Settings and privacy"
              onClick={() => go('settings')}
            >
              <Settings2 />
            </button>
            <button
              className="icon-btn mobile-menu"
              aria-label="Open menu"
              onClick={() => setMenu(true)}
            >
              <Menu />
            </button>
          </div>
        </div>
      </header>
      <nav aria-label="Mobile navigation" className="mobile-nav">
        <button aria-current={page(screen === 'home')} onClick={() => go('home')}>
          <House />
          Home
        </button>
        <button aria-current={page(scan)} onClick={start}>
          <ScanLine />
          Scan
        </button>
        <button aria-current={page(closet)} onClick={() => go('closet')}>
          <Bookmark />
          Closet
        </button>
        <button aria-current={page(screen === 'profile')} onClick={() => go('profile')}>
          <CircleUserRound />
          Profile
        </button>
      </nav>
      {menu && (
        <Modal title="PocketFit" close={() => setMenu(false)}>
          <div className="stack">
            <button
              className="link"
              onClick={() => {
                setMenu(false)
                dialog('guide')
              }}
            >
              <BookOpen />
              Measuring guide
            </button>
            <button
              className="link"
              onClick={() => {
                setMenu(false)
                go('settings')
              }}
            >
              <Settings2 />
              Settings & privacy
            </button>
          </div>
        </Modal>
      )}
    </>
  )
}

function App() {
  const [library, setLibrary] = useState<Snapshot>(defaults)
  const updates = useRef<BroadcastChannel | null>(null)
  const [ready, setReady] = useState(false)
  const [storageError, setStorageError] = useState(false)
  const [health, setHealth] = useState<Health | null>(null)
  const [screen, setScreen] = useState<Screen>(screenFromURL)
  const [modal, dialog] = useState<DialogName | null>(null)
  const [message, notify] = useState('')
  const [draft, setDraft] = useState<GarmentInput | null>(null)
  const [result, setResult] = useState<Result | null>(null)
  const [online, setOnline] = useState(navigator.onLine)
  const [loading, setLoading] = useState(false)
  const [sampleError, setSampleError] = useState('')
  const sampleRequest = useRef<AbortController | null>(null)
  const main = useRef<HTMLElement>(null)
  const refresh = useCallback(async () => {
    const status = await api.health().catch(() => null)
    setHealth(status)
    return status
  }, [])
  const navigate = useCallback((next: Screen) => {
    setScreen(next)
    dialog(null)
    setSampleError('')
    notify('')
    if (['home', 'closet', 'profile', 'setup', 'settings', 'scan'].includes(next)) {
      setDraft(null)
      setResult(null)
    }
    if (sampleRequest.current) {
      sampleRequest.current.abort()
      sampleRequest.current = null
      setLoading(false)
    }
  }, [])
  function go(next: Screen, replace = false) {
    const url = next === 'home' ? '/' : '/#' + next
    if (next !== screen || replace)
      window.history[replace ? 'replaceState' : 'pushState'](null, '', url)
    navigate(next)
    if (next === screen) window.scrollTo(0, 0)
  }
  useEffect(() => {
    void readLibrary()
      .then(setLibrary)
      .catch(() => setStorageError(true))
      .finally(() => setReady(true))
    void refresh()
    const reconnect = () => {
      setOnline(navigator.onLine)
      if (navigator.onLine) void refresh()
    }
    const back = () => navigate(screenFromURL())
    window.addEventListener('online', reconnect)
    window.addEventListener('offline', reconnect)
    window.addEventListener('popstate', back)
    window.addEventListener('hashchange', back)
    return () => {
      window.removeEventListener('online', reconnect)
      window.removeEventListener('offline', reconnect)
      window.removeEventListener('popstate', back)
      window.removeEventListener('hashchange', back)
    }
  }, [refresh, navigate])
  useEffect(() => {
    if (typeof BroadcastChannel === 'undefined') return
    const channel = new BroadcastChannel('pocketfit-library')
    updates.current = channel
    channel.onmessage = async (event) => {
      try {
        const latest = await readLibrary()
        setLibrary(latest)
        if (event.data === 'reset') {
          window.history.replaceState(null, '', '/')
          navigate('home')
          notify('Your data changed in another tab.')
        }
      } catch {
        setStorageError(true)
      }
    }
    return () => {
      channel.close()
      updates.current = null
    }
  }, [navigate])
  useEffect(() => {
    if (!ready) return
    document.title =
      (main.current?.querySelector('h1')?.innerText.replace(/\s+/g, ' ') || 'Check the fit') +
      ' · PocketFit'
    window.scrollTo(0, 0)
    main.current?.focus({ preventScroll: true })
  }, [screen, ready])
  useEffect(() => {
    if (!message) return
    const timer = setTimeout(() => notify(''), 4200)
    return () => clearTimeout(timer)
  }, [message])
  async function save(patch: Partial<Library>): Promise<boolean | 'temporary'> {
    try {
      const next = await saveLibrary(library, patch)
      setLibrary(next)
      updates.current?.postMessage('profile' in patch ? 'reset' : 'reload')
      setStorageError(false)
      return true
    } catch (error) {
      if (error instanceof StaleSnapshot) {
        await readLibrary()
          .then(setLibrary)
          .catch(() => setStorageError(true))
        go('home', true)
        notify('Another tab changed your data. Please try again.')
        return false
      }
      setStorageError(true)
      if (!patch.items && patch.profile !== null) {
        setLibrary({ ...library, ...patch })
        return 'temporary'
      }
      return false
    }
  }
  async function erase() {
    try {
      setLibrary(await wipeLibrary())
      updates.current?.postMessage('reset')
      setStorageError(false)
    } catch {
      setStorageError(true)
      notify('Could not clear browser storage. Check your browser permissions.')
      return
    }
    go('home', true)
    const cleared = await api
      .clearSession()
      .then(() => true)
      .catch(() => false)
    setHealth(null)
    void refresh()
    notify(
      cleared
        ? 'PocketFit data cleared.'
        : 'Device cleared. Temporary server data will expire automatically.',
    )
  }
  async function sample(id: SampleId) {
    if (loading) return
    const abort = new AbortController()
    sampleRequest.current = abort
    setLoading(true)
    setSampleError('')
    const asset = `/samples/${id}-scan.jpg`
    try {
      const file = await (await fetch(asset, { signal: abort.signal })).blob()
      const analysis = await api.scan(file, 'top', 'target', undefined, abort.signal)
      if (abort.signal.aborted) return
      const profile = result?.sample ? result.profile : sampleProfiles[0]
      setDraft({
        profile,
        category: 'top',
        reference: 'target',
        sample: id,
        photo: asset,
        scan: analysis,
      })
      setResult(null)
      sampleRequest.current = null
      setLoading(false)
      go('edit')
    } catch (e) {
      if (!abort.signal.aborted) setSampleError(api.reason(e))
    } finally {
      if (sampleRequest.current === abort) {
        sampleRequest.current = null
        setLoading(false)
      }
    }
  }
  const state: AppState = {
    ...library,
    screen,
    online,
    health,
    draft,
    result,
    go,
    dialog,
    sample,
    start: () => go(library.profile ? 'scan' : 'setup'),
    setDraft,
    setResult,
    save,
    erase,
    refresh,
    notify,
  }
  return (
    <AppContext.Provider value={state}>
      <a
        className="skip-link"
        href="#main-content"
        onClick={(e) => {
          e.preventDefault()
          main.current?.focus()
        }}
      >
        Skip to content
      </a>
      <Header state={state} />
      <main id="main-content" tabIndex={-1} ref={main}>
        {!online && (
          <div className="banner">
            <WifiOff />
            Offline · Saved items are available on this device.
          </div>
        )}
        {storageError && (
          <div className="status-wrap">
            <Notice tone="error">
              Browser storage unavailable. Profiles are temporary and the closet can’t save changes.
            </Notice>
          </div>
        )}
        {ready ? (
          <Page state={state} />
        ) : (
          <div className="content">
            <Spinner label="Opening PocketFit" />
          </div>
        )}
      </main>
      <footer className="footer">
        <span>
          PocketFit <span>by Team Peach</span>
        </span>
        <div>
          <button className="link" onClick={() => dialog('guide')}>
            Measuring guide
          </button>
          <button className="link" onClick={() => go('settings')}>
            Settings & privacy
          </button>
        </div>
      </footer>
      {modal === 'guide' && (
        <Modal title="Measuring guide" close={() => dialog(null)}>
          <Guide />
        </Modal>
      )}
      {modal === 'privacy' && (
        <Modal title="How we handle your data" close={() => dialog(null)}>
          <Privacy />
        </Modal>
      )}
      {loading && (
        <Modal
          title="Measuring sample"
          close={() => {
            sampleRequest.current?.abort()
            setLoading(false)
          }}
        >
          <Spinner label="Checking the reference and garment edges" />
        </Modal>
      )}
      {sampleError && (
        <Modal title="Sample scan unavailable" close={() => setSampleError('')}>
          <Notice tone="error">{sampleError}</Notice>
          <button className="btn secondary" onClick={() => setSampleError('')}>
            Back
          </button>
        </Modal>
      )}
      {message && (
        <div className="toast" role="status">
          <Check />
          {message}
          <button className="icon-btn" aria-label="Dismiss message" onClick={() => notify('')}>
            <X />
          </button>
        </div>
      )}
    </AppContext.Provider>
  )
}

createRoot(document.getElementById('root')!).render(<App />)
if (import.meta.env.PROD && 'serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    void navigator.serviceWorker.register('/sw.js').catch(() => {})
  })
}
