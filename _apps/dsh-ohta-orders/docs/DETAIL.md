# Team orders

Adds a **Team orders** entry to the left sidebar. The panel lists the orders of the Microsoft Lists list that OhtaTeams uses (the tab saved in `%LOCALAPPDATA%\OHTA_TOOL\teams`), so the Web GUI shows the same list as the OhtaTeams order screen.

## What it shows

- One row per order: code and item id, status tags, due date, assigned developer, checker, whether it has attachments, and the number of Teams chat threads linked to the order.
- Rows are grouped by due date and sorted by date, then by code. Orders without a due date come last.
- The coloured edge of a row follows OhtaTeams: overdue and "Câu hỏi - xác nhận" are red, "Đang check" is amber, "Đang triển khai" is blue.
- Quick filters count orders after the text search: All, Overdue, Question, Checking, In progress, Not started / other.
- The text search covers the order code, item id, status, assigned developer, and checker.
- Clicking a row (or its code) opens the order in Teams.
- **Include finished** switches the list to every order, finished ones included.

## How it reads the list

Microsoft Graph access stays in one place: the Host half runs the same CLI the agent skills use.

```
cli-anything-ohta-teams orders list --json --limit <limit> [--all]
```

That CLI owns the device-code login, the refresh token in `%LOCALAPPDATA%\OHTA_TOOL\teams\token.bin`, and the saved Teams tab. The plugin keeps the CLI's result in memory for `cacheSeconds` and reuses the CLI's own local cache of the list (`06_Teams` cache), so repeated reads are cheap and **Refresh** is the only call that asks Graph again.

The Host serves the result to the page at `GET /ohta-orders/api/orders` on the same Web server that serves the GUI. The route returns JSON, refuses cross-origin callers, and is read-only.

## Configuration

The bundle inserts one Host row with no configuration. To change it, edit `cordis.patch.yml` of the profile (via the plugin's configuration page or the profile file):

```yaml
- id: ohta-orders
  config:
    exePath: 'D:\...\OHTA_TOOL\_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe'
    limit: 800
    cacheSeconds: 45
    timeoutMs: 90000
```

| Key | Default | Meaning |
|---|---|---|
| `exePath` | CLI beside the plugin (`..\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe`) | CLI to run |
| `limit` | `800` | Maximum orders read per request (1–5000) |
| `cacheSeconds` | `45` | Memory cache for one request shape; `0` disables it |
| `timeoutMs` | `90000` | CLI deadline before the panel reports a timeout |

## Limits

- The panel is read-only. Changing status or due dates is not supported here; use OhtaTeams or the agent skills.
- It needs the CLI and a signed-in Microsoft 365 session. Without a login the panel shows the CLI error and how to retry.
- Search covers the summary fields above, not every column of the list.
- The list is capped at 800 rows by default; the panel renders the first 400 matching rows.
- The route is served by the local Web server without its own authentication; it is meant for the loopback GUI.
