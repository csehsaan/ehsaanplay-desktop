/**
 * Tauri v2 Desktop Bridge for Ehsaanplay
 * Connects the React UI to the Rust backend for:
 * - Android ExportData v4 (.ehp) import, export, and persistent file linking
 * - Supabase Sync via PostgREST against public.ehsaanplay_backups
 * - TMDB API routing through https://api.tmdb.org/3/ with local caching
 */

import { invoke } from '@tauri-apps/api/core';

export interface StorageStats {
  usedBytes: number;
  limitBytes: number;
  usedPercent: number;
  rowCount: number;
}

export function isTauriDesktop(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function exportEhpFile(path: string, payload: unknown): Promise<string> {
  return invoke<string>('export_ehp_file', { path, payload });
}

export async function importEhpFile(path: string): Promise<Record<string, unknown>> {
  return invoke<Record<string, unknown>>('import_ehp_file', { path });
}

export async function setLinkedEhpPath(path: string): Promise<void> {
  return invoke<void>('set_linked_ehp_path', { path });
}

export async function getLinkedEhpPath(): Promise<string | null> {
  return invoke<string | null>('get_linked_ehp_path');
}

export async function saveLinkedEhp(payload: unknown): Promise<string> {
  return invoke<string>('save_linked_ehp', { payload });
}

export async function loadLinkedEhp(): Promise<Record<string, unknown>> {
  return invoke<Record<string, unknown>>('load_linked_ehp');
}

export async function supabaseTestConnection(
  projectUrl: string,
  anonKey: string
): Promise<string> {
  return invoke<string>('supabase_test_connection', { projectUrl, anonKey });
}

export async function supabasePushBackup(
  projectUrl: string,
  anonKey: string,
  syncId: string,
  payload: unknown
): Promise<string> {
  return invoke<string>('supabase_push_backup', {
    projectUrl,
    anonKey,
    syncId,
    payload,
  });
}

export async function supabasePullRestore(
  projectUrl: string,
  anonKey: string,
  syncId: string
): Promise<Record<string, unknown>> {
  return invoke<Record<string, unknown>>('supabase_pull_restore', {
    projectUrl,
    anonKey,
    syncId,
  });
}

export async function supabaseGetStorageStats(
  projectUrl: string,
  anonKey: string
): Promise<StorageStats> {
  return invoke<StorageStats>('supabase_get_storage_stats', {
    projectUrl,
    anonKey,
  });
}

export async function tmdbFetchDesktop<T = unknown>(
  endpoint: string,
  apiKey: string
): Promise<T> {
  return invoke<T>('tmdb_fetch', { endpoint, apiKey });
}

export async function desktopCacheSet(key: string, value: unknown): Promise<void> {
  if (!isTauriDesktop()) return;
  return invoke<void>('cache_set', { key, value });
}

export async function desktopCacheGet<T = unknown>(key: string): Promise<T | null> {
  if (!isTauriDesktop()) return null;
  return invoke<T | null>('cache_get', { key });
}
