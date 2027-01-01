// Fenestra desktop → control-plane bridge.
// Every call goes to fenestra-desktop, which proxies to the user's policy
// broker over the user's own Unix socket. The token is injected per boot.
const TOKEN = (document.querySelector('meta[name="fenestra-token"]') as HTMLMetaElement | null)?.content ?? ''
const H = { 'content-type': 'application/json', 'x-fenestra-token': TOKEN }

export type Preview = {
  catalogue_version: number
  max_risk: string
  requires_approval: number
  commands: { command: { id: string; risk: string; summary: string }; fcl: string; decision: any; data_flow: string[] }[]
}
export type ExecResult = { index: number; fcl: string; state: string; risk: string; summary?: string; data?: any; refs?: Record<string, any>; error?: string; recovery?: string }
export type ExecResponse = { ok: boolean; fcl?: string; preview?: Preview; execution?: { results: ExecResult[]; all_completed: boolean }; needs_approval?: number; errors?: string }

export class BrokerUnavailable extends Error {}

async function post<T = any>(url: string, body: any): Promise<T> {
  let r: Response
  try {
    r = await fetch(url, { method: 'POST', headers: H, body: JSON.stringify(body) })
  } catch (e: any) {
    throw new BrokerUnavailable('The Fenestra desktop server is not reachable. ' + (e?.message ?? ''))
  }
  const j = await r.json().catch(() => ({}))
  if (r.status === 403) throw new BrokerUnavailable('Session token rejected; reload the desktop.')
  return j as T
}
async function get<T = any>(url: string): Promise<T> {
  let r: Response
  try { r = await fetch(url, { headers: H }) } catch (e: any) { throw new BrokerUnavailable('The Fenestra desktop server is not reachable. ' + (e?.message ?? '')) }
  return await r.json().catch(() => ({})) as T
}

export const api = {
  token: TOKEN,
  health: () => get<{ product: string; version: string }>('/api/health'),
  plan: (goal: string) => post<any>('/api/plan', { goal }),
  fcl: (fcl: string) => post<any>('/api/fcl', { fcl }),
  execute: (fcl: string, approve = false, continueOnError = false) => post<ExecResponse>('/api/execute', { fcl, approve, continue_on_error: continueOnError }),
  /** Broker admin calls come back as {ok, result} or {ok:false, error}; unwrap them. */
  proxy: async (method: string, params: any = {}): Promise<any> => {
    const j = await post<any>('/api/proxy', { method, params })
    if (j && j.ok === false) throw new Error(j.errors || j.error || `${method} failed`)
    return j && Object.prototype.hasOwnProperty.call(j, 'result') ? j.result : j
  },
  catalogue: () => get<any>('/api/catalogue'),
}

/** Run a read-only FCL line and return its data, or throw a readable error. */
export async function query<T = any>(fcl: string): Promise<T> {
  const r = await api.execute(fcl, false, false)
  if (!r.ok && r.errors) throw new Error(r.errors)
  const res = r.execution?.results?.[0]
  if (!res) throw new Error('no result')
  if (res.state !== 'completed') throw new Error(res.error ?? res.state)
  return res.data as T
}

export function riskLabel(r: string | undefined): string {
  return r ?? '?'
}
export function decisionLabel(d: any): { text: string; tone: 'ok' | 'warn' | 'bad' } {
  const kind = typeof d?.decision === 'string' ? d.decision : ''
  if (kind === 'allowed') return { text: 'Allowed under your grant', tone: 'ok' }
  if (kind === 'needs_approval') return { text: d.os_authorization ? 'Needs your approval + OS authorization' : 'Needs your approval', tone: 'warn' }
  if (kind === 'denied') {
    const r = d.reason
    const why = typeof r === 'string' ? r.replace(/_/g, ' ') : Object.keys(r ?? {})[0]?.replace(/_/g, ' ') ?? ''
    return { text: 'Denied: ' + why, tone: 'bad' }
  }
  return { text: JSON.stringify(d), tone: 'warn' }
}

export function fmtBytes(n: number | null | undefined): string {
  if (n == null) return '—'
  if (n < 1024) return `${n} B`
  if (n < 1048576) return `${(n / 1024).toFixed(1)} KB`
  if (n < 1073741824) return `${(n / 1048576).toFixed(1)} MB`
  return `${(n / 1073741824).toFixed(2)} GB`
}
