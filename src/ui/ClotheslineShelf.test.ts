// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createElement } from 'react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { Shelf } from './Shelf';
import { CaptureCard } from './CaptureCard';

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), convertFileSrc: vi.fn((value: string) => value) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: mocks.convertFileSrc }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));
afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe('Clothesline shelf', () => {
  it('gives the thumbnail an explicit nonzero frame', () => {
    const item = { capture: { id: 'first', width: 640, height: 480 }, pinned: false, addedAt: 1000 };
    render(createElement(CaptureCard, { item, toast: vi.fn(), close: vi.fn(), pin: vi.fn(), variant: 'clothesline' }));
    const image = screen.getByAltText('Captura') as HTMLImageElement;
    expect(image.style.width).toBe('100%');
    expect(image.style.height).toBe('100%');
    expect(image.style.objectFit).toBe('contain');
  });
  it('shows photos and dimensions, supports actions and expands', async () => {
    const first = { capture: { id: 'first', width: 640, height: 480 }, pinned: false, addedAt: 1000 };
    const second = { capture: { id: 'second', width: 320, height: 200 }, pinned: true, addedAt: 2000 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [first, second], visibleItems: [first], total: 2, maxVisible: 1, style: 'Clothesline' } : undefined));
    render(createElement(Shelf));
    const row = (await screen.findByText('640 × 480')).closest('article')!;
    expect(within(row).getByAltText('Captura')).toBeTruthy();
    expect(mocks.convertFileSrc).toHaveBeenCalledWith('thumb-first', 'clipora');
    expect(row.parentElement?.classList.contains('clothesline-row')).toBe(true);
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_resize', { width: 260, height: 226 }));
    fireEvent.click(within(row).getByText('Copiar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('copy_capture_to_clipboard', { id: 'first' }));
    fireEvent.click(within(row).getByText('Fijar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_toggle_pin', { id: 'first' }));
    fireEvent.click(within(row).getByRole('button', { name: 'Cerrar' }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_close', { id: 'first' }));
    fireEvent.click(screen.getByText('(+1 más)'));
    expect(await screen.findByText('320 × 200')).toBeTruthy();
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_resize', { width: 260, height: 410 }));
  });
  it('enables vertical scrolling only when expanded', async () => {
    const items = Array.from({ length: 5 }, (_, i) => ({ capture: { id: String(i), width: 100 + i, height: 50 }, pinned: true, addedAt: i }));
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items, visibleItems: items.slice(0, 3), total: 5, maxVisible: 3, style: 'Clothesline' } : undefined));
    const { container } = render(createElement(Shelf));
    await screen.findByText('100 × 50');
    const list = container.querySelector('.clothesline-list') as HTMLElement;
    expect(list.style.overflowY).toBe('hidden');
    fireEvent.click(screen.getByText('(+2 más)'));
    expect(await screen.findByText('104 × 50')).toBeTruthy();
    expect(list.style.overflowY).toBe('auto');
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_resize', { width: 260, height: 640 }));
    fireEvent.click(screen.getByText('Ocultar'));
    expect(list.style.overflowY).toBe('hidden');
  });
  it('renders many photos in the full-width clothesline and requests fitted resizing', async () => {
    const items = Array.from({ length: 8 }, (_, i) => ({ capture: { id: String(i), width: 100 + i, height: 50 }, pinned: true, addedAt: i }));
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items, visibleItems: items, total: 8, maxVisible: 24, style: 'ClotheslineFull' } : undefined));
    const { container } = render(createElement(Shelf));
    expect(await screen.findByText('107 × 50')).toBeTruthy();
    expect(container.querySelector('.clothesline-full')).toBeTruthy();
    expect(container.querySelectorAll('article')).toHaveLength(8);
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_resize', { width: 260, height: 226 }));
  });
  it('renders history and dismisses the window without closing cards', async () => {
    const items = Array.from({ length: 4 }, (_, i) => ({ capture: { id: String(i), width: 100 + i, height: 50 }, pinned: false, addedAt: i }));
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { mode: 'history', items, visibleItems: items, total: 4, style: 'ClotheslineFull', persistIndefinitely: true } : undefined));
    render(createElement(Shelf));
    expect(await screen.findByText('103 × 50')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: '✕ Cerrar' }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_dismiss'));
    expect(mocks.invoke).not.toHaveBeenCalledWith('shelf_close_all');
  });
  it('handles an empty shelf', async () => {
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [], visibleItems: [], total: 0, maxVisible: 3, style: 'Clothesline' } : undefined));
    const { container } = render(createElement(Shelf));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_state'));
    expect(container.querySelectorAll('article')).toHaveLength(0);
  });
});
