import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { ShelfSettings } from '../shelfSettings';

export type ShelfItem = { capture: { id: string; width: number; height: number }; pinned: boolean; addedAt: number };
type ShelfState = { viewerOpen?: boolean; mode?: 'history' | 'session'; items: ShelfItem[]; visibleItems: ShelfItem[]; total: number; maxVisible: number; style?: ShelfSettings['shelfStyle']; durationSeconds?: number; persistIndefinitely?: boolean; opacity?: number; animation?: ShelfSettings['shelfAnimation'] };
export function useShelf() {
  const [state, setState] = useState<ShelfState>({ items: [], visibleItems: [], total: 0, maxVisible: 3 });
  const [expanded, setExpanded] = useState(false);
  const [message, setMessage] = useState('');
  const [viewerOpen, setViewerOpen] = useState(false);
  const [deleteId, setDeleteId] = useState<string | null>(null);
  const viewerVersion = useRef(0);
  const loadShelf = useCallback(async () => { try { const version = viewerVersion.current; const value = await invoke<ShelfState>('shelf_state'); setState(value); if (version === viewerVersion.current) setViewerOpen(value.viewerOpen ?? false); } catch (e) { if ('__TAURI_INTERNALS__' in window) setMessage(String(e)); } }, []);
  useEffect(() => {
    let active = true;
    const registration = listen<ShelfState>('shelf-changed', e => { if (active) setState(e.payload); });
    const viewerRegistration = listen<{ open: boolean }>('viewer-state', e => { if (active) { viewerVersion.current++; setViewerOpen(e.payload.open); } });
    void Promise.allSettled([registration, viewerRegistration]).then(() => { if (active) void loadShelf(); });
    return () => { active = false; void registration.then(stop => stop(), () => {}); void viewerRegistration.then(stop => stop(), () => {}); };
  }, [loadShelf]);
  const command = async (name: string, id?: string) => { await invoke(name, id === undefined ? undefined : { id }); };
  return { ...state, viewerOpen, deleteId, setDeleteId, expanded, setExpanded, style: state.style ?? 'Classic', message, setMessage, loadShelf, closeCapture: (id: string) => command('shelf_close', id), togglePin: (id: string) => command('shelf_toggle_pin', id), closeAll: () => command('shelf_close_all').catch(e => setMessage(String(e))) };
}
