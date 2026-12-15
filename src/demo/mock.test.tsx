// @vitest-environment jsdom
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import { emit, listen } from '@tauri-apps/api/event';
import App from '../ui/App';
import { installDemoRuntime } from './mock';

beforeEach(() => { vi.spyOn(console, 'error').mockImplementation(() => {}); });
afterEach(() => { cleanup(); expect(console.error).not.toHaveBeenCalled(); vi.restoreAllMocks(); });

type State = { items: { capture: { id: string }; pinned: boolean }[]; visibleItems: { capture: { id: string } }[]; total: number; viewerOpen: boolean };
const state = () => invoke<State>('shelf_state');

test.each([['Classic', 3], ['List', 3], ['Clothesline', 3], ['ClotheslineFull', 24]] as const)('renders real %s shelf', async (style, count) => {
  const query = `view=shelf&style=${style}&count=${count}&persist=1&backdrop=1`;
  history.replaceState(null, '', `/demo.html?${query}`);
  installDemoRuntime(new URLSearchParams(query));
  render(<App />);
  expect(await screen.findAllByAltText('Captura')).toHaveLength(count);
});

test.each([
  ['view=main&count=12&theme=dark', 'Capturas recientes'],
  ['view=settings&theme=light', 'Configuración'],
  ['view=viewer&count=12&id=1&theme=dark', 'Captura completa'],
])('renders real app for %s', async (query, expected) => {
  history.replaceState(null, '', `/demo.html?${query}`);
  installDemoRuntime(new URLSearchParams(query));
  render(<App />);
  if (expected === 'Captura completa') expect(await screen.findByAltText(expected)).toBeTruthy();
  else expect(await screen.findByRole('heading', { name: expected })).toBeTruthy();
  if (query.startsWith('view=main')) await waitFor(() => expect(screen.getAllByRole('listitem')).toHaveLength(12));
  if (query.startsWith('view=viewer')) await waitFor(() => expect(screen.getByText('1 de 12')).toBeTruthy());
});

test('session pin, close, close all and delete preserve history until deletion', async () => {
  installDemoRuntime(new URLSearchParams('view=shelf&style=List&count=3&persist=1'));
  await invoke('shelf_toggle_pin', { id: '2' });
  expect((await state()).items.find(item => item.capture.id === '2')?.pinned).toBe(true);
  expect((await state()).visibleItems[0].capture.id).toBe('2');
  await invoke('shelf_close', { id: '2' });
  expect((await state()).total).toBe(2);
  expect(await invoke<unknown[]>('list_captures')).toHaveLength(3);
  await invoke('shelf_close_all');
  expect((await state()).total).toBe(0);
  expect(await invoke<unknown[]>('list_captures')).toHaveLength(3);
  await invoke('delete_capture', { id: '1' });
  expect(await invoke<unknown[]>('list_captures')).toHaveLength(2);
});

test('history hiding preserves captures, pin and viewer events, and deletion removes history', async () => {
  installDemoRuntime(new URLSearchParams('view=shelf&style=ClotheslineFull&count=3&persist=1'));
  const events: unknown[] = [];
  const stop = await listen('viewer-state', event => events.push(event.payload));
  await invoke('shelf_toggle_pin', { id: '2' });
  expect((await state()).items[1].pinned).toBe(true);
  await invoke('open_viewer', { id: '2' });
  expect((await state()).viewerOpen).toBe(true);
  expect(events).toEqual([{ open: true }]);
  expect(await invoke('viewer_neighbors', { id: '2' })).toEqual(['1', '2', '3']);
  await invoke('shelf_close', { id: '2' });
  expect((await state()).total).toBe(2);
  expect(await invoke<unknown[]>('list_captures')).toHaveLength(3);
  await invoke('delete_capture', { id: '1' });
  expect(await invoke('viewer_neighbors', { id: '2' })).toEqual(['2', '3']);
  await invoke('shelf_close_all');
  expect((await state()).total).toBe(0);
  expect(await invoke<unknown[]>('list_captures')).toHaveLength(2);
  await stop();
});

test('settings, monitor, actions and event plugin remain in memory', async () => {
  installDemoRuntime(new URLSearchParams('view=settings&count=3'));
  const values: unknown[] = [];
  const stop = await listen('theme-changed', event => values.push(event.payload));
  await invoke('set_shelf_setting', { key: 'theme', value: 'Light' });
  expect(await invoke('get_shelf_settings')).toMatchObject({ theme: 'Light' });
  expect(values).toEqual(['Light']);
  await emit('theme-changed', 'Dark');
  expect(values).toEqual(['Light', 'Dark']);
  await stop();
  await emit('theme-changed', 'Light');
  expect(values).toHaveLength(2);
  await invoke('set_monitor_paused', { paused: true });
  expect(await invoke('get_monitor_state')).toEqual({ consent: true, paused: true, running: false });
  await invoke('set_monitor_consent', { granted: false });
  expect(await invoke('get_monitor_state')).toMatchObject({ consent: false, running: false });
  await invoke('set_autostart', { enabled: true });
  expect(await invoke('get_autostart')).toBe(true);
  expect(await invoke('copy_capture_to_clipboard', { id: '1' })).toBeUndefined();
  expect(await invoke('save_capture', { id: '1' })).toContain('1.png');
  await invoke('open_capture_in_main', { id: '1' });
  expect(await invoke('take_pending_open_capture')).toMatchObject({ id: '1' });
  expect(await invoke('take_pending_open_capture')).toBeNull();
});
