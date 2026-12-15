// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createElement } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import App from './App';

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), convertFileSrc: vi.fn((value: string) => value) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: mocks.convertFileSrc }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => { throw new Error('no window in tests'); } }));

const capture = { id: '7', width: 640, height: 480, createdAt: 1000, copied: false };
const settings = { shelfStyle: 'Classic', shelfPosition: 'BottomRight', shelfFullPosition: 'TopRight', shelfFullOffsetPx: 80, shelfHistoryDays: 7, shelfMonitor: null, shelfThumbnailSize: 240, shelfMaxVisible: 3, shelfDurationSeconds: 8, shelfPersistIndefinitely: false, shelfAnimation: 'Full', shelfOpacity: 1, shelfAutohide: false, theme: 'Dark', copyOnCapture: true };

function backend(copy: () => Promise<unknown>) {
  mocks.listen.mockResolvedValue(() => {});
  mocks.invoke.mockImplementation((name: string) => {
    if (name === 'list_captures') return Promise.resolve([capture]);
    if (name === 'get_shelf_settings') return Promise.resolve(settings);
    if (name === 'copy_capture_to_clipboard') return copy();
    return Promise.resolve(null);
  });
}

afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe('main window copy button', () => {
  it('copies the capture and shows the copied state on its own card', async () => {
    backend(() => Promise.resolve(undefined));
    await act(async () => { render(createElement(App)); });
    const card = (await screen.findByText('640 × 480')).closest('[role="listitem"]') as HTMLElement;
    fireEvent.click(within(card).getByRole('button', { name: /Copiar/ }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('copy_capture_to_clipboard', { id: '7' }));
    expect(await within(card).findByText('Copiado')).toBeTruthy();
    expect(within(card).queryByRole('button', { name: /Copiar/ })).toBeNull();
  });

  it('shows the real error next to the card when the clipboard write fails', async () => {
    backend(() => Promise.reject('Could not copy to clipboard: the clipboard is in use by another application'));
    await act(async () => { render(createElement(App)); });
    const card = (await screen.findByText('640 × 480')).closest('[role="listitem"]') as HTMLElement;
    fireEvent.click(within(card).getByRole('button', { name: /Copiar/ }));
    const alert = await within(card).findByRole('alert');
    expect(alert.textContent).toContain('the clipboard is in use by another application');
    expect(within(card).getByRole('button', { name: /Copiar/ })).toBeTruthy();
  });

  it('shows a real clipboard error inside the detail menu', async () => {
    backend(() => Promise.reject('Could not copy to clipboard: cannot open clipboard'));
    await act(async () => { render(createElement(App)); });
    fireEvent.click((await screen.findByText('640 × 480')).closest('[role="listitem"]') as HTMLElement);
    fireEvent.click(await screen.findByRole('button', { name: 'Opciones de captura' }));
    fireEvent.click(screen.getByRole('button', { name: 'Copiar al portapapeles' }));
    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toContain('cannot open clipboard');
    expect(mocks.invoke).toHaveBeenCalledWith('copy_capture_to_clipboard', { id: '7' });
  });
});
