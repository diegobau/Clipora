// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import { createElement } from 'react';
import { render, fireEvent, screen, waitFor, cleanup } from '@testing-library/react';

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: (value: string) => value }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));
import { Shelf } from './ui/Shelf';
import { useShelf } from './ui/useShelf';
import { useShelfSettings } from './shelfSettings';
import { elapsed, pauseTimer, resumeTimer, expired } from './ui/Shelf';

describe('shared shelf', () => {
  it('loads captures and persists style changes through the shared engine', async () => {
    const item = { capture: { id: 'shared', width: 10, height: 20 }, pinned: true, addedAt: 1 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3 } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : undefined));
    useShelfSettings.setState({ shelfStyle: 'Classic' });
    function Harness() {
      const shelf = useShelf();
      return createElement('div', null, createElement('span', null, `${shelf.style}:${shelf.total}`), createElement('button', { onClick: () => void shelf.setStyle('List') }, 'List'));
    }
    render(createElement(Harness));
    expect(await screen.findByText('Classic:1')).toBeTruthy();
    fireEvent.click(screen.getByText('List'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfStyle', value: 'List' }));
    expect(await screen.findByText('List:1')).toBeTruthy();
    cleanup();
  });
  it('switches away from and back to the existing Classic cards', async () => {
    const item = { capture: { id: 'switch', width: 10, height: 20 }, pinned: true, addedAt: 1 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3 } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : undefined));
    useShelfSettings.setState({ shelfStyle: 'Classic' });
    render(createElement(Shelf));
    expect(await screen.findByText('Copiar')).toBeTruthy();
    useShelfSettings.setState({ shelfStyle: 'List' });
    await waitFor(() => expect(screen.getByText('Copiar').closest('article')?.style.height).toBe('48px'));
    useShelfSettings.setState({ shelfStyle: 'Classic' });
    expect(await screen.findByText('Copiar')).toBeTruthy();
    cleanup();
  });
});

describe('shelf actions', () => {
  it.each([['Desfijar', 'shelf_toggle_pin', 'Desfijado'], ['Cerrar', 'shelf_close', 'Cerrado']])('reports success for %s', async (label, command, message) => {
    const item = { capture: { id: 'action', width: 1, height: 1 }, pinned: true, addedAt: 1 };
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3 } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : undefined));
    mocks.listen.mockResolvedValue(() => {});
    useShelfSettings.setState({ shelfStyle: 'Classic' });
    render(createElement(Shelf));
    fireEvent.click(await screen.findByRole('button', { name: label }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith(command, { id: 'action' }));
    expect(await screen.findByText(message)).toBeTruthy();
    cleanup();
  });
  it.each([['Fijar', 'shelf_toggle_pin'], ['Cerrar', 'shelf_close']])('reports failure for %s', async (label, command) => {
    const item = { capture: { id: 'failure', width: 1, height: 1 }, pinned: false, addedAt: 1 };
    mocks.invoke.mockImplementation((name: string) => name === command ? Promise.reject('fallo') : Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3 } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : undefined));
    mocks.listen.mockResolvedValue(() => {});
    useShelfSettings.setState({ shelfStyle: 'Classic' });
    render(createElement(Shelf));
    fireEvent.click(await screen.findByRole('button', { name: label }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith(command, { id: 'failure' }));
    expect(await screen.findByText('No se pudo completar: fallo')).toBeTruthy();
    expect(screen.getByAltText('Captura')).toBeTruthy();
    cleanup();
  });
  it('copies the chosen capture through the native command and reports success', async () => {
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [{ capture: { id: '1', width: 1, height: 1 }, pinned: true, addedAt: 1 }], visibleItems: [{ capture: { id: '1', width: 1, height: 1 }, pinned: true, addedAt: 1 }], total: 1, maxVisible: 3 } : name === 'get_shelf_settings' ? { shelfStyle: 'Classic' } : undefined));
    mocks.listen.mockResolvedValue(() => {});
    render(createElement(Shelf));
    fireEvent.click(await screen.findByText('Copiar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('copy_capture_to_clipboard', { id: '1' }));
    expect(await screen.findByText('Copiado al portapapeles')).toBeTruthy();
    cleanup();
  });
});

describe('shelf timer', () => {
  it('counts elapsed time and expires at the threshold', () => {
    const timer = { elapsed: 500, startedAt: 1000 };
    expect(elapsed(timer, 1500)).toBe(1000);
    expect(expired(timer, 8499, 8000)).toBe(false);
    expect(expired(timer, 8500, 8000)).toBe(true);
  });
  it('pauses and resumes without counting paused time', () => {
    const paused = pauseTimer({ elapsed: 0, startedAt: 1000 }, 2000);
    expect(elapsed(paused, 9000)).toBe(1000);
    expect(elapsed(resumeTimer(paused, 10000), 10500)).toBe(1500);
  });
});
