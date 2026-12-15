// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createElement } from 'react';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { Shelf } from './Shelf';

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), convertFileSrc: vi.fn((value: string) => value) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: mocks.convertFileSrc }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.useRealTimers(); });

const items = Array.from({ length: 8 }, (_, i) => ({ capture: { id: String(i), width: 100 + i, height: 50 }, pinned: false, addedAt: i }));
function history(extra: Record<string, unknown> = {}) {
  mocks.listen.mockResolvedValue(() => {});
  mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { mode: 'history', items, visibleItems: items, total: 8, maxVisible: 24, style: 'ClotheslineFull', durationSeconds: 1, persistIndefinitely: false, ...extra } : undefined));
}
function sized(el: HTMLElement) {
  Object.defineProperty(el, 'clientHeight', { configurable: true, value: 184 });
  Object.defineProperty(el, 'scrollHeight', { configurable: true, value: 184 });
  Object.defineProperty(el, 'clientWidth', { configurable: true, value: 1000 });
  Object.defineProperty(el, 'scrollWidth', { configurable: true, value: 1850 });
}
async function mount(extra?: Record<string, unknown>) {
  history(extra);
  const view = render(createElement(Shelf));
  await act(async () => { if (vi.isFakeTimers()) await vi.advanceTimersByTimeAsync(10); else { await Promise.resolve(); await Promise.resolve(); } });
  const list = view.container.querySelector('.clothesline-list') as HTMLElement;
  sized(list);
  return { ...view, list, main: view.container.querySelector('main') as HTMLElement };
}

describe('history scrolling', () => {
  it('drags the rope sideways: content follows the pointer and clamps both ends', async () => {
    const { list } = await mount();
    list.scrollLeft = 100;
    fireEvent.pointerDown(list, { clientX: 300, button: 0, pointerId: 1 });
    fireEvent.pointerMove(list, { clientX: 240, pointerId: 1 });
    expect(list.scrollLeft).toBe(160);
    fireEvent.pointerMove(list, { clientX: -5000, pointerId: 1 });
    expect(list.scrollLeft).toBe(850);
    fireEvent.pointerUp(list, { pointerId: 1 });
    fireEvent.pointerMove(list, { clientX: 5000, pointerId: 1 });
    expect(list.scrollLeft).toBe(850);
  });
  it('maps horizontal trackpad and vertical wheel input to horizontal movement', async () => {
    const { list } = await mount();
    fireEvent.wheel(list, { deltaX: 60, deltaY: 0 });
    expect(list.scrollLeft).toBe(60);
    fireEvent.wheel(list, { deltaX: 0, deltaY: 30 });
    expect(list.scrollLeft).toBe(90);
    fireEvent.wheel(list, { deltaX: 0, deltaY: -5000 });
    expect(list.scrollLeft).toBe(0);
  });
  it('does not start a rope pull from an image so drag-out keeps its handlers', async () => {
    const { list } = await mount();
    list.scrollLeft = 100;
    const image = screen.getAllByAltText('Captura')[0];
    fireEvent.pointerDown(image, { clientX: 300, button: 0, pointerId: 2 });
    fireEvent.pointerMove(list, { clientX: 200, pointerId: 2 });
    expect(list.scrollLeft).toBe(100);
  });
  it('shows the first visible card as N de M and updates on scroll', async () => {
    const { list } = await mount();
    expect(screen.getByText('1 de 8')).toBeTruthy();
    list.scrollLeft = 230;
    fireEvent.scroll(list);
    expect(screen.getByText('2 de 8')).toBeTruthy();
  });
  it('starts a landing spring only for full animation and stops scheduling frames', async () => {
    vi.useFakeTimers();
    const request = vi.spyOn(window, 'requestAnimationFrame');
    await mount({ animation: 'Full' });
    await vi.advanceTimersByTimeAsync(3000);
    expect(request).toHaveBeenCalled();
    const count = request.mock.calls.length;
    await vi.advanceTimersByTimeAsync(100);
    expect(request).toHaveBeenCalledTimes(count);
    request.mockRestore();
  });
  it('does not start a landing spring with reduced animation', async () => {
    vi.useFakeTimers();
    const request = vi.spyOn(window, 'requestAnimationFrame');
    await mount({ animation: 'Reduced' });
    await vi.advanceTimersByTimeAsync(3000);
    expect(request).not.toHaveBeenCalled();
    request.mockRestore();
  });
  it('hides the native scrollbar in history mode', async () => {
    const { list } = await mount();
    expect(list.classList.contains('clothesline-full')).toBe(true);
    expect(list.style.overflowX).toBe('hidden');
    expect(list.style.overflowY).toBe('hidden');
  });
  it('glides after a fast release when animation is Full, and not at all when animation is None', async () => {
    vi.useFakeTimers();
    const { list } = await mount();
    fireEvent.pointerDown(list, { clientX: 600, button: 0, pointerId: 4 });
    await vi.advanceTimersByTimeAsync(16);
    fireEvent.pointerMove(list, { clientX: 500, pointerId: 4 });
    await vi.advanceTimersByTimeAsync(16);
    fireEvent.pointerUp(list, { clientX: 500, pointerId: 4 });
    const released = list.scrollLeft;
    await vi.advanceTimersByTimeAsync(160);
    expect(list.scrollLeft).toBeGreaterThan(released);
    vi.clearAllMocks();
    cleanup();
    const still = await mount({ animation: 'None' });
    still.list.scrollLeft = 300;
    fireEvent.pointerDown(still.list, { clientX: 600, button: 0, pointerId: 6 });
    await vi.advanceTimersByTimeAsync(16);
    fireEvent.pointerMove(still.list, { clientX: 500, pointerId: 6 });
    await vi.advanceTimersByTimeAsync(16);
    fireEvent.pointerUp(still.list, { clientX: 500, pointerId: 6 });
    const stopped = still.list.scrollLeft;
    await vi.advanceTimersByTimeAsync(300);
    expect(still.list.scrollLeft).toBe(stopped);
    vi.useRealTimers();
  });
});

describe('shelf deletion and viewer interaction', () => {
  it('confirms or cancels deletion from card actions and holds the window timer', async () => {
    vi.useFakeTimers();
    const { main } = await mount({ animation: 'None' });
    const card = screen.getAllByAltText('Captura')[0].closest('article')!;
    fireEvent.click(within(card).getByRole('button', { name: 'Eliminar' }));
    const dialog = screen.getByRole('dialog');
    expect(within(dialog).getByText('¿Eliminar esta captura de forma permanente?')).toBeTruthy();
    fireEvent.pointerLeave(main);
    await vi.advanceTimersByTimeAsync(15000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    fireEvent.click(within(dialog).getByText('Cancelar'));
    expect(mocks.invoke).not.toHaveBeenCalledWith('delete_capture', { id: '0' });
    fireEvent.contextMenu(card);
    fireEvent.click(within(card.querySelector('.shelf-menu') as HTMLElement).getByText('Eliminar'));
    fireEvent.click(within(screen.getByRole('dialog')).getByText('Eliminar'));
    await act(async () => { await Promise.resolve(); });
    expect(mocks.invoke).toHaveBeenCalledWith('delete_capture', { id: '0' });
  });
  it('initializes the viewer hold from a snapshot and opens on a click but not a drag', async () => {
    vi.useFakeTimers();
    await mount({ viewerOpen: true, animation: 'None' });
    const image = screen.getAllByAltText('Captura')[0];
    await vi.advanceTimersByTimeAsync(15000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    fireEvent.pointerDown(image, { button: 0, pointerId: 1, clientX: 0 });
    fireEvent.pointerUp(image, { button: 0, pointerId: 1, clientX: 0 });
    expect(mocks.invoke).toHaveBeenCalledWith('open_viewer', { id: '0' });
    mocks.invoke.mockClear();
    fireEvent.pointerDown(image, { button: 0, pointerId: 1, clientX: 0 });
    fireEvent.pointerMove(image, { buttons: 1, pointerId: 1, clientX: 10 });
    fireEvent.pointerUp(image, { button: 0, pointerId: 1, clientX: 10 });
    expect(mocks.invoke).toHaveBeenCalledWith('drag_capture', { id: '0' });
    expect(mocks.invoke).not.toHaveBeenCalledWith('open_viewer', { id: '0' });
  });
  it('does not open on a single click while viewer is closed', async () => {
    await mount({ viewerOpen: false });
    const image = screen.getAllByAltText('Captura')[0];
    fireEvent.pointerDown(image, { button: 0, pointerId: 1 });
    fireEvent.pointerUp(image, { button: 0, pointerId: 1 });
    expect(mocks.invoke).not.toHaveBeenCalledWith('open_viewer', { id: '0' });
  });
});

describe('history lifecycle', () => {
  it('recovers from a lost pointerup after inactivity and restarts the full dismissal duration', async () => {
    vi.useFakeTimers();
    const { main } = await mount({ durationSeconds: 2, animation: 'None' });
    fireEvent.pointerDown(main, { button: 0, pointerId: 3 });
    await vi.advanceTimersByTimeAsync(9000);
    fireEvent.pointerMove(main, { clientX: 5, clientY: 5 });
    await vi.advanceTimersByTimeAsync(9000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    await vi.advanceTimersByTimeAsync(3500);
    expect(mocks.invoke.mock.calls.filter(([name]) => name === 'shelf_dismiss')).toHaveLength(1);
  });
  it.each(['pointerLeave', 'blur', 'dragEnd', 'lostPointerCapture'] as const)('releases a held pointer on %s', async event => {
    vi.useFakeTimers();
    const { main } = await mount({ animation: 'None' });
    fireEvent.pointerDown(main, { button: 0, pointerId: 3 });
    if (event === 'blur') fireEvent.blur(window);
    else fireEvent[event](main);
    await vi.advanceTimersByTimeAsync(1250);
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
  it('provides a visible explicit close control', async () => {
    await mount();
    fireEvent.click(screen.getByRole('button', { name: '✕ Cerrar' }));
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
  it('does not close cards on their own timers and dismisses the window once', async () => {
    vi.useFakeTimers();
    await mount();
    await vi.advanceTimersByTimeAsync(3000);
    expect(mocks.invoke.mock.calls.filter(([name]) => name === 'shelf_close')).toHaveLength(0);
    expect(mocks.invoke.mock.calls.filter(([name]) => name === 'shelf_dismiss')).toHaveLength(1);
  });
  it('never dismisses with persistence enabled', async () => {
    vi.useFakeTimers();
    await mount({ persistIndefinitely: true });
    await vi.advanceTimersByTimeAsync(5000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
  });
  it('pauses the window timeout while hovered', async () => {
    vi.useFakeTimers();
    const { main } = await mount({ durationSeconds: 2 });
    fireEvent.pointerOver(main);
    fireEvent.pointerOut(main, { relatedTarget: null });
    fireEvent.pointerOver(main);
    await vi.advanceTimersByTimeAsync(5000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    fireEvent.pointerOut(main, { relatedTarget: null });
    await vi.advanceTimersByTimeAsync(2500);
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
  it('pauses while scrolling and while a drag is held', async () => {
    vi.useFakeTimers();
    const { main, list } = await mount({ durationSeconds: 2 });
    fireEvent.wheel(list, { deltaY: 40 });
    await vi.advanceTimersByTimeAsync(1900);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    fireEvent.pointerDown(main, { button: 0, pointerId: 3 });
    await vi.advanceTimersByTimeAsync(5000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    fireEvent.pointerUp(window, { pointerId: 3 });
    await vi.advanceTimersByTimeAsync(1000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    await vi.advanceTimersByTimeAsync(1250);
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
  it('restarts the full duration after wheel settling', async () => {
    vi.useFakeTimers();
    const { list } = await mount();
    await vi.advanceTimersByTimeAsync(750);
    fireEvent.wheel(list, { deltaY: 40 });
    await vi.advanceTimersByTimeAsync(1400);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    await vi.advanceTimersByTimeAsync(500);
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
  it('does not dismiss during inertia and restarts after it stops', async () => {
    vi.useFakeTimers();
    const { list } = await mount();
    fireEvent.pointerDown(list, { clientX: 600, button: 0, pointerId: 4 });
    await vi.advanceTimersByTimeAsync(16);
    fireEvent.pointerMove(list, { clientX: 550, pointerId: 4 });
    fireEvent.pointerUp(list, { pointerId: 4 });
    await vi.advanceTimersByTimeAsync(1000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    await vi.advanceTimersByTimeAsync(2000);
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
  it('keeps the viewer hold after pointer safety reset and restarts after viewer closes', async () => {
    vi.useFakeTimers();
    const { main } = await mount({ durationSeconds: 2, animation: 'None' });
    const callback = mocks.listen.mock.calls.find(([name]) => name === 'viewer-state')?.[1];
    act(() => callback({ payload: { open: true } }));
    fireEvent.pointerDown(main, { button: 0, pointerId: 3 });
    await vi.advanceTimersByTimeAsync(30000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    act(() => callback({ payload: { open: false } }));
    await vi.advanceTimersByTimeAsync(1750);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    await vi.advanceTimersByTimeAsync(500);
    expect(mocks.invoke.mock.calls.filter(([name]) => name === 'shelf_dismiss')).toHaveLength(1);
  });
  it('holds dismissal while the viewer is open and restarts the full duration after closing', async () => {
    vi.useFakeTimers();
    await mount({ durationSeconds: 2 });
    const callback = mocks.listen.mock.calls.find(([name]) => name === 'viewer-state')?.[1];
    expect(callback).toBeDefined();
    await vi.advanceTimersByTimeAsync(1000);
    act(() => callback({ payload: { open: true } }));
    await vi.advanceTimersByTimeAsync(5000);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    act(() => callback({ payload: { open: false } }));
    await vi.advanceTimersByTimeAsync(1750);
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_dismiss');
    await vi.advanceTimersByTimeAsync(500);
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
  it('dismisses on Escape in history mode', async () => {
    await mount();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss');
  });
});
