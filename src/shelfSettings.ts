import { invoke } from '@tauri-apps/api/core';
import { create } from 'zustand';

export interface ShelfSettings {
  shelfStyle: 'Classic' | 'List' | 'Clothesline';
  shelfPosition: 'BottomRight' | 'BottomLeft' | 'TopRight' | 'TopLeft';
  shelfMonitor: string | null;
  shelfThumbnailSize: number;
  shelfMaxVisible: number;
  shelfDurationSeconds: number;
  shelfPersistIndefinitely: boolean;
  shelfAnimation: 'None' | 'Reduced' | 'Full';
  shelfOpacity: number;
  shelfAutohide: boolean;
  theme: 'System' | 'Dark' | 'Light';
}

type Store = ShelfSettings & {
  load: () => Promise<void>;
  setField: <K extends keyof ShelfSettings>(key: K, value: ShelfSettings[K]) => Promise<void>;
};

export const useShelfSettings = create<Store>((set) => ({
  shelfStyle: 'Classic', shelfPosition: 'BottomRight', shelfMonitor: null,
  shelfThumbnailSize: 240, shelfMaxVisible: 3, shelfDurationSeconds: 8,
  shelfPersistIndefinitely: false, shelfAnimation: 'Full', shelfOpacity: 1,
  shelfAutohide: false, theme: 'System',
  load: async () => {
    try { set(await invoke<ShelfSettings>('get_shelf_settings')); }
    catch (error) { if ('__TAURI_INTERNALS__' in window) throw error; }
  },
  setField: async (key, value) => {
    try {
      const encoded = key === 'shelfMonitor' || typeof value !== 'string' ? JSON.stringify(value) : value;
      await invoke('set_shelf_setting', { key, value: encoded });
    } catch (error) { if ('__TAURI_INTERNALS__' in window) throw error; }
    set({ [key]: value });
  },
}));
