# Ehsaanplay Desktop — Handoff Context

## Project Locations
- **Desktop app (Tauri v2 + React/Vite):** `c:\Users\WORSMON\Documents\apk build\ehsaanplay-web`
- **Android design/schema reference:** `c:\Users\WORSMON\Documents\apk build\ehsaanplay-native`
- **GitHub repo:** `https://github.com/ehsaanullah0/ehsaanplay-desktop` (existing release: `v1.0.0`)

## Keep As-Is (Already Working & Tested)
- **Tauri v2 + Rust backend:** `src-tauri/`
  - `src-tauri/tauri.conf.json` — productName `Ehsaanplay`, version `1.0.0`, targets `["nsis", "msi"]`, GitHub updater pointing to `ehsaanullah0/ehsaanplay-desktop`
  - `src-tauri/src/lib.rs` — implements:
    - Android `ExportData` v4 (`.ehp`) import, export, and persistent linked-file commands
    - Rust adapter layer converting between web format (`states`, `mediaCache`, `customLists`) and Android v4 (`version: 4`, `watchlist`, `tvSeasons`, `movieLists`)
    - Supabase PostgREST sync commands against `public.ehsaanplay_backups (id text primary key, payload jsonb, updated_at timestamptz)`:
      - `supabase_test_connection`
      - `supabase_push_backup`
      - `supabase_pull_restore`
      - `supabase_get_storage_stats` (500 MB free tier meter)
    - `tmdb_fetch` routing through `https://api.tmdb.org/3/` with local disk caching
    - `cache_get` / `cache_set` local caching
- **TypeScript bridge:** `src/services/desktopBridge.ts`
- **TMDB service (already routed via Rust desktop bridge):** `src/services/tmdb.ts`
- **Direct Supabase Sync UI:** `src/components/settings/DirectSyncPanel.tsx` and card-style switcher in `src/components/settings/SupabaseSyncSettingsView.tsx`
- **App icons (updated to user's purple clapperboard icon):**
  - `src-tauri/icons/` (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.ico`)
  - `public/app-icon.png` (referenced in `index.html`)

## Installed Toolchain (Verified)
- Rust / Cargo `1.101.0`
- Node.js `v26.15.1` / npm `11.21.3`
- WebView2 `159.0.4402.78`
- Visual Studio Build Tools 2022 (MSVC C++)
- GitHub CLI (`gh`) authenticated as `ehsaanullah0`

## Goal for New Chat
Redesign the **frontend UI only** so Windows desktop **Ehsaanplay** closely matches the **Material 3 Expressive** look, layout, colors, and navigation of `ehsaanplay-native` (Android) — making both apps feel like the same family — while keeping the existing `src-tauri/` backend, `desktopBridge.ts`, Direct Supabase Sync (`ehsaanplay_backups` + Sync ID), `.ehp` v4 backup compatibility, and `api.tmdb.org` routing intact.
