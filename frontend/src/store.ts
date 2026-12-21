import { createStore, get, set, update } from 'idb-keyval'
import type { Profile, SavedItem, Unit } from './model'

export interface Library {
  unit: Unit
  profile: Profile | null
  items: SavedItem[]
}
export interface Snapshot extends Library {
  revision?: string
}
export class StaleSnapshot extends Error {}
const localStore = createStore('pocketfit', 'closet')
export const defaults = (): Library => ({
  unit: /-(US|LR|MM)$/i.test(navigator.language) ? 'in' : 'cm',
  profile: null,
  items: [],
})
export const makeId = () =>
  Array.from(crypto.getRandomValues(new Uint8Array(16)), (n) =>
    n.toString(16).padStart(2, '0'),
  ).join('')
const key = 'library-v1'
export const readLibrary = async (): Promise<Snapshot> =>
  (await get<Snapshot>(key, localStore)) ?? defaults()

// The read and write share a transaction. A stale tab must never restore a
// deleted portrait, even if its cross-tab notification has not arrived yet.
export async function saveLibrary(previous: Snapshot, patch: Partial<Library>) {
  const next = { ...previous, ...patch, revision: makeId() }
  await update<Snapshot>(
    key,
    (current) => {
      if (current?.revision !== previous.revision) throw new StaleSnapshot()
      return next
    },
    localStore,
  )
  return next
}

export async function wipeLibrary() {
  const empty = { ...defaults(), revision: makeId() }
  await set(key, empty, localStore)
  return empty
}
