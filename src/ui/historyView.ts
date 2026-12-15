// Pure helpers for the full-width history shelf: horizontal rope mapping, inertia and the window dismissal timer.

export const HISTORY_ROW_HEIGHT = 184;
export const HISTORY_CARD_WIDTH = 230;
const INERTIA_FRICTION_PER_FRAME = 0.92;
const INERTIA_FRAME_MS = 16;
const INERTIA_MIN_VELOCITY = 0.02;

export function clampScroll(value: number, contentWidth: number, viewportWidth: number): number {
  const max = Math.max(0, contentWidth - viewportWidth);
  return Math.min(Math.max(0, value), max);
}

// Rope drag: content follows the pointer one-to-one (dragging left reveals older cards on the right).
export function ropeScrollLeft(startScrollLeft: number, startX: number, currentX: number, contentWidth: number, viewportWidth: number): number {
  return clampScroll(startScrollLeft - (currentX - startX), contentWidth, viewportWidth);
}

// Trackpad horizontal swipes and vertical wheel notches both move the rope sideways; the dominant axis wins.
export function wheelScrollLeft(current: number, deltaX: number, deltaY: number, contentWidth: number, viewportWidth: number): number {
  const delta = Math.abs(deltaX) > Math.abs(deltaY) ? deltaX : deltaY;
  return clampScroll(current + delta, contentWidth, viewportWidth);
}

// Velocity is in px per ms. One step advances by velocity * elapsed time and decays by frame-rate-independent friction.
export function inertiaStep(velocity: number, elapsedMs: number): { delta: number; velocity: number } {
  if (velocity === 0) return { delta: 0, velocity: 0 };
  const next = velocity * Math.pow(INERTIA_FRICTION_PER_FRAME, elapsedMs / INERTIA_FRAME_MS);
  if (Math.abs(next) < INERTIA_MIN_VELOCITY) return { delta: velocity * elapsedMs, velocity: 0 };
  return { delta: velocity * elapsedMs, velocity: next };
}

// "N de M": N is the 1-based index of the first card at the left edge of the viewport.
export function positionLabel(scrollLeft: number, stride: number, total: number): string {
  if (total === 0) return '0 de 0';
  const first = Math.min(total, Math.floor(Math.max(0, scrollLeft) / Math.max(1, stride)) + 1);
  return `${first} de ${total}`;
}

export type WindowTimer = { elapsedMs: number; runningSince: number | null };

const elapsedWindow = (timer: WindowTimer, now: number) => timer.elapsedMs + (timer.runningSince === null ? 0 : Math.max(0, now - timer.runningSince));
export const startWindowTimer = (now: number): WindowTimer => ({ elapsedMs: 0, runningSince: now });
export const pauseWindowTimer = (timer: WindowTimer, now: number): WindowTimer => timer.runningSince === null ? timer : { elapsedMs: elapsedWindow(timer, now), runningSince: null };
export const resumeWindowTimer = (timer: WindowTimer, now: number): WindowTimer => timer.runningSince === null ? { ...timer, runningSince: now } : timer;
export const remainingWindowMs = (timer: WindowTimer, now: number, durationMs: number): number => Math.max(0, durationMs - elapsedWindow(timer, now));
