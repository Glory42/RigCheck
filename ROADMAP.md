# ROADMAP

> A Linux desktop app that tells you whether your PC can run a game before you buy it. It checks your installed Steam library and can search every game on Steam. Beyond raw hardware, it covers the Linux-specific questions: Proton compatibility, anti-cheat, drivers and Vulkan.

---

## 1. Principles

These are the rules every decision below follows. If a feature breaks one of them, the feature changes, not the principle.

1. **Local-first.** All game data, hardware info and results live on the user's machine. The app works offline once the database is downloaded.
2. **Zero user data.** No accounts, no telemetry, no analytics, no crash reporting servers. The app never sends the user's hardware, library or searches anywhere.
3. **No servers.** The project hosts no database and no API. The only thing published is a static database file, on GitHub Releases.
4. **Zero cost.** Everything runs on free tiers: a public GitHub repo, GitHub Actions, GitHub Releases, Flathub and AUR.
5. **Honest results.** If the app can't parse a requirement or identify a piece of hardware, it says **"unknown"** and shows the raw text. It never invents confidence.
6. **Open source (MIT).** The code is MIT-licensed. The repo stays **private during early development** and goes public before the data pipeline starts publishing (see §1.1). Being public gives free GitHub Actions and public release downloads, satisfies the data licenses (see §9) and earns trust from Linux users.

### 1.1 Repository visibility plan

| Stage | Visibility | Why |
|---|---|---|
| Phases 0–3 | **Private** | Early, messy work. CI runs fit in the free private quota (2,000 Actions minutes/month on GitHub Free) |
| Before Phase 4 | **Public** | Required for zero cost: release assets in a private repo need authentication, so the app couldn't download `games.db` or app updates. A daily crawl would also use up the private Actions quota within days |

**While private:**
- Run CI only on pushes to `master` and on pull requests.
- Cache Rust builds (`Swatinem/rust-cache`) to save minutes.
- Develop against the hand-written seed database instead of a published one.

**Before going public:** check that no secrets are in the git history, and make sure the README, LICENSE and credits are in place.

### 1.2 Licenses

| What | License |
|---|---|
| Code (app, crates, pipeline) | **MIT** |
| Published `games.db` | **ODbL**: required because it includes ProtonDB data, which is ODbL (share-alike) |

### Non-goals
- No Windows/macOS support. Linux only.
- No user-submitted reports or community database. ProtonDB already does this, and it would need a server and user data.
- No FPS predictions. Results are "meets minimum / recommended", not "62 fps on High".
- No game stores other than Steam in v1. GOG and Epic come later, if ever (see §11).

---

## 2. What the app does

| Feature | Description |
|---|---|
| **My Library** | Lists every installed Steam game with cover art and a verdict stamp (READY / LOW / TOO WEAK / BLOCKED / ???) |
| **Catalog** | Instant search across every game on Steam, owned or not |
| **Game page** | Per-component verdict (CPU, GPU, RAM, VRAM, storage, graphics API), the bottleneck component, ProtonDB rating, anti-cheat status, Steam Deck status and a native Linux flag |
| **My Rig** | Shows detected CPU, GPU(s), RAM, VRAM, driver, Vulkan version, distro, kernel and free disk space |
| **Appearance** | Five color themes for the pixel-art look (Paper, Ink, Midnight, Plum, Forest). Paper is the default; the choice is saved in `settings.json` |
| **Language** | English, Turkish and German (Fluent `.ftl` files in `app/i18n/`). Follows the system language unless the user picks one. Game names and Steam's requirement text stay in English |
| **Storage settings** | Database size and update status, a clear button for the cache, an image cache limit |

### Verdict levels
| Stamp | Level | Meaning |
|---|---|---|
| `READY` | Recommended | Every component meets the recommended specs |
| `LOW` | Minimum | Every component meets the minimum specs, at least one falls short of recommended |
| `TOO WEAK` | Below minimum | At least one component is below minimum. The app names it |
| `BLOCKED` | Blocked | The game can't run on Linux regardless of hardware, e.g. anti-cheat that denies Linux or a ProtonDB "Borked" rating |
| `???` | Unknown | Not enough data. The app shows the raw requirement text |

The overall verdict is the **worst component**. A `BLOCKED` Linux blocker overrides every hardware verdict.

---

## 3. Architecture

```
┌──────────────────── Desktop app (one Rust binary, iced) ───────────────┐
│                                                                        │
│  app/  UI: Library │ Catalog │ Game page │ My Rig │ Settings           │
│        Elm architecture: state → view → Message → update               │
│        calls the crates below directly (no IPC, no webview)            │
│  ────────────────────────────────────────────────────────────────────  │
│  crates/                                                               │
│  ├── hardware   detect CPU/GPU/RAM/VRAM/Vulkan/driver/disk             │
│  ├── steam      find Steam installs, list installed games              │
│  ├── gamedb     games.db (read-only) + fetched.db (cache), updater     │
│  ├── net        the ONLY crate with an HTTP client: live Steam         │
│  │              lookups, cover art download, games.db download         │
│  └── core       requirement parser + matcher (shared with pipeline)    │
└────────────────────────────────────────────────────────────────────────┘
          │ only these network destinations, all read-only, all via net (§6)
          ▼
   GitHub Releases (games.db)   Steam store API (live lookups)   Steam CDN (images)
   Steam Web API (owned games; only with the user's own key)

┌──────────────────── Data pipeline (GitHub Actions, scheduled) ─────────┐
│ 1. Download the previous games.db release                              │
│ 2. Fetch Steam app list → find new/changed games                       │
│ 3. Crawl requirements (rate-limited, resumable)                        │
│ 4. Parse with `core` → structured requirements                         │
│ 5. Join ProtonDB dump, AreWeAntiCheatYet, hardware scores              │
│ 6. Validate → compress → publish games.db + manifest.json              │
└────────────────────────────────────────────────────────────────────────┘
```

**Key idea:** the requirement parser and matcher live in a single Rust crate (`core`). The pipeline uses it to pre-parse popular games, and the app uses the **same code** to parse live-fetched games. One parser, one source of truth.

---

## 4. Tech stack

| Layer | Choice | Why |
|---|---|---|
| Language | **Rust, everywhere** | One language for UI, logic and pipeline. A single native binary, no webview |
| UI | **iced** (0.14) | Native Rust GUI in the Elm style, used by System76's COSMIC desktop. GPU rendering (wgpu) with a software fallback (tiny-skia) |
| Lists | `scrollable` + render only the visible rows | Smooth scrolling through 100k+ rows |
| Async work (UI) | iced `Task` on tokio | Loading states for disk and network work without blocking the UI |
| App directories | `directories` (XDG) | `~/.local/share`, `~/.cache`, `~/.config`; Flatpak redirects these into its sandbox |
| Database | **SQLite** via `rusqlite` (bundled), **FTS5** for search | Local, millisecond search, zero cost |
| Steam files | `steamlocate` | Finds Steam (native + Flatpak) and parses VDF/ACF |
| System info | Reading `/proc`, `/sys`, `vulkaninfo` directly | CPU, RAM, disks, GPU details |
| HTTP | `reqwest` (rustls), only inside `crates/net` | Live lookups, images, database download |
| Serialization | `serde`, `serde_json` | Everything |
| Compression | `zstd` | Smaller database downloads |
| Tests (Rust) | built-in tests + `insta` snapshots | Parser and matcher correctness |
| Tests (UI) | `iced_test` (headless simulator) + unit tests on `update` | Screens and state changes, no display needed |
| Dependency rules | `cargo-deny` | Enforces that only `crates/net` has an HTTP client (§6) |
| Packaging | `cargo-deb` (deb), `cargo-generate-rpm` (rpm), `appimagetool` (AppImage), plain `PKGBUILD`s (AUR) and a Flatpak manifest | Linux packages from the same binary, each installing our own `.desktop` file, metainfo and icons |
| Pipeline | Rust binary in the same workspace | Shares `core` with the app |
| CI/CD | GitHub Actions | Free for public repos |

---

## 5. Repository layout

```
rigcheck/
├── Cargo.toml                 # Rust workspace: app/, crates/*, pipeline/
├── deny.toml                  # dependency rules (only crates/net may do HTTP)
├── app/                       # the desktop app (iced), binary `rigcheck`
│   ├── src/                   # main.rs + one module per screen
│   └── i18n/                  # UI translations, one Fluent file per language
├── pipeline/                  # data pipeline binary (crawl, parse, build games.db)
├── crates/                    # libraries shared by app/ and pipeline/
│   ├── core/                  # requirement parser, matcher, shared types (no I/O)
│   ├── hardware/              # Linux hardware detection
│   ├── steam/                 # Steam install + library discovery
│   ├── gamedb/                # games.db schema, queries, migrations
│   └── net/                   # HTTP client with the host allowlist (§6)
├── packaging/                 # .desktop file, AppStream metainfo, package.sh (Phase 7)
│   ├── aur/                   # rigcheck-bin: the release tarball (stable)
│   ├── aur-git/               # rigcheck-git: built from master (nightly)
│   └── flatpak/               # Flathub manifest + cargo-sources.json
├── website/                   # Astro showcase site, its own npm project (Phase 9)
├── assets/
│   ├── brand/                 # pixel-art icon and the scripts that draw it
│   └── screenshots/           # rendered by app/src/screenshots.rs; used by README, metainfo, website
├── data/                      # hand-maintained, version-controlled inputs
│   ├── hardware.toml          # known CPUs/GPUs: scores, aliases ("GTX 1060" → GTX 1060 6GB), PCI IDs
│   ├── seed/games.toml        # the seed games.db's games and Linux facts (test data since Phase 5)
│   └── fixtures/              # real requirement strings + fake /proc, /sys trees for tests
├── .github/workflows/
│   ├── ci.yml                 # Rust lint + test on every PR (skipped steps for website-only PRs)
│   ├── release-app.yml        # build packages on packaging PRs; publish them on a v* tag
│   ├── flatpak.yml            # build the Flathub manifest offline on PRs touching it
│   ├── website.yml            # build the site on PRs touching it
│   └── build-db.yml           # scheduled data pipeline
├── ROADMAP.md
└── README.md
```

**Rule of thumb:** things you run live at the top (`app/`, `pipeline/`), and logic lives in `crates/`. `app/` stays thin: screens, state and wiring. Anything worth unit-testing belongs in a crate.

Crate packages are prefixed (`rigcheck-core`, …) because a package called `core` would clash with Rust's built-in `core` library. Directory names stay short.

**Testability rule:** `hardware` and `steam` take a root path (default `/`, or `$HOME` for Steam). Tests point them at fake directory trees in `data/fixtures/`, so detection gets tested without real hardware.

---

## 6. Privacy & network

The app makes **only** these requests. This list goes in the README and on an in-app "Privacy" page.

| Destination | When | What is sent |
|---|---|---|
| `github.com` (Releases, files served from `release-assets.githubusercontent.com`) | On startup (configurable), to fetch `manifest.json` and, if newer, `games.db.zst`; and the latest app release's `version.txt` for the update notice | A plain file download. No identifiers |
| `store.steampowered.com/api/appdetails` | When the user opens a game missing from `games.db` | The app ID being looked up |
| Steam CDN | When showing cover art | The app ID of the image |
| `api.steampowered.com` (`IPlayerService/GetOwnedGames`) | Only if the user adds their own Steam Web API key: at start and on Refresh, to list every game the account owns | The user's key and SteamID |

As with any download, GitHub and Valve see the user's IP address. The project itself receives **nothing**.

**Enforced in code, not just promised:**
- Only `crates/net` may depend on an HTTP client. `deny.toml` bans `reqwest` everywhere else (and bans other HTTP clients outright), and `cargo deny check bans` fails CI if that ever changes.
- The client in `crates/net` only accepts the hosts above. Any other host is a bug.
- A settings toggle lets users disable automatic update checks and update manually.

---

## 7. Data design

### 7.1 Files on the user's machine (XDG)

| File | Path | Clearable? |
|---|---|---|
| `games.db` | `~/.local/share/rigcheck/` | No. The UI offers **Re-download** instead |
| `fetched.db` | `~/.cache/rigcheck/` | Yes. Holds live lookups for games not in `games.db` |
| Cover images | `~/.cache/rigcheck/images/` | Yes. LRU-evicted at a user-set limit (default 500 MB) |
| `settings.json` | `~/.config/rigcheck/` | Reset button |
| `steam-api-key` | `~/.config/rigcheck/` (mode 600) | Yes. Only exists if the user adds their own Steam Web API key |
| `owned-games.json` | `~/.cache/rigcheck/` | Yes. Steam's last list of owned games, for offline starts |

Use the `directories` crate (`ProjectDirs`), which follows the XDG variables. Flatpak points those variables into the sandbox, so the same code works there.

**Lookup order:** `games.db` → `fetched.db` → live fetch (stored in `fetched.db`). Updating `games.db` never touches `fetched.db`. Entries in `fetched.db` older than 30 days, or that later appear in `games.db`, are ignored and pruned.

### 7.2 `games.db` schema (draft)

```sql
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);
-- schema_version, built_at, source versions, attribution

CREATE TABLE games (
  app_id              INTEGER PRIMARY KEY,
  name                TEXT NOT NULL,
  release_date        TEXT,
  popularity          INTEGER,          -- used to rank search results
  linux_native        INTEGER NOT NULL DEFAULT 0,
  protondb_tier       TEXT,             -- platinum|gold|silver|bronze|borked|NULL
  protondb_reports    INTEGER,
  deck_status         TEXT,             -- verified|playable|unsupported|unknown
  anticheat_status    TEXT,             -- none|supported|running|planned|broken|denied|NULL
  anticheat_name      TEXT,             -- EAC, BattlEye, ...
  requirements_status TEXT NOT NULL,    -- parsed|partial|missing|not_crawled
  updated_at          INTEGER NOT NULL
);

CREATE VIRTUAL TABLE games_fts USING fts5(
  name, content='games', content_rowid='app_id', tokenize='unicode61 remove_diacritics 2'
);

CREATE TABLE requirements (
  app_id      INTEGER NOT NULL REFERENCES games(app_id),
  tier        TEXT NOT NULL CHECK (tier IN ('minimum', 'recommended')),
  ram_mb      INTEGER,
  vram_mb     INTEGER,
  storage_mb  INTEGER,
  directx     TEXT,                     -- "11", "12"
  vulkan      TEXT,
  opengl      TEXT,
  cpu_raw     TEXT,                     -- short cleaned text, shown when matching fails
  gpu_raw     TEXT,
  PRIMARY KEY (app_id, tier)
);

-- "Intel i5-4460 or AMD FX-6300" → two rows (OR alternatives)
CREATE TABLE requirement_hardware (
  app_id      INTEGER NOT NULL,
  tier        TEXT NOT NULL,
  kind        TEXT NOT NULL CHECK (kind IN ('cpu', 'gpu')),
  position    INTEGER NOT NULL,         -- order on the store page
  hardware_id INTEGER NOT NULL REFERENCES hardware(id)
);

CREATE TABLE hardware (
  id           INTEGER PRIMARY KEY,
  kind         TEXT NOT NULL,           -- cpu|gpu
  vendor       TEXT NOT NULL,           -- intel|amd|nvidia
  name         TEXT NOT NULL,           -- canonical display name
  score        INTEGER,                 -- normalized performance score
  score_source TEXT,                    -- blender-open-data|manual
  vram_mb      INTEGER,
  vulkan       TEXT,                    -- max supported Vulkan version (GPUs)
  release_year INTEGER
);

CREATE TABLE hardware_alias (alias TEXT PRIMARY KEY, hardware_id INTEGER NOT NULL);
CREATE TABLE gpu_pci_id (
  vendor_id INTEGER, device_id INTEGER, hardware_id INTEGER,
  PRIMARY KEY (vendor_id, device_id)
);
```

`hardware`, `hardware_alias` and `gpu_pci_id` ship inside `games.db`, so the app's live-fetch parser has the same knowledge as the pipeline.

### 7.3 `manifest.json`

```json
{
  "schema_version": 1,
  "db_version": "2026-11-01.1",
  "built_at": "2026-11-01T04:00:00Z",
  "url": "https://github.com/Glory42/rigcheck/releases/download/db-latest/games.db.zst",
  "sha256": "…",
  "size_bytes": 15000000,
  "min_app_version": "0.4.0"
}
```

- If the app's supported `schema_version` is older than the manifest's, the app keeps its current database and asks the user to update the app.
- Update flow: download to a temp file → verify sha256 → decompress → open and run a sanity query → atomically rename over the old file. A failed update never leaves a broken database.

### 7.4 Size budget

| Part | Estimate |
|---|---|
| All games (search fields + FTS index) | ~10–20 MB |
| Parsed requirements | ~20 MB |
| Hardware tables, ProtonDB, anti-cheat | < 2 MB |
| **On disk** | **~30–60 MB** |
| **Download (zstd)** | **~10–20 MB** |

**Rule:** don't ship raw requirement HTML. It would add hundreds of MB. Store only the cleaned requirement text (~620 bytes a game), which the game page shows next to its verdict. A CI check fails the build if `games.db.zst` grows past a set budget (start at 50 MB).

---

## 8. Matching logic

### 8.1 Detecting the user's hardware
| Component | Source | Notes |
|---|---|---|
| CPU | `/proc/cpuinfo` model name → `hardware_alias` | Normalize ("Intel(R) Core(TM) i5-8400 CPU @ 2.80GHz" → "i5-8400") |
| GPU | `/sys/class/drm/card*/device/{vendor,device}` → `gpu_pci_id` | PCI IDs are exact, which beats matching name strings |
| VRAM | `mem_info_vram_total` (AMD), `nvidia-smi` (NVIDIA), unknown for Intel iGPUs | iGPUs share system RAM. Treat VRAM as "shared" |
| RAM | `/proc/meminfo` | Compare with 10% tolerance: the kernel and an iGPU keep some RAM, so a 16 GB laptop reports ~15.0 GiB |
| Driver | `/sys/module/nvidia/version`, Mesa version via `vulkaninfo` | Detect `nouveau` and warn about it |
| Vulkan | `vulkaninfo --summary` | If it's missing, show a "Install vulkan-tools" hint |
| Disk | Free space on the Steam library folders | |
| Distro / kernel | `/etc/os-release`, `uname` | Shown for information only |

**Hybrid laptops** (Intel/AMD iGPU + NVIDIA/AMD dGPU): detect all GPUs, use the **strongest** one for verdicts, and mention PRIME offload if relevant.

**Manual override:** users can correct detected hardware or pick "what if I had GPU X?". This also powers the "should I upgrade?" feature (§10 Phase 8).

### 8.2 Parsing requirements
1. Clean the HTML → split into fields (OS, Processor, Memory, Graphics, DirectX, Storage).
2. Split alternatives on `/`, `or`, `,`, `|`.
3. Normalize each token: lowercase, strip marketing words ("NVIDIA GeForce", "or better", "equivalent", "series"), and keep the VRAM hint ("2GB").
4. Look up in `hardware_alias`. Exact match first, then fuzzy matching with a conservative threshold.
5. Anything unmatched → record it as unknown and keep the raw text. In the pipeline, log unmatched tokens to a report so the aliases in `data/hardware.toml` can grow over time.

### 8.3 Comparing
- **CPU/GPU:** the requirement is met if `user.score >= required.score`. When several alternatives are listed ("i5-4460 or FX-6300"), compare against the **same-vendor** alternative if there is one, otherwise the lowest-scored one. *(This is a decision to revisit with real data.)*
- **RAM:** 10% tolerance (see §8.1). **VRAM and storage:** exact. A GPU that shares system RAM skips the VRAM check.
- **Graphics API:** DirectX through Proton needs Vulkan 1.3 (DXVK for DX9–11, VKD3D-Proton for DX12). Native Linux games skip this check. *(Later: driver-specific DX12 features, native OpenGL/Vulkan versions.)*
- **Players' hardware:** a CPU or GPU line that names no part the table knows ("Dual Core 2.4 GHz", "1GB VRAM / DirectX 10+") is compared with what ProtonDB players ran the game on (§9): at least their typical part → meets recommended, at least their weakest → meets minimum, weaker → not compared. Steam's own text always comes first. The game page marks such rows "(PROTONDB)" and names the weakest part.
- **Confidence:** High when CPU, GPU and RAM could all be compared (with Steam's text or players' hardware), Partial when some could, Low when none. Below High, READY and LOW show as READY? and LOW?, and the game page says which parts couldn't be compared.
- **Proton margin:** optionally require ~10% more score for non-native games. This is a setting, off by default until it's proven useful.
- **Linux layer:** anti-cheat `denied`/`broken` → ⛔. ProtonDB `borked` → ⛔. `nouveau` driver → warning on every 3D game.

### 8.4 Output (shared Rust type, used directly by the UI)
```rust
struct Verdict {
    overall: Level,                 // Recommended | Minimum | Below | Blocked | Unknown
    components: Vec<ComponentResult>, // per CPU/GPU/RAM/VRAM/Storage/API
    bottleneck: Option<Component>,
    linux: LinuxStatus,             // proton tier, anticheat, deck, native, driver warnings
    confidence: Confidence,         // High | Partial | Low, based on how much was parsed
}
```

---

## 9. Data sources & licenses

| Data | Source | Access | License (verify before release) |
|---|---|---|---|
| Steam app list | `IStoreService/GetAppList` | Free Steam Web API key, stored as a GitHub Actions secret | Steam API Terms |
| Requirements | Steam `appdetails` (unofficial) | No key. ~200 requests / 5 min | Steam API Terms |
| Requirements (backup) | PCGamingWiki API | Free | CC BY-NC-SA. Check compatibility |
| Proton compatibility | ProtonDB data dumps (`bdefore/protondb-data`) | GitHub | ODbL (attribution + share-alike) |
| Anti-cheat | AreWeAntiCheatYet (GitHub JSON) | GitHub | MIT ✅ (keep the copyright notice in Credits) |
| Deck status | Steam's Deck compatibility report (`saleaction/ajaxgetdeckappcompatibilityreport`) | Unofficial, one request per game | Steam API Terms |
| CPU/GPU scores | Hand-estimated in `data/hardware.toml`; gaps from Blender Open Data | Daily snapshot | CC0 ✅ |
| PCI IDs | `pci.ids` | Public | BSD-3 / GPL-2 |
| Popularity | ProtonDB report counts, Steam's most-played charts | Free | n/a |
| App icon / logo | Original pixel art in `assets/brand/` (drawn by scripts in `assets/brand/src/`) | n/a | MIT, our own work: no attribution needed, and it can be trademarked later |

**ProtonDB tiers.** The dump has raw reports but no Platinum/Gold/… tier, and ProtonDB's formula isn't published, so rigcheck uses its own rule and the app labels it as derived from ProtonDB reports. Per report: Borked if the verdict is "no"; Bronze with stability faults or significant bugs; Silver with any other fault; Gold if it needed tweaks (didn't work out of the box, custom or GE Proton, launch options); else Platinum. Per game: the most common rating among reports from the last 12 months, or all reports if fewer than 3 are that recent; ties go to the worse tier. Reports on native Linux builds count toward popularity but not the tier.

**Players' hardware.** From the reports where the game worked without performance problems, the CPUs and GPUs players name are matched against the hardware table. With at least 3 known parts of a kind, games.db keeps the weakest (the 20th percentile, at least the second weakest, so one report naming the wrong part doesn't decide it) and the typical (the median). Checked against games whose store page names a GPU, the plain second-weakest rule put the weakest part below half of Steam's minimum for 22% of them; the 20th percentile for 17%, with the weakest typically 2.4× Steam's minimum, so it errs towards "not compared".

**Hardware scores.** Hand scores in `data/hardware.toml` always win; the `report` command shows which missing parts matter most. Blender Open Data only fills gaps: a device's score is the median (≥ 3 runs) of its summed samples/minute over the three standard scenes, rescaled by the median our/Blender ratio of the 3 same-vendor table parts with the closest Blender scores (13% median error leave-one-out, against 21% for one ratio per vendor). NVIDIA uses CUDA runs, since OptiX also uses RT cores and overrates RTX cards. Blender measures rendering, not games, so these scores are lower confidence: CPUs with many cores and older GTX cards are the least accurate.

**Rules:**
- An in-app **Credits** page lists every source with its license.
- `games.db` is published under ODbL (see §1.2), and the code under MIT.
- Be polite: honor rate limits, send a descriptive `User-Agent` with the repo URL, cache everything and never re-crawl unchanged games.

---

## 10. Roadmap

**Shipped:** v1.1.0 (Phases 0–9). The detailed completed checklist lives in [ROADMAP-HISTORY.md](ROADMAP-HISTORY.md).

The next phases improve how the app looks and feels and add things people can use every day. Every item keeps §1's principles: local-first, zero user data, no servers, honest results, zero cost.

### Parked: Phase 7 distribution follow-ups

Do these before pushing a new release broadly; they don't block the UI/UX work.

- [ ] Test on at least Arch, Ubuntu/Debian, Fedora and SteamOS (Deck desktop mode)
- [ ] Test on NVIDIA proprietary drivers and on a machine without working Vulkan. iced should fall back to its software renderer (tiny-skia); check that it does
- [ ] Publish the AUR packages: `rigcheck-bin` (stable, the release tarball) and `rigcheck-git` (latest `master`, built from source). Both recipes are in `packaging/`; publishing needs the maintainer's AUR account
- [ ] Submit the Flatpak manifest (`packaging/flatpak/`) to Flathub (see `packaging/README.md`)
- [ ] Optional: run the first full crawl locally to get past the multi-day backlog faster

### Phase 10: UI/UX foundations (v1.2)

Make every screen feel like part of one app: consistent spacing and controls, clear feedback, no dead ends, and layouts that hold up at every window size and text size.

- [ ] Design tokens and shared components in `app/src/style.rs`: spacing scale, type scale, and one implementation each of primary/secondary/ghost/destructive buttons, chips, inputs, cards, badges and focus rings. Replace one-off paddings, sizes and styles across screens
- [ ] Interaction states on every control: hover, focus-visible, pressed and disabled. Clickable things look clickable, and controls with no action are not drawn as buttons
- [ ] Visible feedback for actions that currently happen silently: Copy as text, Copy hardware report, save/clear Steam key, cache limit, Clear fetched/images, Check for updates, Reset settings. Use one toast/inline-message pattern with i18n keys and tests
- [ ] Loading, empty and error states on every page, each with a next action:
  - first launch before `games.db` exists: download progress that can continue in the background, and a clear offline message with Retry
  - Steam not found: list the paths checked and how to install Steam
  - empty Library (installed or owned), empty Catalog search, and filters with no matches: say why and offer Clear filters
  - failed update/download, missing Vulkan, unknown GPU/CPU: keep today's facts and add Retry or a short how-to-fix note
  - `games.db` hasn't updated for 7+ days, or its schema needs a newer app: show the warning from the Risks table
- [ ] First-run flow: welcome → detected rig in plain words → database download progress (or ready) → optional Steam API key and auto-update choice → open Library. Skippable; configured users see it once and can reopen it from Settings
- [ ] Responsive shell: minimum window size, cover grid columns derived from available width (1–6), nothing clipped at 125–175% text size, window title shows the current tab or game name
- [ ] Keyboard and navigation: visible focus ring, logical Tab order, Enter/Space activate controls, consistent Esc/Back with scroll position restored, `?` opens a shortcut overlay, Catalog list supports Home/End/PageUp/PageDown
- [ ] Motion: loading skeleton or pulse on tiles and the game page, short page/tile transitions, and a "Reduce motion" setting that turns them off. Motion stays pure functions with deterministic tests
- [ ] Settings cleanup: clear sections (Appearance, Language & text, Steam account, Updates & privacy, Storage, About) with section jump navigation; each shows current state (app version, database version/date, last update check, storage breakdown, account status); add Reset settings and Reset hardware overrides with confirmation
- [ ] Final visual audit at 100% and 150% in every appearance (contrast stays WCAG AA), all user strings in Fluent, regenerate README and website screenshots

**Done when:** every screen uses the shared components and every empty/error state has an action; a keyboard-only run can open a game, change a filter, try What if and change a setting; tests and updated screenshots pass.

### Phase 11: Core flow polish (v1.3)

With the foundation in place, make the everyday screens faster and clearer.

**Library**
- [ ] Verdict filter chips with counts (ALL, READY, LOW, TOO WEAK, BLOCKED, ???, NOT CHECKED YET, NO DATA), working with search and INSTALLED / ALL MY GAMES; Clear filters resets them
- [ ] Clicking the summary ("38 of 42 installed games meet recommended specs") filters to READY or to the rest
- [ ] Sort options: A–Z, by verdict group, and by Steam playtime/recently played when local Steam data or the owned-games answer has it; remember scope, sort and search across app restarts
- [ ] Play / Install actions on a game page for installed/owned games via `steam://` URLs (`xdg-open`, same as the store link); hidden when not applicable
- [ ] Missing-cover placeholder (tile initial on theme colors) and consistent tile heights; long names wrap or truncate without moving the verdict stamp

**Catalog**
- [ ] Live result count and active-filter summary ("1,234 games · CAN RUN · PLATINUM+") with one Clear all action; a no-match state suggests which filter to drop
- [ ] Ownership state from the local library/account: badge on tiles, IN MY LIBRARY and INSTALLED filters, and a "My library first" sort option
- [ ] Sort control: Most popular (default), Name A–Z, and ProtonDB tier; keep the Phase 8 performance targets (< 50 ms search, virtualized grid)
- [ ] Search polish: visible clear button; pasting an app ID or Steam store URL opens that game; a no-exact-match fallback over game names so partial titles and typos still find the game
- [ ] Returning from a game page or another tab keeps the Catalog's search, filters, sort and scroll position

**Game page**
- [ ] "What would it take?" upgrade hints: from the hardware table, name the smallest GPU/CPU/RAM change that reaches LOW or READY for this game (with a confidence note when the score is approximate), and a button that opens My Rig > What if prefilled
- [ ] Clearer comparison: proportional bars for RAM/VRAM/Vulkan where values are numeric, label each row's requirement source (Steam text or ProtonDB players' hardware), and show the database checked date/version
- [ ] Copy verdict text includes the bottleneck and upgrade hint; a toast confirms the copy

**My Rig / What if**
- [ ] Override pickers become searchable comboboxes: matching hardware-table parts listed while typing, ↑/↓/Enter/Esc supported, selected item visible; show an "(override)" marker with Reset everywhere the rig is summarized
- [ ] What-if results show counts ("+3 READY, +2 LOW") and each changed game is clickable to open its page; Reset what-if clears the hypothetical parts
- [ ] Rig share card: save/copy a local text or PNG summary (specs, detected vs override, verdict counts for installed games); nothing leaves the machine

**Compare**
- [ ] Swap left/right; pick "Compare with…" from searchable installed/owned games; copy the comparison as text

**Done when:** the main flows (find a game, read why, try a what-if, compare, change settings) have UI tests and work keyboard-only at every text size; the Phase 8 performance budgets still pass.

### Phase 12: New capabilities (v1.4)

New things that stay local-first and fit the existing data.

- [ ] **Favorites / Play next:** pin games from Library, Catalog or a game page; stored locally; Library gets a PINNED filter and Play next shelf; persistence and unpin tested
- [ ] **Steam wishlist import:** with the existing opt-in Steam key, fetch the account's wishlist (Steam Web API `IWishlistService/GetWishlist`), cache it locally like owned games, and show WISHLIST with verdicts and CAN RUN in Catalog/Library; manual Refresh; no key means no calls; update Settings → Privacy, README, SECURITY.md and network allowlist tests
- [ ] **Library insights:** a local-only summary (verdict breakdown, Linux blockers by cause, ProtonDB tier mix, Deck Verified share) whose cards filter the Library; computed in a crate function with fixture tests
- [ ] **Upgrade planner:** rank hardware-table CPUs/GPUs by how many installed games they move to READY or LOW (and list the games); mark scores as estimates where applicable; nothing saved. Bulk matching lives in `crates/core` and moves off the UI thread if it can exceed ~50 ms
- [ ] **Personal notes and status tags:** per-game local note plus Want to play / Playing / Done / Dropped tags; shown on the game page, filterable in Library, included in clear/backup behavior and privacy docs
- [ ] **CLI companion:** `rigcheck check "elden ring"` and `rigcheck rig` reuse the crates and local databases to print verdicts and a rig summary; no network unless the user asks to update the database

**Done when:** each capability works offline (unless it explicitly calls Steam with the user's key), is tested through public interfaces, and the README, website and privacy table describe it.

### Phase 13: Broader reach (v1.5+)

Pick these up only when they keep the principles and the app stays thin.

- [ ] Non-Steam launchers: read Lutris and Heroic local config files and match their games to existing records where possible; requirements from PCGamingWiki would need a new source/license review (§9)
- [ ] More languages driven by the Fluent files, with a documented way for native speakers to contribute; every new string lands in en/tr/de first
- [ ] When iced ships an accessibility tree (AccessKit), add screen-reader names/roles to every control and test with an assistive stack
- [ ] Diff-based database updates if `games.db` ever grows past ~100 MB (§7.4)
- [ ] Steam Deck / controller navigation pass if iced supports gamepad input reliably

**Done when:** each item is chosen by evidence (users asking or measured limits), implemented behind the same privacy/size rules and covered by tests.

---

## 11. Future ideas (not scheduled)

- **Backup/export:** export settings, favorites, notes and overrides to one JSON file and import it on another machine
- **System tray / background updates** if a Linux tray crate fits iced cleanly: check for database updates without a window
- **Manual Steam folder picker** for Snap or non-standard installs (Risks table)
- **Saved searches** if Catalog filters outgrow the single remembered set from Phase 11
- **Richer game data** (screenshots, descriptions) only if the database size budget (§7.4) allows it

---

## 12. Risks & mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Steam changes or blocks the unofficial `appdetails` endpoint | Pipeline and live lookups break | Cache aggressively, use PCGamingWiki as a backup, and keep the pipeline's sources modular |
| Requirement parsing is inaccurate | Wrong verdicts erode trust | Show ❓ instead of guessing, use a large fixture corpus, track parse-rate metrics in `report`, show raw text on every game page |
| Hardware scores missing for old or obscure parts | Unknown verdicts | Manual scores in `data/hardware.toml`, fall back to a release-year/tier estimate marked "low confidence" |
| iced is pre-1.0 | Breaking changes between releases, weaker screen-reader support than GTK or the web | Pin the version, keep `app/` thin so upgrades touch little code, upgrade on purpose rather than automatically |
| GPU driver problems (no Vulkan, old drivers) | Blank or crashing window for some users | iced falls back to software rendering (tiny-skia). Document `ICED_BACKEND=tiny-skia` and test on NVIDIA every release |
| Scheduled workflow auto-disabled | Database goes stale | Each run re-enables its own workflow through the API (Phase 4). Not built yet: a "DB older than 7 days" warning in the app |
| Steam installed via Flatpak or Snap | Library not found | Check the native and Flatpak paths and every library folder. Not built yet: Snap, and a manual "add Steam folder" option |
| First crawl takes days | Slow start | Crawl popular games first, make it resumable, and optionally run the first crawl locally |
| Data license conflicts | Legal risk | Verify every license in §9 before v0.4. Keep attribution in the app and the database `meta` table |
| Private-repo Actions minutes run out (2,000/month) | CI blocked during Phases 0–3 | CI only on `master` + PRs with Rust caching, no scheduled jobs while private, go public before Phase 4 |
| Learning Rust while building | Slow progress | Phases 1–3 need only basic Rust. Keep the `core` crate pure and test-driven, and don't optimize early. For the UI, start each screen from the closest iced example |

---

## 13. Zero-cost checklist

| Need | Free solution |
|---|---|
| Code hosting | Public GitHub repo |
| CI/CD and pipeline compute | GitHub Actions (free for public repos) |
| Database hosting | GitHub Releases asset (up to 2 GB per file) |
| App distribution | GitHub Releases, Flathub, AUR |
| App updates | Flathub and AUR, plus an in-app "new version" notice from GitHub Releases |
| Code signing | Not required on Linux. Database downloads are checked against the SHA-256 in `manifest.json` |
| Images | Steam CDN directly |
| Steam Web API key | Free |
| Website | Cloudflare Pages on `rigcheck.gorkemkaryol.dev` (domain already owned) |
| Servers, databases, analytics | **None. That's the point** |

---

## 14. Learning resources

- *The Rust Book*: https://doc.rust-lang.org/book/
- *Rust by Example*: https://doc.rust-lang.org/rust-by-example/
- iced book and API docs: https://book.iced.rs/, https://docs.rs/iced
- iced examples (most features have one): https://github.com/iced-rs/iced/tree/master/examples
- cargo-deny: https://embarkstudios.github.io/cargo-deny/
- `rusqlite` docs + the SQLite FTS5 docs: https://www.sqlite.org/fts5.html
- Steam VDF/ACF format: Valve Developer Community wiki ("KeyValues")
- Linux sysfs for DRM devices: kernel documentation, `/sys/class/drm`
