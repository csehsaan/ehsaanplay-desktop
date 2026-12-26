import React, { useState, useEffect } from 'react';
import {
  Database,
  UploadCloud,
  DownloadCloud,
  RefreshCw,
  CheckCircle2,
  AlertCircle,
  Eye,
  EyeOff,
  HardDrive,
  Smartphone,
} from 'lucide-react';
import {
  loadUserStates,
  saveUserStates,
  loadMediaCache,
  saveMediaCache,
  loadCustomLists,
  saveCustomLists,
} from '../../services/storage';
import {
  isTauriDesktop,
  supabaseTestConnection,
  supabasePushBackup,
  supabasePullRestore,
  supabaseGetStorageStats,
  StorageStats,
} from '../../services/desktopBridge';

const DIRECT_SYNC_STORAGE_KEY = 'ehsaan_direct_supabase_sync_v1';

interface DirectSyncConfig {
  projectUrl: string;
  anonKey: string;
  syncId: string;
  table: string;
}

interface DirectSyncPanelProps {
  onRefreshData?: () => void;
}

export const DirectSyncPanel: React.FC<DirectSyncPanelProps> = ({ onRefreshData }) => {
  const [projectUrl, setProjectUrl] = useState('');
  const [anonKey, setAnonKey] = useState('');
  const [syncId, setSyncId] = useState('');
  const [table, setTable] = useState('ehsaanplay_backups');
  const [showKey, setShowKey] = useState(false);

  const [busy, setBusy] = useState<string | null>(null);
  const [status, setStatus] = useState<{ ok: boolean; msg: string } | null>(null);
  const [stats, setStats] = useState<StorageStats | null>(null);

  useEffect(() => {
    try {
      const saved = localStorage.getItem(DIRECT_SYNC_STORAGE_KEY);
      if (saved) {
        const parsed = JSON.parse(saved) as Partial<DirectSyncConfig>;
        if (parsed.projectUrl) setProjectUrl(parsed.projectUrl);
        if (parsed.anonKey) setAnonKey(parsed.anonKey);
        if (parsed.syncId) setSyncId(parsed.syncId);
        if (parsed.table) setTable(parsed.table);
      }
    } catch {
      // ignore invalid saved config
    }
  }, []);

  const persistConfig = () => {
    const cfg: DirectSyncConfig = {
      projectUrl: projectUrl.trim(),
      anonKey: anonKey.trim(),
      syncId: syncId.trim(),
      table: table.trim() || 'ehsaanplay_backups',
    };
    localStorage.setItem(DIRECT_SYNC_STORAGE_KEY, JSON.stringify(cfg));
    return cfg;
  };

  const handleTest = async () => {
    const cfg = persistConfig();
    if (!cfg.projectUrl || !cfg.anonKey) {
      setStatus({ ok: false, msg: 'Enter both Supabase Project URL and Anon Key.' });
      return;
    }
    setBusy('test');
    setStatus(null);
    try {
      const msg = isTauriDesktop()
        ? await supabaseTestConnection(cfg.projectUrl, cfg.anonKey)
        : await fetch(
            `${cfg.projectUrl.replace(/\/$/, '')}/rest/v1/${encodeURIComponent(cfg.table)}?select=id&limit=1`,
            {
              headers: {
                apikey: cfg.anonKey,
                Authorization: `Bearer ${cfg.anonKey}`,
              },
            }
          ).then(async r => {
            if (!r.ok) throw new Error(`HTTP ${r.status}: ${await r.text()}`);
            return `Connected to public.${cfg.table} successfully`;
          });
      setStatus({ ok: true, msg });
      await handleStats(true);
    } catch (e: any) {
      setStatus({ ok: false, msg: e?.message || String(e) });
    } finally {
      setBusy(null);
    }
  };

  const handleStats = async (silent = false) => {
    const cfg = persistConfig();
    if (!cfg.projectUrl || !cfg.anonKey) return;
    if (!silent) setBusy('stats');
    try {
      if (isTauriDesktop()) {
        const res = await supabaseGetStorageStats(cfg.projectUrl, cfg.anonKey);
        setStats(res);
      } else {
        const r = await fetch(
          `${cfg.projectUrl.replace(/\/$/, '')}/rest/v1/${encodeURIComponent(cfg.table)}?select=payload`,
          {
            headers: {
              apikey: cfg.anonKey,
              Authorization: `Bearer ${cfg.anonKey}`,
            },
          }
        );
        if (r.ok) {
          const rows = await r.json();
          const usedBytes = new Blob([JSON.stringify(rows)]).size;
          const limitBytes = 500 * 1024 * 1024;
          setStats({
            usedBytes,
            limitBytes,
            usedPercent: (usedBytes / limitBytes) * 100,
            rowCount: Array.isArray(rows) ? rows.length : 0,
          });
        }
      }
    } catch {
      // ignore background stats errors
    } finally {
      if (!silent) setBusy(null);
    }
  };

  const handlePush = async () => {
    const cfg = persistConfig();
    if (!cfg.projectUrl || !cfg.anonKey || !cfg.syncId) {
      setStatus({ ok: false, msg: 'Project URL, Anon Key, and Sync ID are required.' });
      return;
    }
    setBusy('push');
    setStatus(null);
    try {
      const payload = {
        states: loadUserStates(),
        mediaCache: loadMediaCache(),
        customLists: loadCustomLists(),
      };
      if (isTauriDesktop()) {
        const msg = await supabasePushBackup(cfg.projectUrl, cfg.anonKey, cfg.syncId, payload);
        setStatus({ ok: true, msg: `${msg} (Android v4 format)` });
      } else {
        throw new Error('Direct push adapter runs inside the Ehsaanplay desktop app.');
      }
      await handleStats(true);
    } catch (e: any) {
      setStatus({ ok: false, msg: e?.message || String(e) });
    } finally {
      setBusy(null);
    }
  };

  const handlePull = async () => {
    const cfg = persistConfig();
    if (!cfg.projectUrl || !cfg.anonKey || !cfg.syncId) {
      setStatus({ ok: false, msg: 'Project URL, Anon Key, and Sync ID are required.' });
      return;
    }
    setBusy('pull');
    setStatus(null);
    try {
      if (!isTauriDesktop()) {
        throw new Error('Direct pull adapter runs inside the Ehsaanplay desktop app.');
      }
      const res: any = await supabasePullRestore(cfg.projectUrl, cfg.anonKey, cfg.syncId);
      if (res?.states) saveUserStates(res.states);
      if (res?.mediaCache) saveMediaCache(res.mediaCache);
      if (res?.customLists) saveCustomLists(res.customLists);
      setStatus({ ok: true, msg: 'Pulled & restored backup from Ehsaanplay Native schema.' });
      if (onRefreshData) onRefreshData();
      await handleStats(true);
    } catch (e: any) {
      setStatus({ ok: false, msg: e?.message || String(e) });
    } finally {
      setBusy(null);
    }
  };

  const usedMb = stats ? (stats.usedBytes / (1024 * 1024)).toFixed(2) : '0.00';

  return (
    <div className="space-y-5">
      <div className="p-5 rounded-2xl bg-[var(--bg-card)] border border-[var(--border-subtle)] space-y-4">
        <div className="flex items-start justify-between gap-3">
          <div>
            <h3 className="text-base font-bold text-[var(--text-primary)] flex items-center gap-2">
              <Smartphone className="w-4 h-4 text-[var(--accent-primary)]" />
              Direct Sync (Ehsaanplay Native)
            </h3>
            <p className="text-xs text-[var(--text-secondary)] mt-1">
              Syncs directly with <code className="px-1.5 py-0.5 rounded bg-[var(--chip-bg)]">public.ehsaanplay_backups</code> using your Sync ID — no sign-in required. Automatically converts between desktop and Android ExportData v4.
            </p>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <div className="space-y-1.5">
            <label className="text-xs font-semibold text-[var(--text-secondary)]">Supabase Project URL</label>
            <input
              type="url"
              value={projectUrl}
              onChange={e => setProjectUrl(e.target.value)}
              placeholder="https://xxxxx.supabase.co"
              className="w-full px-3.5 py-2.5 rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-subtle)] text-sm text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent-primary)]"
            />
          </div>

          <div className="space-y-1.5">
            <label className="text-xs font-semibold text-[var(--text-secondary)]">Anon / Publishable Key</label>
            <div className="relative">
              <input
                type={showKey ? 'text' : 'password'}
                value={anonKey}
                onChange={e => setAnonKey(e.target.value)}
                placeholder="eyJhbGciOiJIUzI1NiIs..."
                className="w-full px-3.5 py-2.5 pr-10 rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-subtle)] text-sm text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent-primary)]"
              />
              <button
                type="button"
                onClick={() => setShowKey(s => !s)}
                className="absolute right-2.5 top-1/2 -translate-y-1/2 text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              >
                {showKey ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
              </button>
            </div>
          </div>

          <div className="space-y-1.5">
            <label className="text-xs font-semibold text-[var(--text-secondary)]">Table Name</label>
            <input
              type="text"
              value={table}
              onChange={e => setTable(e.target.value)}
              placeholder="ehsaanplay_backups"
              className="w-full px-3.5 py-2.5 rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-subtle)] text-sm text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent-primary)]"
            />
          </div>

          <div className="space-y-1.5">
            <label className="text-xs font-semibold text-[var(--text-secondary)]">Sync ID</label>
            <input
              type="text"
              value={syncId}
              onChange={e => setSyncId(e.target.value)}
              placeholder="my-watchlist-sync-id"
              className="w-full px-3.5 py-2.5 rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-subtle)] text-sm text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent-primary)]"
            />
          </div>
        </div>

        <div className="flex flex-wrap gap-2.5 pt-1">
          <button
            type="button"
            onClick={handleTest}
            disabled={busy !== null}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-xs font-bold bg-[var(--chip-bg)] border border-[var(--border-subtle)] text-[var(--text-primary)] hover:opacity-90 disabled:opacity-50"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${busy === 'test' ? 'animate-spin' : ''}`} />
            Test Connection
          </button>
          <button
            type="button"
            onClick={handlePush}
            disabled={busy !== null}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-xs font-bold bg-[var(--accent-primary)] text-white hover:opacity-90 disabled:opacity-50"
          >
            <UploadCloud className="w-3.5 h-3.5" />
            {busy === 'push' ? 'Pushing...' : 'Push Backup'}
          </button>
          <button
            type="button"
            onClick={handlePull}
            disabled={busy !== null}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-xs font-bold bg-[var(--chip-bg)] border border-[var(--border-subtle)] text-[var(--text-primary)] hover:opacity-90 disabled:opacity-50"
          >
            <DownloadCloud className="w-3.5 h-3.5" />
            {busy === 'pull' ? 'Pulling...' : 'Pull & Restore'}
          </button>
        </div>

        {status && (
          <div
            className={`flex items-start gap-2.5 p-3 rounded-xl text-xs font-medium border ${
              status.ok
                ? 'bg-emerald-500/10 text-emerald-400 border-emerald-500/30'
                : 'bg-red-500/10 text-red-400 border-red-500/30'
            }`}
          >
            {status.ok ? (
              <CheckCircle2 className="w-4 h-4 shrink-0 mt-0.5" />
            ) : (
              <AlertCircle className="w-4 h-4 shrink-0 mt-0.5" />
            )}
            <span>{status.msg}</span>
          </div>
        )}
      </div>

      <div className="p-4 rounded-2xl bg-[var(--bg-card)] border border-[var(--border-subtle)] space-y-2.5">
        <div className="flex items-center justify-between text-xs">
          <span className="font-bold text-[var(--text-primary)] flex items-center gap-1.5">
            <HardDrive className="w-3.5 h-3.5 text-[var(--accent-primary)]" />
            Supabase Storage Usage (500 MB Free Tier)
          </span>
          <span className="text-[var(--text-secondary)]">
            {usedMb} MB / 500 MB {stats ? `(${stats.rowCount} rows)` : ''}
          </span>
        </div>
        <div className="h-2.5 rounded-full bg-[var(--chip-bg)] overflow-hidden">
          <div
            className="h-full rounded-full bg-[var(--accent-primary)] transition-all duration-300"
            style={{ width: `${Math.min(100, Math.max(stats && stats.usedBytes > 0 ? 1 : 0, stats?.usedPercent || 0))}%` }}
          />
        </div>
      </div>

      <div className="p-4 rounded-2xl bg-[var(--bg-card)] border border-[var(--border-subtle)] flex items-center gap-2 text-xs text-[var(--text-secondary)]">
        <Database className="w-4 h-4 shrink-0" />
        <span>Schema: <code>public.ehsaanplay_backups (id text primary key, payload jsonb, updated_at timestamptz)</code></span>
      </div>
    </div>
  );
};
