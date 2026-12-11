// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createElement } from 'react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { Shelf } from './Shelf';
import { useShelfSettings } from '../shelfSettings';

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), convertFileSrc: vi.fn((value: string) => value) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: mocks.convertFileSrc }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));

afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe('List shelf', () => {
  it('shows visible rows with thumbnails, dimensions, time and working actions', async () => {
    const first = { capture: { id: 'first', width: 640, height: 480 }, pinned: false, addedAt: 1000 };
    const second = { capture: { id: 'second', width: 320, height: 200 }, pinned: true, addedAt: 2000 };
    const hidden = { capture: { id: 'hidden', width: 1, height: 1 }, pinned: false, addedAt: 3000 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [first, second, hidden], visibleItems: [first, second], total: 3, maxVisible: 2 } : name === 'get_shelf_settings' ? { shelfStyle: 'List' } : undefined));
    useShelfSettings.setState({ shelfStyle: 'List' });
    const { container } = render(createElement(Shelf));
    expect(await screen.findByText(`640 × 480 · ${new Date(first.addedAt).toLocaleTimeString()}`)).toBeTruthy();
    expect(screen.getByText(`320 × 200 · ${new Date(second.addedAt).toLocaleTimeString()}`)).toBeTruthy();
    expect(container.querySelectorAll('article.shelf-item')).toHaveLength(2);
    expect(mocks.convertFileSrc).toHaveBeenCalledWith('thumb-first', 'clipora');
    expect(mocks.convertFileSrc).toHaveBeenCalledWith('thumb-second', 'clipora');
    const row = screen.getByText(`640 × 480 · ${new Date(first.addedAt).toLocaleTimeString()}`).closest('article')!;
    fireEvent.click(within(row).getByText('Copiar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('copy_capture_to_clipboard', { id: 'first' }));
    fireEvent.click(within(row).getByText('Fijar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_toggle_pin', { id: 'first' }));
    fireEvent.click(within(row).getByRole('button', { name: 'Cerrar' }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_close', { id: 'first' }));
    fireEvent.click(screen.getByText('(+2 más)'));
    expect(await screen.findByText(`1 × 1 · ${new Date(hidden.addedAt).toLocaleTimeString()}`)).toBeTruthy();
  });
});
