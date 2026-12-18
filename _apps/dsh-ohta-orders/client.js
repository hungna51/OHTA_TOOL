window.__ModuleLoader__.load({
  id: '@local/ohta-orders',
  factory(require) {
    const React = require('react')
    const h = React.createElement
    const NS = 'ohtaOrders'
    const ENDPOINT = '/ohta-orders/api/orders'
    const MAX_ROWS = 400

    const EN = {
      'nav.title': 'Team orders',
      title: 'Team orders',
      subtitle: 'The Microsoft Teams order list, read through Microsoft Graph.',
      search: 'Search code, title, assignee…',
      filterAll: 'All',
      filterOverdue: 'Overdue',
      filterQuestion: 'Question',
      filterCheck: 'Checking',
      filterDoing: 'In progress',
      filterOther: 'Not started / other',
      includeDone: 'Include finished',
      refresh: 'Refresh',
      retry: 'Retry',
      loading: 'Loading orders…',
      empty: 'No order matches this search.',
      errorTitle: 'Could not load orders',
      errorHint: 'Sign in to Microsoft 365 in OhtaTeams, then retry. The Host runs cli-anything-ohta-teams orders list to read the list.',
      colOrder: 'Order',
      colStatus: 'Status',
      colDue: 'Due',
      colOwner: 'Assigned',
      colCheck: 'Checker',
      colFiles: 'Files',
      colChat: 'Chat',
      unassigned: 'No due date',
      openInTeams: 'Open in Teams',
      metaShown: 'shown',
      metaSource: 'source',
      pinned: 'pinned',
      rowsLimit: 'Only the first 400 matching orders are shown.',
      notAvailable: '—',
      yes: 'Yes',
    }

    const VI = {
      'nav.title': 'Đơn hàng Teams',
      title: 'Đơn hàng Teams',
      subtitle: 'Danh sách đơn trên Microsoft Teams, đọc qua Microsoft Graph.',
      search: 'Tìm mã, tên đơn, người làm…',
      filterAll: 'Tất cả',
      filterOverdue: 'Quá hạn',
      filterQuestion: 'Câu hỏi',
      filterCheck: 'Đang check',
      filterDoing: 'Đang triển khai',
      filterOther: 'Chưa triển khai / khác',
      includeDone: 'Xem cả đơn xong',
      refresh: 'Làm mới',
      retry: 'Thử lại',
      loading: 'Đang tải đơn…',
      empty: 'Không có đơn nào khớp.',
      errorTitle: 'Không tải được danh sách đơn',
      errorHint: 'Đăng nhập Microsoft 365 trong OhtaTeams rồi thử lại. Host chạy cli-anything-ohta-teams orders list để đọc danh sách.',
      colOrder: 'Đơn',
      colStatus: 'Trạng thái',
      colDue: 'Hạn',
      colOwner: 'Triển khai',
      colCheck: 'Check',
      colFiles: 'Tệp',
      colChat: 'Chat',
      unassigned: 'Chưa gán hạn',
      openInTeams: 'Mở trong Teams',
      metaShown: 'đơn hiện',
      metaSource: 'nguồn',
      pinned: 'ghim',
      rowsLimit: 'Chỉ hiển thị 400 đơn khớp đầu tiên.',
      notAvailable: '—',
      yes: 'Có',
    }

    const CSS = `
.oo-page{--oo-inset:clamp(24px,4vw,48px);height:100%;box-sizing:border-box;overflow-y:auto;padding:28px var(--oo-inset) 48px;display:flex;flex-direction:column;align-items:center;gap:18px;color:var(--dsw-alias-label-primary)}
@media (max-width:767px){.oo-page{--oo-inset:20px}}
html[data-platform='darwin'] .oo-page{padding-top:calc(28px + var(--dsh-frame-top-clearance,0px))}
.oo-page>*{width:100%;max-width:960px;flex:none}
.oo-head{display:flex;flex-wrap:wrap;align-items:flex-start;justify-content:space-between;gap:16px}
.oo-title{margin:0;font-size:20px;line-height:28px;font-weight:500}
.oo-sub{margin:4px 0 0;font-size:13px;line-height:20px;color:var(--dsw-alias-label-secondary)}
.oo-head-actions{display:flex;align-items:center;gap:8px}
.oo-btn{display:inline-flex;align-items:center;gap:6px;height:32px;padding:0 12px;border:.5px solid var(--dsw-alias-border-l2);border-radius:var(--dsw-radius-md,8px);background:var(--dsw-alias-bg-layer-1);color:var(--dsw-alias-label-primary);font:inherit;font-size:13px;cursor:pointer}
.oo-btn:disabled{opacity:.5;cursor:default}
.oo-btn:focus-visible{outline:2px solid var(--dsw-alias-brand-primary);outline-offset:2px}
@media (hover:hover){.oo-btn:hover:not(:disabled){background:var(--dsw-alias-bg-layer-2)}}
.oo-toolbar{display:flex;flex-wrap:wrap;align-items:center;gap:12px}
.oo-search{position:relative;flex:1 1 240px;min-width:180px}
.oo-search input{width:100%;height:34px;box-sizing:border-box;padding:0 10px 0 30px;border:.5px solid var(--dsw-alias-border-l2);border-radius:var(--dsw-radius-md,8px);background:var(--dsw-alias-bg-layer-1);font:inherit;font-size:13px;color:var(--dsw-alias-label-primary)}
.oo-search input::placeholder{color:var(--dsw-alias-label-secondary)}
.oo-search input:focus{outline:none;border-color:var(--dsw-alias-brand-primary);box-shadow:inset 0 0 0 .5px var(--dsw-alias-brand-primary)}
@media (pointer:coarse){.oo-search input{font-size:16px}}
.oo-search svg{position:absolute;left:9px;top:50%;transform:translateY(-50%);color:var(--dsw-alias-label-secondary);pointer-events:none}
.oo-check{display:inline-flex;align-items:center;gap:6px;font-size:13px;color:var(--dsw-alias-label-secondary);cursor:pointer;user-select:none}
.oo-check input{accent-color:var(--dsw-alias-brand-primary)}
.oo-chips{display:flex;flex-wrap:wrap;gap:6px;margin-top:-6px}
.oo-chip{display:inline-flex;align-items:center;gap:6px;height:26px;padding:0 10px;border:.5px solid var(--dsw-alias-border-l1);border-radius:999px;background:var(--dsw-alias-bg-layer-1);color:var(--dsw-alias-label-secondary);font:inherit;font-size:12px;cursor:pointer}
.oo-chip[data-active='1']{background:var(--dsw-alias-label-primary);border-color:var(--dsw-alias-label-primary);color:var(--dsw-alias-bg-base)}
.oo-chip:focus-visible{outline:2px solid var(--dsw-alias-brand-primary);outline-offset:2px}
.oo-chip-count{font-variant-numeric:tabular-nums;opacity:.7}
.oo-meta{display:flex;flex-wrap:wrap;gap:2px 12px;font-size:12px;line-height:18px;color:var(--dsw-alias-label-secondary)}
.oo-meta strong{font-weight:600;color:var(--dsw-alias-label-primary);font-variant-numeric:tabular-nums}
.oo-tablewrap{margin-top:2px;border:.5px solid var(--dsw-alias-border-l1);border-radius:var(--dsw-radius-lg,12px);overflow:auto;background:var(--dsw-alias-bg-base)}
.oo-table{width:100%;min-width:720px;border-collapse:collapse;font-size:13px;line-height:18px}
.oo-table th{position:sticky;top:0;z-index:1;padding:8px 10px;border-bottom:.5px solid var(--dsw-alias-border-l2);background:var(--dsw-alias-bg-layer-1);color:var(--dsw-alias-label-secondary);font-weight:500;text-align:left;white-space:nowrap}
.oo-table td{padding:8px 10px;border-bottom:.5px solid var(--dsw-alias-border-l1);vertical-align:top}
.oo-table tr:last-child td{border-bottom:0}
.oo-group td{padding:6px 10px;background:var(--dsw-alias-bg-layer-1);color:var(--dsw-alias-label-secondary);font-size:12px}
.oo-group button{display:inline-flex;align-items:center;gap:6px;padding:0;border:0;background:none;font:inherit;font-size:12px;color:inherit;cursor:pointer}
.oo-group button:focus-visible{outline:2px solid var(--dsw-alias-brand-primary);outline-offset:2px}
.oo-row{cursor:pointer}
.oo-row[data-accent='error'] td:first-child{box-shadow:inset 3px 0 0 var(--dsw-alias-state-error-primary)}
.oo-row[data-accent='warn'] td:first-child{box-shadow:inset 3px 0 0 var(--dsw-alias-state-warn-primary)}
.oo-row[data-accent='info'] td:first-child{box-shadow:inset 3px 0 0 var(--dsw-alias-brand-primary)}
@media (hover:hover){.oo-row:hover td{background:var(--dsw-alias-bg-layer-1)}}
.oo-row:focus-visible{outline:2px solid var(--dsw-alias-brand-primary);outline-offset:-2px}
.oo-code{display:block;font-weight:600;color:var(--dsw-alias-label-primary)}
.oo-row a.oo-open{color:inherit;text-decoration:none}
.oo-row a.oo-open:focus-visible{outline:2px solid var(--dsw-alias-brand-primary);outline-offset:2px;border-radius:2px}
.oo-subtle{color:var(--dsw-alias-label-secondary);font-size:12px}
.oo-tags{display:flex;flex-wrap:wrap;gap:4px}
.oo-tag{display:inline-flex;align-items:center;height:20px;padding:0 7px;border-radius:999px;font-size:11px;line-height:1;white-space:nowrap;background:var(--dsw-alias-bg-layer-2);color:var(--dsw-alias-label-secondary)}
.oo-tag[data-tone='error']{background:color-mix(in srgb,var(--dsw-alias-state-error-primary) 14%,transparent);color:var(--dsw-alias-state-error-primary)}
.oo-tag[data-tone='warn']{background:color-mix(in srgb,var(--dsw-alias-state-warn-primary) 16%,transparent);color:var(--dsw-alias-state-warn-primary)}
.oo-tag[data-tone='info']{background:color-mix(in srgb,var(--dsw-alias-brand-primary) 12%,transparent);color:var(--dsw-alias-brand-primary)}
.oo-tag[data-tone='success']{background:color-mix(in srgb,var(--dsw-alias-state-success-primary) 14%,transparent);color:var(--dsw-alias-state-success-primary)}
.oo-tag[data-tone='neutral']{background:var(--dsw-alias-bg-layer-2);color:var(--dsw-alias-label-secondary)}
.oo-due{white-space:nowrap;font-variant-numeric:tabular-nums}
.oo-due[data-overdue='1']{color:var(--dsw-alias-state-error-primary);font-weight:600}
.oo-people{max-width:220px}
.oo-error{padding:14px 16px;border:.5px solid color-mix(in srgb,var(--dsw-alias-state-error-primary) 40%,transparent);border-radius:var(--dsw-radius-lg,12px);background:color-mix(in srgb,var(--dsw-alias-state-error-primary) 8%,transparent);display:flex;flex-direction:column;align-items:flex-start;gap:8px}
.oo-error h2{margin:0;font-size:14px;line-height:20px;font-weight:600}
.oo-error p{margin:0;font-size:13px;line-height:20px;color:var(--dsw-alias-label-secondary);overflow-wrap:anywhere}
.oo-empty{padding:32px 12px;text-align:center;font-size:13px;color:var(--dsw-alias-label-secondary)}
.oo-foot{align-self:flex-start;font-size:12px;line-height:18px;color:var(--dsw-alias-label-secondary)}
`

    function boDau(value) {
      return String(value ?? '')
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .replace(/đ/g, 'd')
        .replace(/Đ/g, 'D')
        .toLowerCase()
    }

    function todayIso() {
      const now = new Date()
      const month = String(now.getMonth() + 1).padStart(2, '0')
      const day = String(now.getDate()).padStart(2, '0')
      return `${now.getFullYear()}-${month}-${day}`
    }

    function formatDate(value) {
      const [year, month, day] = String(value).split('-')
      if (!year || !month || !day) return value
      return `${day}/${month}/${year}`
    }

    function isOverdue(order, today) {
      return order.da_xong !== true && typeof order.han === 'string' && order.han !== '' && order.han < today
    }

    function categoryOf(order, today) {
      if (order.da_xong) return 'done'
      if (isOverdue(order, today)) return 'overdue'
      const status = boDau(order.trang_thai)
      if (status.includes('cau hoi')) return 'question'
      if (status.includes('dang check')) return 'check'
      if (status.includes('dang trien khai')) return 'doing'
      return 'other'
    }

    function accentOf(order, today) {
      const category = categoryOf(order, today)
      if (category === 'overdue' || category === 'question') return 'error'
      if (category === 'check') return 'warn'
      if (category === 'doing') return 'info'
      return 'none'
    }

    function toneOf(value) {
      const text = boDau(value)
      if (text.includes('cau hoi') || text.includes('stop') || text.includes('dang sua')) return 'error'
      if (text.includes('dang check')) return 'warn'
      if (text.includes('dang trien khai') || text.includes('da nhap gia') || text.includes('du lieu sua doi')) return 'info'
      if (text.includes('da hoan thanh')) return 'success'
      return 'neutral'
    }

    function statusTags(order) {
      const raw = String(order.trang_thai ?? '').trim()
      if (raw === '') {
        const jp = String(order.status_jp ?? '').trim()
        return jp === '' ? [] : [jp]
      }
      return raw.split(',').map(part => part.trim()).filter(Boolean)
    }

    function openOrder(order) {
      if (typeof order.web_url === 'string' && order.web_url !== '') {
        window.open(order.web_url, '_blank', 'noopener,noreferrer')
      }
    }

    function useTranslator(ctx) {
      const store = React.useMemo(() => ({
        subscribe: callback => ctx.locale.subscribe(callback),
        getSnapshot: () => ctx.locale.getSnapshot(),
      }), [ctx])
      React.useSyncExternalStore(store.subscribe, store.getSnapshot)
      return ctx.locale.bind(NS)
    }

    function SearchIcon() {
      return h('svg', { width: 14, height: 14, viewBox: '0 0 16 16', fill: 'none', 'aria-hidden': true },
        h('circle', { cx: 7, cy: 7, r: 4.5, stroke: 'currentColor', strokeWidth: 1.4 }),
        h('path', { d: 'M10.5 10.5 14 14', stroke: 'currentColor', strokeWidth: 1.4, strokeLinecap: 'round' }))
    }

    function RefreshIcon({ size = 14 }) {
      return h('svg', { width: size, height: size, viewBox: '0 0 16 16', fill: 'none', 'aria-hidden': true },
        h('path', {
          d: 'M13 8a5 5 0 1 1-1.6-3.68M13 2.6V6h-3.4',
          stroke: 'currentColor', strokeWidth: 1.4, strokeLinecap: 'round', strokeLinejoin: 'round',
        }))
    }

    function OrderRow({ order, today, t }) {
      const overdue = isOverdue(order, today)
      const tags = statusTags(order)
      const code = String(order.title ?? '').trim() || `#${order.id}`
      return h('tr', {
        className: 'oo-row',
        'data-accent': accentOf(order, today),
        title: t('openInTeams'),
        onClick: () => openOrder(order),
      },
        h('td', null,
          h('a', {
            className: 'oo-open',
            href: order.web_url || undefined,
            target: '_blank',
            rel: 'noopener noreferrer',
            onClick: event => event.stopPropagation(),
          }, h('span', { className: 'oo-code' }, code)),
          h('span', { className: 'oo-subtle' }, `#${order.id}${order.pinned ? ` · ${t('pinned')}` : ''}`)),
        h('td', null,
          tags.length === 0
            ? h('span', { className: 'oo-subtle' }, t('notAvailable'))
            : h('div', { className: 'oo-tags' }, tags.map((tag, index) =>
              h('span', { key: `${tag}-${index}`, className: 'oo-tag', 'data-tone': toneOf(tag) }, tag)))),
        h('td', null,
          h('span', { className: 'oo-due', 'data-overdue': overdue ? '1' : '0' },
            order.han ? formatDate(order.han) : t('notAvailable'))),
        h('td', { className: 'oo-people' }, order.trien_khai || h('span', { className: 'oo-subtle' }, t('notAvailable'))),
        h('td', { className: 'oo-people' }, order.check || h('span', { className: 'oo-subtle' }, t('notAvailable'))),
        h('td', null, order.co_tep ? t('yes') : h('span', { className: 'oo-subtle' }, t('notAvailable'))),
        h('td', null, order.so_chuoi_chat ? String(order.so_chuoi_chat) : h('span', { className: 'oo-subtle' }, t('notAvailable'))),
      )
    }

    function OrdersPage({ ctx }) {
      const t = useTranslator(ctx)
      const [query, setQuery] = React.useState('')
      const deferredQuery = React.useDeferredValue(query)
      const [filter, setFilter] = React.useState('all')
      const [includeDone, setIncludeDone] = React.useState(false)
      const [payload, setPayload] = React.useState(null)
      const [phase, setPhase] = React.useState('loading')
      const [error, setError] = React.useState('')
      const [tick, setTick] = React.useState(0)
      const [collapsed, setCollapsed] = React.useState({})
      const refreshRef = React.useRef(false)

      React.useEffect(() => {
        const controller = new AbortController()
        const refresh = refreshRef.current
        refreshRef.current = false
        setPhase('loading')
        setError('')
        const search = new URLSearchParams()
        if (includeDone) search.set('all', '1')
        if (refresh) search.set('refresh', '1')
        fetch(`${ENDPOINT}?${search.toString()}`, { signal: controller.signal, headers: { accept: 'application/json' } })
          .then(response => response.json())
          .then((body) => {
            if (!body || body.ok !== true) throw new Error(body && body.error ? String(body.error) : 'No result')
            setPayload(body.data)
            setPhase('ready')
          })
          .catch((reason) => {
            if (controller.signal.aborted) return
            setError(reason && reason.message ? reason.message : String(reason))
            setPhase('error')
          })
        return () => controller.abort()
      }, [includeDone, tick])

      const today = todayIso()
      const items = payload && Array.isArray(payload.items) ? payload.items : []
      const keyword = boDau(String(deferredQuery ?? '').trim())
      const searched = keyword === ''
        ? items
        : items.filter(order => boDau([
          order.title, order.id, order.trien_khai, order.check, order.trang_thai,
        ].join('\n')).includes(keyword))

      const counts = { all: searched.length, overdue: 0, question: 0, check: 0, doing: 0, other: 0 }
      for (const order of searched) {
        const category = categoryOf(order, today)
        if (category in counts) counts[category] += 1
      }

      const rows = filter === 'all' ? searched : searched.filter(order => categoryOf(order, today) === filter)
      const sorted = rows.slice().sort((a, b) => {
        const left = typeof a.han === 'string' ? a.han : ''
        const right = typeof b.han === 'string' ? b.han : ''
        if (left !== right) {
          if (left === '') return 1
          if (right === '') return -1
          return left < right ? -1 : 1
        }
        return String(a.title ?? '').localeCompare(String(b.title ?? ''))
      })

      const groups = []
      for (const order of sorted) {
        const key = typeof order.han === 'string' ? order.han : ''
        let group = groups[groups.length - 1]
        if (!group || group.key !== key) {
          group = { key, items: [] }
          groups.push(group)
        }
        group.items.push(order)
      }

      let rendered = 0
      const body = []
      for (const group of groups) {
        if (rendered >= MAX_ROWS) break
        const isCollapsed = collapsed[group.key] === true
        body.push(h('tr', { key: `g:${group.key || 'none'}`, className: 'oo-group' },
          h('td', { colSpan: 7 },
            h('button', {
              type: 'button',
              'aria-expanded': isCollapsed ? 'false' : 'true',
              onClick: () => setCollapsed(current => ({ ...current, [group.key]: !isCollapsed })),
            },
              h('span', { 'aria-hidden': true }, isCollapsed ? '▸' : '▾'),
              h('span', null, group.key === '' ? t('unassigned') : formatDate(group.key)),
              h('span', { className: 'oo-chip-count' }, String(group.items.length)),
            ))))
        if (isCollapsed) continue
        for (const order of group.items) {
          if (rendered >= MAX_ROWS) break
          body.push(h(OrderRow, { key: `o:${order.id}`, order, today, t }))
          rendered += 1
        }
      }

      const chips = [
        { id: 'all', label: t('filterAll'), count: counts.all },
        { id: 'overdue', label: t('filterOverdue'), count: counts.overdue },
        { id: 'question', label: t('filterQuestion'), count: counts.question },
        { id: 'check', label: t('filterCheck'), count: counts.check },
        { id: 'doing', label: t('filterDoing'), count: counts.doing },
        { id: 'other', label: t('filterOther'), count: counts.other },
      ]

      const meta = payload
        ? [
          h('span', { key: 'count' },
            h('strong', null, String(rows.length)),
            ` ${t('metaShown')} · `,
            h('strong', null, String(payload.matched)),
            ' / ',
            h('strong', null, String(payload.total))),
          payload.source ? h('span', { key: 'source' }, `${t('metaSource')}: ${payload.source}`) : null,
          payload.fetchedAt
            ? h('span', { key: 'time' }, new Date(payload.fetchedAt).toLocaleTimeString())
            : null,
          phase === 'loading' ? h('span', { key: 'loading' }, t('loading')) : null,
        ].filter(Boolean)
        : []

      return h('div', { className: 'oo-page' },
        h('style', null, CSS),
        h('header', { className: 'oo-head' },
          h('div', null,
            h('h1', { className: 'oo-title' }, t('title')),
            h('p', { className: 'oo-sub' }, t('subtitle'))),
          h('div', { className: 'oo-head-actions' },
            h('button', {
              type: 'button',
              className: 'oo-btn',
              disabled: phase === 'loading',
              onClick: () => {
                refreshRef.current = true
                setTick(value => value + 1)
              },
            },
              h(RefreshIcon, null),
              t('refresh')))),
        h('div', { className: 'oo-toolbar' },
          h('div', { className: 'oo-search' },
            h(SearchIcon, null),
            h('input', {
              type: 'search',
              value: query,
              placeholder: t('search'),
              'aria-label': t('search'),
              onChange: event => setQuery(event.target.value),
            })),
          h('label', { className: 'oo-check' },
            h('input', {
              type: 'checkbox',
              checked: includeDone,
              onChange: event => setIncludeDone(event.target.checked),
            }),
            t('includeDone'))),
        payload ? h('div', { className: 'oo-chips' }, chips.map(chip =>
          h('button', {
            key: chip.id,
            type: 'button',
            className: 'oo-chip',
            'data-active': filter === chip.id ? '1' : '0',
            'aria-pressed': filter === chip.id ? 'true' : 'false',
            onClick: () => setFilter(chip.id),
          },
            h('span', null, chip.label),
            h('span', { className: 'oo-chip-count' }, String(chip.count))))) : null,
        phase === 'error'
          ? h('div', { className: 'oo-error' },
            h('h2', null, t('errorTitle')),
            h('p', null, error),
            h('p', null, t('errorHint')),
            h('button', {
              type: 'button',
              className: 'oo-btn',
              onClick: () => {
                refreshRef.current = true
                setTick(value => value + 1)
              },
            }, t('retry')))
          : null,
        meta.length > 0 ? h('div', { className: 'oo-meta' }, meta) : null,
        phase === 'loading' && !payload
          ? h('div', { className: 'oo-empty' }, t('loading'))
          : phase === 'ready' && rows.length === 0
            ? h('div', { className: 'oo-empty' }, t('empty'))
            : rows.length > 0
              ? h('div', { className: 'oo-tablewrap' },
                h('table', { className: 'oo-table' },
                  h('thead', null,
                    h('tr', null,
                      h('th', null, t('colOrder')),
                      h('th', null, t('colStatus')),
                      h('th', null, t('colDue')),
                      h('th', null, t('colOwner')),
                      h('th', null, t('colCheck')),
                      h('th', null, t('colFiles')),
                      h('th', null, t('colChat')))),
                  h('tbody', null, body)))
              : null,
        rendered >= MAX_ROWS ? h('p', { className: 'oo-foot' }, t('rowsLimit')) : null,
      )
    }

    function PanelIcon({ size = 20 }) {
      return h('svg', {
        width: size, height: size, viewBox: '0 0 24 24', fill: 'none', 'aria-hidden': true,
        style: { display: 'block' },
      },
        h('path', {
          d: 'M6.5 3.5h11A1.5 1.5 0 0 1 19 5v15l-3.5-2-3.5 2-3.5-2L5 20V5a1.5 1.5 0 0 1 1.5-1.5Z',
          stroke: 'currentColor', strokeWidth: 1.5, strokeLinejoin: 'round',
        }),
        h('path', {
          d: 'M8.5 8h7M8.5 11.5h7M8.5 15h4',
          stroke: 'currentColor', strokeWidth: 1.5, strokeLinecap: 'round',
        }))
    }

    return {
      inject: ['slots', 'locale'],
      apply(ctx) {
        ctx.effect(() => ctx.locale.register(NS, 'en', EN), 'ohta-orders: en dictionary')
        ctx.effect(() => ctx.locale.register(NS, 'vi', VI), 'ohta-orders: vi dictionary')
        const t = ctx.locale.bind(NS)

        const OrdersPanel = props => h(OrdersPage, { ...props, ctx })

        ctx.slots.inject('sidebar.panellist', () => ctx.slots.register({
          name: 'sidebar.panellist',
          id: 'ohta-orders',
          order: 20,
          label: () => t('nav.title'),
        }, PanelIcon))

        ctx.slots.inject('main', () => ctx.slots.register({
          name: 'main',
          key: 'ohta-orders',
        }, OrdersPanel))
      },
    }
  },
})
