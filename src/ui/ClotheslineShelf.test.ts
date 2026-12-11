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

describe('Clothesline shelf', () => {
  it('shows photos and dimensions, supports actions and expands', async () => {
    const first = { capture: { id: 'first', width: 640, height: 480 }, pinned: false, addedAt: 1000 };
    const second = { capture: { id: 'second', width: 320, height: 200 }, pinned: true, addedAt: 2000 };
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [first, second], visibleItems: [first], total: 2, maxVisible: 1 } : name === 'get_shelf_settings' ? { shelfStyle: 'Clothesline' } : undefined));
    useShelfSettings.setState({ shelfStyle: 'Clothesline' });
    render(createElement(Shelf));
    const row = (await screen.findByText('640 × 480')).closest('article')!;
    expect(within(row).getByAltText('Captura')).toBeTruthy();
    expect(mocks.convertFileSrc).toHaveBeenCalledWith('thumb-first', 'clipora');
    fireEvent.click(within(row).getByText('Copiar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('copy_capture_to_clipboard', { id: 'first' }));
    fireEvent.click(within(row).getByText('Fijar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_toggle_pin', { id: 'first' }));
    fireEvent.click(within(row).getByRole('button', { name: 'Cerrar' }));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_close', { id: 'first' }));
    fireEvent.click(screen.getByText('(+1 más)'));
    expect(await screen.findByText('320 × 200')).toBeTruthy();
  });
  it('handles an empty shelf', async () => {
    mocks.listen.mockResolvedValue(() => {});
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [], visibleItems: [], total: 0, maxVisible: 3 } : name === 'get_shelf_settings' ? { shelfStyle: 'Clothesline' } : undefined));
    useShelfSettings.setState({ shelfStyle: 'Clothesline' });
    const { container } = render(createElement(Shelf));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('shelf_state'));
    expect(container.querySelectorAll('article')).toHaveLength(0);
  });
});
