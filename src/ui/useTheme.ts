import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { useShelfSettings, type ShelfSettings } from '../shelfSettings';

export function useTheme(active = true) {
  const theme = useShelfSettings(state => state.theme);
  const load = useShelfSettings(state => state.load);
  const [systemDark, setSystemDark] = useState(() => window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? true);
  useEffect(() => {
    if (!active) return;
    const media = window.matchMedia?.('(prefers-color-scheme: dark)');
    const update = () => setSystemDark(media?.matches ?? true);
    media?.addEventListener('change', update);
    const registration = listen<ShelfSettings['theme']>('theme-changed', e => useShelfSettings.setState({ theme: e.payload }));
    void registration.then(() => load()).catch(() => {});
    return () => { media?.removeEventListener('change', update); void registration.then(stop => stop(), () => {}); };
  }, [active, load]);
  return theme === 'Light' ? 'light' : theme === 'Dark' ? 'dark' : systemDark ? 'dark' : 'light';
}
