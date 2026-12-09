export interface Point { x: number; y: number }
export interface Selection { x: number; y: number; width: number; height: number }

export function selectionFromDrag(start: Point, end: Point, scale: number, width: number, height: number): Selection {
  const safeScale = Number.isFinite(scale) && scale > 0 ? scale : 1;
  const left = Math.min(start.x, end.x) * safeScale;
  const top = Math.min(start.y, end.y) * safeScale;
  const right = Math.max(start.x, end.x) * safeScale;
  const bottom = Math.max(start.y, end.y) * safeScale;
  const x = Math.max(0, Math.min(width, Math.floor(left)));
  const y = Math.max(0, Math.min(height, Math.floor(top)));
  const farX = Math.max(x, Math.min(width, Math.ceil(right)));
  const farY = Math.max(y, Math.min(height, Math.ceil(bottom)));
  return { x, y, width: farX - x, height: farY - y };
}
