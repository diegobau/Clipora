// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createElement } from 'react';
import { act, render, fireEvent, screen, waitFor, cleanup } from '@testing-library/react';

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: (value: string) => value }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));
import { Shelf } from './ui/Shelf';
import { elapsed, pauseTimer, resumeTimer, expired } from './ui/Shelf';

afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe('shared shelf', () => {
  it('reports only the number of hidden items', async () => {
    const items = Array.from({ length: 3 }, (_, i) => ({ capture: { id: String(i), width: i + 1, height: 1 }, pinned: true, addedAt: i }));
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items, visibleItems: items.slice(0, 2), total: 3, maxVisible: 2 } : undefined));
    render(createElement(Shelf));
    expect(await screen.findByText('(+1 más)')).toBeTruthy();
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_resize', { width: 260, height: 410 }));
  });
  it('applies the configured shelf opacity', async () => {
    const item = { capture: { id: 'opacity', width: 1, height: 1 }, pinned: true, addedAt: 1 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3, opacity: 0.5 } : undefined));
    const { container } = render(createElement(Shelf));
    await screen.findByText('Copiar');
    expect((container.querySelector('.shelf') as HTMLElement).style.opacity).toBe('0.5');
  });
  it('applies the configured animation intensity', async () => {
    const item = { capture: { id: 'animation', width: 1, height: 1 }, pinned: true, addedAt: 1 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3, animation: 'None' } : undefined));
    const { container } = render(createElement(Shelf));
    await screen.findByText('Copiar');
    expect(container.querySelector('.shelf')?.getAttribute('data-animation')).toBe('None');
  });
  it('switches styles on native shelf updates without calling main-only settings commands', async () => {
    const item = { capture: { id: 'switch', width: 10, height: 20 }, pinned: true, addedAt: 1 };
    const state = { items: [item], visibleItems: [item], total: 1, maxVisible: 3 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { ...state, style: 'Classic' } : undefined));
    render(createElement(Shelf));
    expect((await screen.findByText('Copiar')).closest('article')?.classList.contains('shelf-item-classic')).toBe(true);
    const onShelfChanged = mocks.listen.mock.calls.find(([name]) => name === 'shelf-changed')?.[1];
    act(() => onShelfChanged({ payload: { ...state, style: 'List' } }));
    expect(screen.getByText('Copiar').closest('article')?.classList.contains('shelf-item-list')).toBe(true);
    act(() => onShelfChanged({ payload: { ...state, style: 'Classic' } }));
    expect(screen.getByText('Copiar').closest('article')?.classList.contains('shelf-item-classic')).toBe(true);
    expect(mocks.invoke.mock.calls.map(([name]) => name)).not.toContain('get_shelf_settings');
  });
});

describe('shelf actions', () => {
  it.each([['Desfijar', 'shelf_toggle_pin', 'Desfijado'], ['Cerrar', 'shelf_close', 'Cerrado']])('reports success for %s', async (label, command, message) => {
    const item = { capture: { id: 'action', width: 1, height: 1 }, pinned: true, addedAt: 1 };
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3 } : undefined));
    mocks.listen.mockResolvedValue(() => {});
    render(createElement(Shelf));
    fireEvent.click(await screen.findByRole('button', { name: label }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith(command, { id: 'action' }));
    expect(await screen.findByText(message)).toBeTruthy();
    cleanup();
  });
  it.each([['Fijar', 'shelf_toggle_pin'], ['Cerrar', 'shelf_close']])('reports failure for %s', async (label, command) => {
    const item = { capture: { id: 'failure', width: 1, height: 1 }, pinned: false, addedAt: 1 };
    mocks.invoke.mockImplementation((name: string) => name === command ? Promise.reject('fallo') : Promise.resolve(name === 'shelf_state' ? { items: [item], visibleItems: [item], total: 1, maxVisible: 3 } : undefined));
    mocks.listen.mockResolvedValue(() => {});
    render(createElement(Shelf));
    fireEvent.click(await screen.findByRole('button', { name: label }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith(command, { id: 'failure' }));
    expect(await screen.findByText('No se pudo completar: fallo')).toBeTruthy();
    expect(screen.getByAltText('Captura')).toBeTruthy();
    cleanup();
  });
  it('copies the chosen capture through the native command and reports success', async () => {
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [{ capture: { id: '1', width: 1, height: 1 }, pinned: true, addedAt: 1 }], visibleItems: [{ capture: { id: '1', width: 1, height: 1 }, pinned: true, addedAt: 1 }], total: 1, maxVisible: 3 } : undefined));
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
