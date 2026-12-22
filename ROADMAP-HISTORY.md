# rigcheck roadmap history

Completed phases from v0.1 to v1.1. The active plan is in [ROADMAP.md](ROADMAP.md).

Each phase ends with a usable, tested result. Check items off as you go.

### Phase 0: Foundation (v0.0)
- [x] Install the toolchain: `rustup` (stable, with clippy and rustfmt) and `cargo-deny`. iced loads Wayland/X11/Vulkan at runtime, so there are no extra system packages to build
- [ ] Learn Rust basics: *The Rust Book*, chapters 1–10. Keep going in parallel; you don't have to finish first
- [x] Create a **private** GitHub repo (`Glory42/rigcheck`) with the MIT license (see §1.1)
- [x] Set up the Cargo workspace and the crate skeletons from §5
- [x] iced app skeleton in `app/` that opens an empty window with the brand icon, plus a headless `iced_test` test
- [x] CI (`ci.yml`): `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo deny check bans`. Run on `master` + PRs only, with Rust caching, to stay inside the private-repo minutes
- [x] Network lock: `crates/net` skeleton, and a `deny.toml` that bans HTTP clients from every other crate (§6)

**Done when:** an empty app window opens, and CI passes on a pull request.

### Phase 1: My Library (v0.1)
- [x] `steam` crate: find Steam installs (native `~/.steam`, `~/.local/share/Steam`, Flatpak `~/.var/app/com.valvesoftware.Steam`)
- [x] Parse `libraryfolders.vdf` → all library folders (including other drives)
- [x] Parse `appmanifest_*.acf` → app ID, name, install size, folder
- [x] Filter out non-games (Proton versions, Steam Linux Runtime, Steamworks redistributables)
- [x] Load installed games into the app with an iced `Task`, so the scan never blocks the UI
- [x] Cover art from Steam's own cache on disk (`steam::cover_art`), shown with iced's `image` widget. Nothing is downloaded; CDN downloads for uncached games move to Phase 5
- [x] Library page: grid of cover tiles with name, verdict stamp and search box (a plain grid is fast enough for an installed library; the Catalog's 100k games get virtualization in Phase 5)
- [x] Tests with fixture Steam directories

**Done when:** the app shows your installed Steam games with cover art, including games on secondary drives.

### Phase 2: My Hardware (v0.2)
- [x] `hardware` crate: CPU, RAM, GPU(s) via PCI IDs, VRAM, driver, Vulkan, disk, distro/kernel (§8.1)
- [x] Handle hybrid GPUs, iGPU-only systems, `nouveau`, and a missing `vulkaninfo`
- [x] Fixture tests: fake `/proc` + `/sys` trees for an AMD desktop, an NVIDIA desktop, an Intel laptop, a hybrid laptop and a Steam Deck
- [x] My Hardware page with a "Copy as text" button (useful for asking for help; copying stays local)
- [x] Manual hardware override UI: type to pick a GPU/CPU from the hardware table on My Rig; saved, and verdicts use it

**Done when:** the hardware page is correct on your machine and every fixture test passes.

### Phase 3: Matcher core (v0.3)
Build this test-first. It's pure logic with no I/O, so it's the easiest part to get right with tests.
- [x] `core` types: `Requirement`, `HardwareRef`, `Verdict`, `Level`, `Confidence`
- [x] Requirement parser (§8.2 step 1): fields, RAM/VRAM/storage/DirectX numbers, with a fixture corpus of **100+ real requirement strings** (145 games, 268 tiers, 92.9% fully parsed) and snapshot tests (`insta`)
- [x] Match CPU/GPU text to the hardware table (§8.2 steps 2–5): split alternatives, normalize, alias lookup (fuzzy matching later)
- [x] Matcher (§8.3), with tests covering every verdict level and edge case
- [x] Hand-write a **seed `games.db`** with ~20 games covering the range: native Linux, Proton Platinum, anti-cheat denied, DX12-heavy, ancient, brand new, missing requirements (`data/seed/games.toml`, 22 games)
- [x] Seed hardware table with ~50 common CPUs/GPUs, using manual scores for now (`data/hardware.toml`, ~70 entries)
- [x] Verdict badges on the Library page, and a first version of the game page

**Done when:** your installed games that appear in the seed DB show correct verdicts, and the parser corpus is ≥ 90% parsed.

### Phase 4: Data pipeline v1 (v0.4)
- [x] **Make the repo public** (checklist in §1.1). This is required for free scheduled Actions and public `games.db` downloads
- [x] Add the `games.db` ODbL license notice and the Credits data (§9): `build` writes both into games.db's `meta` table; the app's Credits page is Phase 7
- [x] `pipeline` binary with subcommands: `applist`, `crawl`, `build` (which does the enriching), `validate`, `report`
- [x] App list: fetch every app → keep games and drop DLC, soundtracks, tools and demos
- [x] Crawler: rate-limited (stay under the limit), retries with backoff, **resumable**. State lives in the previous `games.db` (`crawl_log`: when each app was fetched), so each run continues where the last one stopped, and unchanged store pages aren't fetched again
- [x] Crawl priority: popular first (by ProtonDB report count), then the most recently changed store pages
- [x] Enrich: ProtonDB dump (tiers by our own rule, see §9) and AreWeAntiCheatYet
- [x] Enrich: Deck status (one store request per game), hardware scores (hand scores in `data/hardware.toml` first; Blender Open Data fills parts the table lacks, see §9), GPU PCI IDs from `pci.ids`
- [x] `validate`: size budget and sanity checks: not empty, and ≥ 90% of the 100 most popular games parsed (not 100%: some popular games leave a field out on Steam, e.g. TF2 lists no GPU)
- [x] `report`: unmatched hardware tokens sorted by frequency, used to grow the aliases in `data/hardware.toml`
- [x] `build-db.yml`: daily cron → download the previous release → run the pipeline (stop well under the 6-hour job limit) → publish `games.db.zst` + `manifest.json` to a rolling `db-latest` release. Since 1.2: the crawl runs every 4 hours and saves its progress to `db-wip`; the 03:17 run also publishes to `db-latest`, so the app still updates once a day. A changed store page waits a week (games with ProtonDB reports) or a month before it's fetched again
- [x] Keep scheduled workflows alive: GitHub disables cron in repos inactive for 60 days, so each run re-enables its own workflow through the API (a commit would need a pull request, since `master` is protected)
- [ ] Optional: run the first full crawl locally to get past the multi-day backlog faster

**Done when:** a scheduled run publishes a valid `games.db` with the top ~5k games fully parsed and every game searchable by name.

### Phase 5: Catalog & live lookups (v0.5)
- [x] App downloads `games.db` on first launch, with a progress bar. The download is checked (SHA-256, then a sanity query) before it replaces anything; offline, the app says so and offers Retry. The built-in seed is now test data only
- [x] Catalog page: FTS5 search, ranked by popularity, with a virtualized grid of cover tiles like the Library's (only the rows in view are fetched and drawn, and only their covers downloaded; the popularity index is built on install instead of shipped). Rows open the game page; games known only by name say NOT CHECKED YET
- [x] Filters: "Only games I can run", ProtonDB tier, native Linux, Deck verified, no anti-cheat issues. ProtonDB keeps a tier or better; anti-cheat issues are Denied, Broken and Planned. CAN RUN works out every checked game's verdict in bulk (~90 ms for 3k games), once per set of specs; at ~70k checked games that becomes ~2 s, so it should move off the UI thread before then
- [x] Full game page: per-component table (each row says how your PC compares), bottleneck, Linux status, raw requirement text and a link to the Steam store page. The text is kept in games.db (`requirements.text`, ~620 bytes a game); games crawled before that are re-crawled once. The store link opens in the user's browser through `xdg-open`, so the app itself sends nothing
- [x] `fetch` module: live `appdetails` lookup for games missing from `games.db` or with `not_crawled` status → parse with `core` → store in `fetched.db` (`app/src/lookup.rs`; ingest now lives in `gamedb`, shared with the pipeline). Asked when the game's page opens; the lookup keeps the ProtonDB/anti-cheat/Deck facts games.db has, and is asked again after 30 days. Every page (Library, Catalog, What if, Compare) reads records through `gamedb::Records`, so a looked-up game shows its verdict everywhere; stale lookups and ones games.db has since checked are pruned when a games.db is opened
- [x] Client-side rate limiting and a clear "couldn't reach Steam" state: one shared client, 20 lookups a minute (Steam allows ~200 per 5 minutes), one retry on 429/5xx; offline shows "Couldn't reach Steam." with RETRY, and DLC or delisted apps say Steam lists no requirements
- [x] Cover art from the Steam CDN (via `crates/net`, cached in `~/.cache/rigcheck/images/`) for games Steam hasn't cached locally (`app/src/covers.rs`: Steam's own cache wins; each cover asked for at most once a session; 10 a second)

**Done when:** you can search any Steam game, open it and get a verdict, including games the pipeline hasn't crawled yet.

### Phase 6: Updates & storage (v0.6)
- [x] Updater: manifest check → download → verify → atomic swap (§7.3). At every start unless turned off (`manual_updates`); installs record their `db_version`, and any other published build counts as an update. Killed by hand at 2.5 of 6.8 MB: the old games.db kept working and the next start installed cleanly
- [x] Schema version check and a "please update the app" message (the current games.db stays in use)
- [x] Settings → Storage: sizes, Check for updates, Re-download database, Clear fetched games, Clear images, image cache limit (100 MB, 250 MB, 500 MB default, 1 GB)
- [x] Settings → Privacy: auto-update toggle and the list of network destinations (§6)
- [x] LRU image cache eviction: showing a downloaded cover marks it used; the least recently used go first, at start and after every download. Steam's own cache is never touched

**Done when:** the database updates in the background with no broken states, even if you kill the app mid-download (test that).

### Phase 7: Packaging & release (v0.7)
- [x] `release-app.yml`: on tag → build AppImage, `.deb`, `.rpm` and a tarball → attach to a GitHub Release. Uses `cargo-deb`, `cargo-generate-rpm` and `appimagetool` on a hand-made AppDir instead of `cargo-packager`, so every package installs our own `.desktop` file, metainfo and icons. Pull requests touching packaging build them too
- [x] Update notice: compare the running version with the latest GitHub Release and link to it (each release uploads `version.txt`; `releases/latest/download/version.txt` skips the `db-latest` prerelease). Flathub and AUR users get updates from their package manager, so the app never replaces its own binary
- [ ] Test on at least Arch, Ubuntu/Debian, Fedora and SteamOS (Deck desktop mode)
- [ ] Test on NVIDIA proprietary drivers and on a machine without working Vulkan. iced should fall back to its software renderer (tiny-skia); check that it does
- [ ] AUR packages: `rigcheck-bin` (stable, the release tarball) and `rigcheck-git` (latest `master`, built from source). Both recipes in `packaging/` build with `makepkg`; publishing needs the maintainer's AUR account
- [ ] Flathub submission (manifest, permissions: read-only access to Steam folders and network). The manifest (runtime 26.08) and `cargo-sources.json` are in `packaging/flatpak/`, and the `Flatpak` workflow builds them offline; the submission is left (packaging/README.md)
- [x] Desktop integration in `packaging/`: a `.desktop` file named after the app ID (`dev.gorkemkaryol.rigcheck`), AppStream metainfo, and hicolor icons (`128`, `256`, `512` from `assets/brand/`). On Wayland, the window icon comes from this `.desktop` file. CI validates both files
- [x] About page in the app: version, license, links, data-source credits (§9)
- [x] README with screenshots, privacy section and credits (screenshots rendered offscreen by `app/src/screenshots.rs`)

**Done when:** a stranger can install the app from Flathub or AUR and it works.

### Phase 8: Polish → v1.0
- [x] "What if I upgrade?": pick a hypothetical GPU/CPU/RAM and see which games change verdict (My Rig; installed games, nothing saved)
- [x] Library: ALL MY GAMES with the user's own Steam Web API key (`IPlayerService/GetOwnedGames`; the SteamID comes from Steam's `loginusers.vdf`; the key is kept in `~/.config/rigcheck/steam-api-key`, mode 600, and the last answer cached for offline starts), next to INSTALLED. Opt-in: without a key the app never calls the Web API
- [x] Library summary: "38 of 42 installed games meet recommended specs"
- [x] Sort and group the library by verdict (A–Z, or grouped READY → LOW → TOO WEAK → BLOCKED → ??? → NOT CHECKED YET → NO DATA)
- [x] Compare two games side by side (COMPARE on one game page, COMPARE WITH … on another: verdicts, each part's minimum and result, Linux facts)
- [x] Keyboard navigation and accessibility pass: Ctrl+1…5 tabs, Ctrl+F search, Enter opens, ↑/↓/Page keys walk the Catalog, Esc goes back (listed on About); every appearance passes WCAG AA contrast (tested). Not possible yet: screen readers, since iced 0.14 has no accessibility tree (AccessKit)
- [x] Light/dark theme following the system (SYSTEM, the default: Paper when light, Ink when dark, switching live)
- [x] Performance pass: cold start under 1 s, search under 50 ms on 100k games. Measured on ~198k games (`app/src/perf.rs`, Ryzen 5 7530U): start-up work, hardware detection, Steam scan and first view 163 ms (the window and GPU setup aren't included); "s" (50k matches) 29 ms, from 88 ms. Install builds a name search with 1–3 letter prefix indexes (~6 s, +13 MB on disk); broad queries walk the popularity index; a plain search counts on the search table alone
- [x] Tune the parser until it reads ≥ 99% of the parts (CPU, GPU, RAM) that the top 5k games' pages state. The first target, ≥ 95% of the top 5k fully parsed, measured Steam's pages more than the parser: most pages left partial name no part at all (Deadlock's "Processor: TBD", Undertale's "Graphics: 128MB", TF2 lists no GPU), and the app shows those as unknown with the raw text. Measured on the 2026-11-08 games.db by re-parsing its stored text: 4,681 of 5,000 fully parsed (93.6%; 92.6% before the last two rounds), and of the parts pages state, all but two are read (Quake III's CPU, Arx Fatalis's GPU). This round: one GPU per vendor line ("Video Card (ATI):"), RAM without a unit ("256 RAM"), as "gigs", with a word before the unit ("16(Dual-channel) GB") or as "System Memory", full-width digits, and one-paragraph pages split at semicolons and sentences with labels inside (Geometry Wars, Gish, Thief, Commandos)

**Done when:** v1.0 is tagged, and a post on r/linux_gaming doesn't surface show-stopping bugs.

### Phase 9: Showcase website (after v1.0)
A static showcase page. It describes the app and sends people to GitHub, Flathub or AUR. It has no backend, collects no data and runs no analytics.
- [x] Astro site in `website/`: one static page in the app's Paper appearance, in English, Turkish and German (the browser's language on a first visit; a language picked in the header wins)
- [x] Host on `rigcheck.gorkemkaryol.dev`
- [x] Free hosting: Cloudflare Pages, which also holds the domain's DNS (settings in `website/README.md`). Security headers (CSP, HSTS, no framing) in `website/public/_headers`
- [x] Content: what it does, the verdict stamps, a game page's comparison rebuilt in HTML, screenshots, privacy promise (§6), install buttons (AppImage/deb/rpm/tarball from the latest release; AUR and Flathub marked soon), credits. The site itself has no analytics or cookies and serves its own fonts
- [x] Favicon from `assets/brand/` (`icon-16.png`, `icon-32.png`; `icon-256.png` for touch icons)
- [x] The latest version, read at build time from the GitHub Releases API, names the download buttons and links straight to its files

**Done when:** the subdomain serves the page over HTTPS and every install link works.

