import { createContext, useContext } from 'react'
import type { GarmentInput, Health, Result, SampleId, Unit } from './model'
import type { Library } from './store'

export type Screen =
  | 'home'
  | 'profile'
  | 'setup'
  | 'scan'
  | 'manual'
  | 'edit'
  | 'result'
  | 'closet'
  | 'compare'
  | 'settings'
  | `item/${string}`
  | `look/${string}`
  | `compare/${string}`
export type DialogName = 'guide' | 'privacy' | 'samples'
export interface AppState extends Library {
  screen: Screen
  online: boolean
  health: Health | null
  unit: Unit
  draft: GarmentInput | null
  result: Result | null
  go: (screen: Screen, replace?: boolean) => void
  dialog: (name: DialogName | null) => void
  start: () => void
  sample: (id: SampleId) => void
  save: (patch: Partial<Library>) => Promise<boolean | 'temporary'>
  erase: () => Promise<void>
  setDraft: (input: GarmentInput | null) => void
  setResult: (result: Result | null) => void
  refresh: () => Promise<Health | null>
  notify: (text: string) => void
}
export const AppContext = createContext<AppState | null>(null)
export function useApp() {
  const value = useContext(AppContext)
  if (!value) throw new Error('Missing app context')
  return value
}
