import { invoke } from '@tauri-apps/api/core';
import { create } from 'zustand';

export interface ShelfSettings {
  shelfStyle: 'Classic' | 'List' | 'Clothesline' | 'ClotheslineFull';
  shelfPosition: 'BottomRight' | 'BottomLeft' | 'TopRight' | 'TopLeft';
  shelfFullPosition: 'BottomRight' | 'BottomLeft' | 'TopRight' | 'TopLeft';
  shelfFullOffsetPx: number;
  shelfHistoryDays: number;
  shelfMonitor: string | null;
  shelfThumbnailSize: number;
  shelfMaxVisible: number;
  shelfDurationSeconds: number;
  shelfPersistIndefinitely: boolean;
  shelfAnimation: 'None' | 'Reduced' | 'Full';
  shelfOpacity: number;
  shelfAutohide: boolean;
  theme: 'System' | 'Dark' | 'Light';
  copyOnCapture: boolean;
  allowShelfCapture: boolean;
  shelfHotkey: string | null;
  shelfHotkeyError: string | null;
}

type Store = ShelfSettings & {
  load: () => Promise<void>;
  setField: <K extends keyof ShelfSettings>(key: K, value: ShelfSettings[K]) => Promise<void>;
};

export const useShelfSettings = create<Store>((set) => ({
  shelfStyle: 'Classic', shelfPosition: 'BottomRight', shelfFullPosition: 'TopRight', shelfFullOffsetPx: 80, shelfHistoryDays: 7, shelfMonitor: null,
  shelfThumbnailSize: 240, shelfMaxVisible: 3, shelfDurationSeconds: 8,
  shelfPersistIndefinitely: false, shelfAnimation: 'Full', shelfOpacity: 1,
  shelfAutohide: false, theme: 'System', copyOnCapture: true, allowShelfCapture: false, shelfHotkey: 'Ctrl+Shift+5', shelfHotkeyError: null,
  load: async () => {
    set(await invoke<ShelfSettings>('get_shelf_settings'));
  },
  setField: async (key, value) => {
    const encoded = key === 'shelfMonitor' || key === 'shelfHotkey' || typeof value !== 'string' ? JSON.stringify(value) : value;
    await invoke('set_shelf_setting', { key, value: encoded });
    set({ [key]: value });
  },
}));
