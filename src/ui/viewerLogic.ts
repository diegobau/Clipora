export function neighbor(ids: string[], id: string, direction: -1 | 1): string | null {
  const index = ids.indexOf(id);
  return index < 0 || !ids.length ? null : ids[(index + direction + ids.length) % ids.length];
}

export const clampZoom = (zoom: number) => Math.max(0.1, Math.min(5, zoom));
export const toggleZoom = (zoom: number | null) => zoom === null ? 1 : null;
