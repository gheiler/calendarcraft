# CalendarCraft

A Fantastical-style calendar written in Rust (egui), for the desktop and the browser
(WebAssembly). It reads and writes CalDAV accounts and `.ics` files, subscribes to `.ics` feeds,
understands sentences ("Dinner with Ada friday 7pm at Osteria"), and runs inside
[artcraftCloud](https://github.com/gheiler/artcraft-cloud) as a Crafting App.

![Month](docs/screenshots/month-light.png)

| | |
|---|---|
| ![Quarter](docs/screenshots/quarter-light.png) | ![Year, dark](docs/screenshots/year-dark.png) |
| ![Event inspector](docs/screenshots/inspector-light.png) | ![New event, dark](docs/screenshots/new-event-dark.png) |
| ![Search](docs/screenshots/search-light.png) | ![Month, dark](docs/screenshots/month-dark.png) |

## What it does

- **Views:** Day, Week, Month, a three-month Quarter and Year. Month and Quarter use one grid with
  shared 1 px borders; multi-day and all-day events are bars across the week; the Year grid is
  aligned month by month and tinted by how busy each day is.
- **Sidebar:** a sentence box with a live preview, a full-width mini calendar with one or two dots
  per day (in the colours of that day's calendars), calendar sets and calendars, and an agenda that
  scrolls with the calendar both ways (scrolling the agenda moves the mini calendar and the month
  grid along; pick a day anywhere and the agenda scrolls to it).
- **Month scrolls continuously:** wheel, trackpad or drag moves the weeks by the pixel and settles on
  a week row when you let go; the title, the mini calendar and the agenda follow.
- **Sidebar:** the sidebar button (or ⌘\ / Ctrl+\) hides and shows it. Hidden, the same button
  sits at the start of the toolbar, and resting the pointer on the left edge peeks the sidebar
  over the calendar. Below 1000 px wide the sidebar always opens over the calendar; below
  1200 px the view switcher becomes a menu.
- **Search** like Fantastical: type in the toolbar's search field (the icon next to Day/Month on a
  phone) and a list opens under it with matches from every date, upcoming first and then past ones,
  grouped by day with time, title and calendar. Every word must appear in the title, location,
  notes, attendees or calendar name, ignoring case and accents ("cafe zurich" finds "Café Zürich").
  A repeating event lists its next three occurrences and its last past one. ↑/↓ move, Enter or a
  click goes to that day and opens the event, Esc closes. The calendar itself is not filtered.
- **Calendar sets:** Settings › Sets makes sets such as Work or Family (a name and the calendars to
  tick), and edits, renames or deletes them. Their pills appear over the calendar list next to
  **All** (always every visible calendar) once a set exists. A set whose calendars were all removed
  shows nothing and says so, instead of quietly showing everything.
- **Keys:** N or C new event, T today, ←/→ previous and next, ⌘\ or Ctrl+\ sidebar.
- **Events:** click an event for a popover inspector (calendar, all-day, date and times, location,
  link, alert, repeat, notes, delete); double-click an empty slot or day, press **N** (or **C**, or
  ⌘N in the desktop app) for the new-event dialog. Sentences fill in the dialog as you type.
- **Repeats:** Never, every day / week / month / year, or *Custom…*: every N days, weeks, months
  or years; weekday chips (Mon–Sun); the event's day of the month or "the 2nd Tuesday" / "the
  last Friday"; ending never, after N times or on a date. A summary ("Every 2 weeks on Mon, Wed,
  Fri until 31 Dec 2026") shows in the details. Rules from other apps that the form can't edit
  are shown read-only and kept as they are.
- **Phone layout** below 720 px: Day and Month, a week strip, swipe sideways to change month.
- **Look:** SnowUI light and dark (purple `#B899EB`, `#6E48B8` for text and filled buttons),
  system typography (SF Pro on macOS, Inter in the browser), roomy buttons (16 × 7 px padding,
  32 px high), follows the system theme unless set. Saturday and Sunday have a faint blue tint
  (and blue weekday names) in Month, Week and Quarter; days outside the month are clearly greyer,
  with their numbers and events faded.
- **Languages:** all 24 official EU languages (български, hrvatski, čeština, dansk, Nederlands, English, eesti, suomi, français, Deutsch, Ελληνικά, magyar, Gaeilge, italiano, latviešu, lietuvių, Malti, polski, português, română, slovenčina, slovenščina, español, svenska) and Português (Brasil). The texts live in `src/locales/<code>.tsv`; a text a language lacks shows in English.
- **Accounts:** CalDAV (iCloud, Fastmail, Nextcloud, Stalwart, any RFC 4791 server), `.ics` feeds
  (read only), local calendars (standalone) or `.ics` files in the host's drive (artcraftCloud), and opened `.ics` files. See [docs/accounts.md](docs/accounts.md).
- **MCP server** (`calendarcraft --mcp` or `calendarcraft-mcp`): list, create and parse events
  for an agent.

## Build and run

```sh
cargo run --release                       # desktop app
cargo run --release -- --view quarter --theme dark --date 2026-11-24
cargo run --release -- --settings general --sidebar 0   # open Settings, start with the sidebar hidden
cargo run --release -- --demo --screenshot shot.png --size 1440x900   # draws, saves, exits
cargo test                                # unit + integration tests
trunk serve                               # browser build on http://127.0.0.1:8095
sh scripts/package-web.sh                 # dist-release/calendarcraft-web-<version>.zip + SHA256SUMS.txt
# A push to main (or a version tag vX.Y.Z) also writes SHA256SUMS.txt.sig (ed25519). See docs/releasing.md.
```

The browser build takes `?view=`, `?theme=`, `?date=`, `?lang=`, `?demo=1` (sample calendars),
`?open=<event id>`, `?new=1`, `?settings=general|accounts|sets|mcp`, `?sidebar=0|1`,
`?search=<text>` (search open with that text) and `?sets=1` (two sample sets; `?sets=edit` also
opens the first one's form). `scripts/screenshots.cjs` takes the screenshots above from a
served build (puppeteer-core and Chrome).

The desktop app uses `assets/icon.png` (the same logo as the web favicon) as its window
icon. On macOS, `cargo run` is not an `.app` bundle, so the Dock icon is also set at
runtime. For a proper bundle (Dock, Finder and `Cmd-Tab`):

```sh
cargo install cargo-bundle
cargo bundle --release
open target/release/bundle/osx/CalendarCraft.app
```

A live CalDAV round trip: `CALDAV_TEST_URL=https://server/dav/cal/me/ CALDAV_TEST_USER=…
CALDAV_TEST_PASS=… cargo test --test caldav_live`.

## Where data lives

| | desktop | browser |
|---|---|---|
| options | `~/Library/Application Support/CalendarCraft/calendarcraft.ui.json` | `localStorage["calendarcraft.ui"]` |
| accounts, local calendars (standalone) or file-id references (in a host) | `…/calendarcraft.store.json` | `calendarcraft.store` |
| account passwords | macOS Keychain, Windows Credential Manager or Linux Secret Service (service `CalendarCraft`) | standalone: ciphertext in `localStorage["calendarcraft.secrets"]`, key in IndexedDB; inside artcraftCloud: sealed on the server |
| copy of server events | `…/calendarcraft.cache.json` | `calendarcraft.cache` |

`CALENDARCRAFT_HOME` moves the desktop folder. `--config <file>` still loads a preloaded store.

## In a host (artcraftCloud and other Craft hosts)

CalendarCraft's browser build speaks the `craft-web-host` contract when framed with
`?host=parent`: it posts `calendarcraft:ready`, opens what `calendarcraft:open {name, bytes, path?, etag?}`
hands it (an `.ics` file shows as its own calendar), and sends `calendarcraft:save` and
`calendarcraft:dirty`. File-backed calendars in the drive use `calendarcraft:file` (`create`,
`read`, `stat`, `write` with `ifMatch`) and `calendarcraft:file-result`. The page API is
`window.calendarcraft.execute(command, args)` with `file.save`, `sync.refresh`, `view.today`,
`event.new`, `calendar.subscribe {url, name}`, `calendar.create {name}`, `calendar.syncFiles`
and `calendar.resolveConflict {choice}`; `window.calendarcraft.state` is a JSON snapshot of the
calendars, the events around the selected day, `fileCalendars`, and any file conflict.

A host can name accounts before the app starts:

```js
window.calendarcraftHost = {
  accounts: [{ id: "artcraft", name: "artcraftCloud", email: "ada@example.org", url: "/caldav/ada%40example.org/" }],
  remoteProxy: "/api/calendar/remote",   // same-origin proxy for other servers (x-calendar-url, x-calendar-auth)
};
```

Host accounts are same-origin and signed by the host (cookie); CalendarCraft never sees their
password. How artcraftCloud does it: [docs/caldav.md](docs/caldav.md).

## Known limits

- Timed events keep the zone they were written in (`TZID` + `VTIMEZONE`, UTC `…Z`, or floating)
  and are shown in the zone set under Settings (or the device zone when that is `Local`). All-day
  dates and floating times are not shifted. A round trip writes the same kind of time back,
  including a `VTIMEZONE` for named zones.
- Properties CalendarCraft doesn't show (attendee status, attachments, `X-` properties) are not
  kept when it writes an event back. A resource holding several events (a recurring series with
  exceptions) is shown read-only.
- Google Calendar has no password sign-in for CalDAV (OAuth only): use its secret iCal address.
- Microsoft 365 / Outlook.com has no CalDAV: publish the calendar and subscribe to its ICS link.
- Account passwords for other servers stay in the OS credential store (desktop) or, in a standalone browser, as ciphertext only (see [docs/accounts.md](docs/accounts.md)). Inside artcraftCloud they are sealed on the server and never kept in the browser.

Upstream needs (ArtCraft host contract, egui) are in [docs/upstream-needs.md](docs/upstream-needs.md).

Fonts: Inter (SIL OFL 1.1, `assets/fonts/Inter-LICENSE.txt`), subset.
