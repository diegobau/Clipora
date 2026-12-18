// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, render, screen, fireEvent, waitFor } from '@testing-library/react';
import { SettingsWindow } from './SettingsWindow';
import App from './App';
const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: (value: string) => value }));
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => ({ label: 'settings' }) }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn().mockResolvedValue(() => {}) }));
afterEach(() => { cleanup(); vi.clearAllMocks(); window.history.replaceState(null, '', '/'); });
it('renders the settings view for the window URL', async () => {
  window.history.replaceState(null, '', '/index.html?view=settings');
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : undefined));
  render(<App />);
  expect(await screen.findByRole('heading', { name: 'Configuración' })).toBeTruthy();
  expect(screen.getByLabelText('Estilo de la bandeja')).toBeTruthy();
});
it('saves the shelf corner', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', shelfPosition: 'BottomRight' } : undefined));
  render(<SettingsWindow />);
  const position = await screen.findByLabelText('Posición');
  fireEvent.change(position, { target: { value: 'TopLeft' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfPosition', value: 'TopLeft' }));
});
it('saves independent full-width position and offset', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'ClotheslineFull', shelfPosition: 'BottomRight', shelfFullPosition: 'TopRight', shelfFullOffsetPx: 80 } : undefined));
  render(<SettingsWindow />);
  fireEvent.change(await screen.findByLabelText('Posición del tendedero completo'), { target: { value: 'BottomRight' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfFullPosition', value: 'BottomRight' }));
  fireEvent.change(screen.getByLabelText('Margen vertical'), { target: { value: '100' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfFullOffsetPx', value: '100' }));
});
it('sets history days and opens the clothesline', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfHistoryDays: 7 } : undefined));
  render(<SettingsWindow />);
  const days = await screen.findByLabelText('Días de historial');
  expect(Array.from((days as HTMLSelectElement).options).map(option => option.value)).toEqual(['1', '3', '7', '30', '90', '0']);
  fireEvent.change(days, { target: { value: '0' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfHistoryDays', value: '0' }));
  fireEvent.click(screen.getByRole('button', { name: 'Mostrar tendedero' }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('open_shelf'));
});
it('saves the maximum visible count', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', shelfPosition: 'BottomRight', shelfMaxVisible: 3 } : undefined));
  render(<SettingsWindow />);
  fireEvent.change(await screen.findByLabelText('Máximo visible'), { target: { value: '2' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfMaxVisible', value: '2' }));
});
it('saves duration and persistence', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', shelfPosition: 'BottomRight', shelfMaxVisible: 3, shelfDurationSeconds: 8, shelfPersistIndefinitely: false } : undefined));
  render(<SettingsWindow />);
  fireEvent.change(await screen.findByLabelText('Duración (segundos)'), { target: { value: '15' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfDurationSeconds', value: '15' }));
  fireEvent.click(screen.getByLabelText('Permanencia indefinida'));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfPersistIndefinitely', value: 'true' }));
});
it('saves shelf opacity', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', shelfOpacity: 1 } : undefined));
  render(<SettingsWindow />);
  fireEvent.change(await screen.findByLabelText('Opacidad'), { target: { value: '0.5' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfOpacity', value: '0.5' }));
});
it('saves animation intensity', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', shelfAnimation: 'Full' } : undefined));
  render(<SettingsWindow />);
  fireEvent.change(await screen.findByLabelText('Animaciones'), { target: { value: 'None' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfAnimation', value: 'None' }));
});
it('applies and saves the theme', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', theme: 'Dark' } : undefined));
  const { container } = render(<SettingsWindow />);
  const theme = await screen.findByLabelText('Tema');
  fireEvent.change(theme, { target: { value: 'Light' } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'theme', value: 'Light' }));
  await waitFor(() => expect(container.querySelector('.app-shell')?.getAttribute('data-theme')).toBe('light'));
});
it('offers capture, test thumbnail, and hotkey status', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'hotkey_error' ? 'Atajo ocupado' : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : undefined));
  render(<SettingsWindow />);
  expect(await screen.findByText(/Atajo ocupado/)).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Realizar captura' }));
  fireEvent.click(screen.getByRole('button', { name: 'Mostrar miniatura de prueba' }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('start_capture'));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('show_test_thumbnail'));
});
it('saves the copy-on-capture choice from the clipboard section', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', copyOnCapture: true } : undefined));
  render(<SettingsWindow />);
  const toggle = await screen.findByLabelText('Copiar al capturar');
  await waitFor(() => expect((toggle as HTMLInputElement).checked).toBe(true));
  fireEvent.click(toggle);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'copyOnCapture', value: 'false' }));
});

it('captures, clears and resets the shelf shortcut and shows registration errors', async () => {
  mocks.invoke.mockImplementation((name: string) => name === 'set_shelf_setting' && mocks.invoke.mock.calls.at(-1)?.[1]?.value === '"Ctrl+Shift+6"' ? Promise.reject('Atajo ocupado') : Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfHotkey: 'Ctrl+Shift+5' } : null));
  render(<SettingsWindow />);
  const input = screen.getByLabelText('Atajo para mostrar el tendedero');
  fireEvent.keyDown(input, { code: 'Digit6', key: '6', ctrlKey: true, shiftKey: true });
  expect((await screen.findByRole('alert')).textContent).toContain('Atajo ocupado');
  fireEvent.click(screen.getByRole('button', { name: 'Desactivar atajo' }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfHotkey', value: 'null' }));
  fireEvent.click(screen.getByRole('button', { name: 'Restablecer' }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfHotkey', value: '"Ctrl+Shift+5"' }));
});

it('saves whether Clipora may appear in screen captures', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', allowShelfCapture: false } : undefined));
  render(<SettingsWindow />);
  const toggle = await screen.findByLabelText('Permitir que Clipora aparezca en capturas y grabaciones de pantalla');
  expect((toggle as HTMLInputElement).checked).toBe(false);
  fireEvent.click(toggle);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'allowShelfCapture', value: 'true' }));
});

it('groups settings into labeled sections', () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : null));
  render(<SettingsWindow />);
  for (const heading of ['Bandeja', 'Portapapeles', 'Sistema', 'Apariencia']) expect(screen.getByRole('heading', { name: heading })).toBeTruthy();
});
it('loads settings and changes autostart through its native command', async () => {
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'get_autostart' ? false : name === 'get_monitor_state' ? { consent: false, paused: false, running: false } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic', shelfPosition: 'BottomRight', shelfMaxVisible: 3, shelfDurationSeconds: 8, shelfPersistIndefinitely: false, shelfOpacity: 1, theme: 'System' } : undefined));
  render(<SettingsWindow />);
  const toggle = await screen.findByRole('checkbox', { name: /Iniciar con el sistema/i });
  fireEvent.click(toggle);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_autostart', { enabled: true }));
  expect(screen.getByLabelText('Tema')).toBeTruthy();
});
