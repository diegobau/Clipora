import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useShelfSettings, type ShelfSettings } from '../shelfSettings';

export type ShelfItem = { capture: { id: string; width: number; height: number }; pinned: boolean; addedAt: number };
type ShelfState = { items: ShelfItem[]; visibleItems: ShelfItem[]; total: number; maxVisible: number };
export function useShelf() {
  const [state, setState] = useState<ShelfState>({ items: [], visibleItems: [], total: 0, maxVisible: 3 });
  const [expanded, setExpanded] = useState(false);
  const [message, setMessage] = useState('');
  const style = useShelfSettings(s => s.shelfStyle);
  const setField = useShelfSettings(s => s.setField);
  const loadSettings = useShelfSettings(s => s.load);
  const loadShelf = useCallback(async () => { try { const value = await invoke<ShelfState>('shelf_state'); setState(value); } catch (e) { if ('__TAURI_INTERNALS__' in window) setMessage(String(e)); } }, []);
  useEffect(() => {
    let active = true;
    const registration = listen<ShelfState>('shelf-changed', e => { if (active) setState(e.payload); });
    void registration.then(() => { if (active) void loadShelf(); }).catch(() => { if (active) void loadShelf(); });
    void loadSettings().catch(e => { if (active) setMessage(String(e)); });
    return () => { active = false; void registration.then(stop => stop(), () => {}); };
  }, [loadShelf, loadSettings]);
  const command = async (name: string, id?: string) => { await invoke(name, id === undefined ? undefined : { id }); };
  return { ...state, expanded, setExpanded, style: style ?? 'Classic', message, setMessage, loadShelf, setStyle: (value: ShelfSettings['shelfStyle']) => setField('shelfStyle', value), closeCapture: (id: string) => command('shelf_close', id), togglePin: (id: string) => command('shelf_toggle_pin', id), closeAll: () => command('shelf_close_all').catch(e => setMessage(String(e))) };
}
