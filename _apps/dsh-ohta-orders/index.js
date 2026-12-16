import { spawn } from 'node:child_process'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const PACKAGE_DIR = dirname(fileURLToPath(import.meta.url))
const DEFAULT_EXE = resolve(PACKAGE_DIR, '..', 'OhtaTeams_Rust', 'bin', 'cli-anything-ohta-teams.exe')
const ROUTE_PATH = '/ohta-orders/api/orders'

const DEFAULTS = {
  exePath: '',
  limit: 800,
  cacheSeconds: 45,
  timeoutMs: 90000,
}

export const inject = ['webServer']

function count(value, fallback, min, max) {
  const n = Number(value)
  if (!Number.isFinite(n)) return fallback
  return Math.min(max, Math.max(min, Math.round(n)))
}

function sameOrigin(request) {
  const origin = request.headers.get('origin')
  const host = request.headers.get('host')
  if (!origin || !host) return true
  try {
    return new URL(origin).host === host
  } catch {
    return false
  }
}

function reply(body, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      'content-type': 'application/json; charset=utf-8',
      'cache-control': 'no-store',
    },
  })
}

export function apply(ctx, config) {
  const options = config ?? {}
  const exePath = typeof options.exePath === 'string' && options.exePath.trim() !== ''
    ? resolve(options.exePath.trim())
    : DEFAULT_EXE
  const limit = count(options.limit, DEFAULTS.limit, 1, 5000)
  const cacheMs = count(options.cacheSeconds, DEFAULTS.cacheSeconds, 0, 3600) * 1000
  const timeoutMs = count(options.timeoutMs, DEFAULTS.timeoutMs, 5000, 600000)

  const cache = new Map()
  const inflight = new Map()

  const runCli = (all, wanted) => new Promise((resolveRun) => {
    const args = ['orders', 'list', '--json', '--limit', String(wanted)]
    if (all) args.push('--all')

    let child
    try {
      child = spawn(exePath, args, {
        cwd: dirname(exePath),
        windowsHide: true,
        stdio: ['ignore', 'pipe', 'pipe'],
      })
    } catch (error) {
      resolveRun({ ok: false, error: `Không chạy được CLI: ${error instanceof Error ? error.message : String(error)}` })
      return
    }

    let stdout = ''
    let stderr = ''
    let settled = false
    const finish = (value) => {
      if (settled) return
      settled = true
      clearTimeout(timer)
      resolveRun(value)
    }
    const timer = setTimeout(() => {
      try {
        child.kill()
      } catch {
      }
      finish({ ok: false, error: `CLI quá ${Math.round(timeoutMs / 1000)} giây chưa trả kết quả.` })
    }, timeoutMs)

    child.stdout.setEncoding('utf8')
    child.stderr.setEncoding('utf8')
    child.stdout.on('data', (chunk) => {
      stdout += chunk
    })
    child.stderr.on('data', (chunk) => {
      stderr += chunk
    })
    child.on('error', (error) => {
      const hint = error.code === 'ENOENT' ? `Không thấy tệp: ${exePath}` : error.message
      finish({ ok: false, error: `Không chạy được CLI: ${hint}` })
    })
    child.on('close', (code) => {
      if (stdout.trim() === '') {
        finish({ ok: false, error: stderr.trim() || `CLI kết thúc với mã ${code} và không in gì.` })
        return
      }
      let parsed
      try {
        parsed = JSON.parse(stdout)
      } catch {
        finish({ ok: false, error: `CLI in ra không phải JSON hợp lệ: ${stdout.slice(0, 300)}` })
        return
      }
      if (parsed?.ok === true) {
        finish({ ok: true, data: parsed.data })
        return
      }
      finish({ ok: false, error: String(parsed?.error ?? 'CLI báo lỗi không rõ.') })
    })
  })

  const loadOrders = async (all, wanted, refresh) => {
    const key = `${all ? 1 : 0}:${wanted}`
    const hit = cache.get(key)
    if (!refresh && hit !== undefined && Date.now() - hit.at < cacheMs) return hit.data
    const pending = inflight.get(key)
    if (pending !== undefined) return pending

    const run = runCli(all, wanted).then((result) => {
      inflight.delete(key)
      if (!result.ok) return result
      const data = result.data ?? {}
      const payload = {
        source: String(data.source ?? ''),
        total: Number(data.total ?? 0),
        matched: Number(data.matched ?? 0),
        items: Array.isArray(data.items) ? data.items : [],
        all,
        limit: wanted,
        fetchedAt: new Date().toISOString(),
      }
      cache.set(key, { at: Date.now(), data: { ok: true, data: payload } })
      return { ok: true, data: payload }
    })
    inflight.set(key, run)
    return run
  }

  const resource = async (request) => {
    if (request.method !== 'GET' && request.method !== 'HEAD') {
      return reply({ ok: false, error: 'Chỉ hỗ trợ GET.' }, 405)
    }
    if (!sameOrigin(request)) return reply({ ok: false, error: 'Cross-origin request bị từ chối.' }, 403)

    const url = new URL(request.url)
    const all = url.searchParams.get('all') === '1'
    const refresh = url.searchParams.get('refresh') === '1'
    const wanted = count(url.searchParams.get('limit'), limit, 1, 5000)

    const result = await loadOrders(all, wanted, refresh)
    if (!result.ok) {
      return reply({ ok: false, error: result.error, exePath })
    }
    return reply(result)
  }

  ctx.effect(() => ctx.webServer.register({
    kind: 'exact',
    path: ROUTE_PATH,
    resource,
  }), 'ohta-orders: orders route')
}
