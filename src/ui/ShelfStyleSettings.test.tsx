// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { ShelfStyleSettings } from './ShelfStyleSettings';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
afterEach(cleanup);

it('offers and persists the full-width clothesline', async () => {
  invoke.mockReset().mockResolvedValueOnce({ shelfStyle: 'Classic' }).mockResolvedValueOnce(undefined);
  render(<ShelfStyleSettings />);
  const input = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Estilo de la bandeja' });
  await waitFor(() => expect(input.disabled).toBe(false));
  expect(screen.getByRole('option', { name: 'Tendedero a pantalla completa' })).toBeTruthy();
  fireEvent.change(input, { target: { value: 'ClotheslineFull' } });
  await waitFor(() => expect(invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfStyle', value: 'ClotheslineFull' }));
});
it('loads the saved style and persists a new selection through the main settings command', async () => {
  invoke.mockResolvedValueOnce({ shelfStyle: 'List' }).mockResolvedValueOnce(undefined);
  render(<ShelfStyleSettings />);
  const input = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Estilo de la bandeja' });
  await waitFor(() => expect(input.value).toBe('List'));
  fireEvent.change(input, { target: { value: 'Clothesline' } });
  await waitFor(() => expect(input.value).toBe('Clothesline'));
  expect(invoke.mock.calls).toEqual([
    ['get_shelf_settings'],
    ['set_shelf_setting', { key: 'shelfStyle', value: 'Clothesline' }],
  ]);
});
