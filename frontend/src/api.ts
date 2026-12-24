import { dataUrl } from './images'
import { fitInput } from './model'
import type {
  Category,
  Fit,
  Garment,
  Geometry,
  Health,
  Job,
  Profile,
  Reference,
  Scan,
} from './model'

export class ApiError extends Error {
  constructor(
    message: string,
    public code: string,
    public status: number,
  ) {
    super(message)
  }
}

export const reason = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Could not finish that step. Please try again.'

async function request<T>(path: string, init: RequestInit = {}, timeout = 30000): Promise<T> {
  const controller = new AbortController()
  const cancel = () => controller.abort()
  if (init.signal?.aborted) cancel()
  init.signal?.addEventListener('abort', cancel, { once: true })
  const timer = setTimeout(cancel, timeout)
  try {
    const response = await fetch('/api/' + path, {
      ...init,
      cache: 'no-store',
      credentials: 'same-origin',
      signal: controller.signal,
    })
    if (response.ok && response.status === 204) return undefined as T
    const data = await response.json().catch(() => null)
    if (!response.ok || data == null) {
      throw new ApiError(
        data?.message || 'The fit service is unavailable. Try again when connected.',
        data?.code || 'server',
        response.status,
      )
    }
    return data as T
  } catch (e) {
    if (e instanceof ApiError) throw e
    if (controller.signal.aborted)
      throw new ApiError(
        'The request timed out. Check the connection before trying again.',
        'timeout',
        0,
      )
    throw new ApiError(
      'Can’t reach PocketFit. Connect to the fit service and try again.',
      'offline',
      0,
    )
  } finally {
    clearTimeout(timer)
    init.signal?.removeEventListener('abort', cancel)
  }
}
const post = (data: unknown): RequestInit => ({
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify(data),
})
export const health = () => request<Health>('health', {}, 6000)
export const clearSession = () => request<void>('session', { method: 'DELETE' }, 7000)
export function scan(
  file: Blob,
  category: Category,
  reference: Reference,
  tilt?: number,
  signal?: AbortSignal,
) {
  const body = new FormData()
  body.set('category', category)
  body.set('reference', reference)
  body.set('consent', 'true')
  if (tilt != null) body.set('tilt', String(Math.round(tilt)))
  body.set('file', file, 'garment.jpg')
  return request<Scan>('garment/measure', { method: 'POST', body, signal }, 45000)
}
export const correct = (id: string, edits: Geometry, signal?: AbortSignal) =>
  request<Scan>('garment/remeasure', { ...post({ id, ...edits }), signal }, 45000)
export const checkFit = (profile: Profile, garment: Garment, signal?: AbortSignal) =>
  request<Fit>('fit', { ...post(fitInput(profile, garment)), signal })
export async function preview(
  category: Category,
  cutout: string,
  person: Blob | undefined,
  cache: boolean,
  code: string,
  title: string,
  signal: AbortSignal,
) {
  const body = new FormData()
  body.set('category', category)
  body.set('consent', 'true')
  body.set('cache', String(cache))
  body.set('garment', await (await fetch(cutout, { signal })).blob(), 'garment.jpg')
  if (person) body.set('person', person, 'portrait.jpg')
  if (code) body.set('access_code', code)
  if (title.trim()) body.set('title', title.trim())
  return request<Job>('tryon', { method: 'POST', body, signal }, 60000)
}
// Keep the finished image in the page, so it can still be saved after the server copy expires.
export async function keepImage(job: Job, signal: AbortSignal): Promise<Job> {
  if (job.status !== 'success' || job.mode === 'mock' || !job.image) return job
  try {
    const response = await fetch(job.image, {
      cache: 'no-store',
      credentials: 'same-origin',
      signal,
    })
    if (!response.ok) return job
    return { ...job, image: await dataUrl(await response.blob()) }
  } catch {
    return job
  }
}
export const jobStatus = (id: string, signal: AbortSignal) =>
  request<Job>('tryon/' + encodeURIComponent(id), { signal })
