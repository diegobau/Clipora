// Relative pull is bounded so unusually large captures cannot distort the shelf.
export function imageWeight(width: number, height: number): number {
  return Math.min(2, Math.max(0.5, Math.sqrt(Math.max(0, width) * Math.max(0, height)) / 1000));
}

export function ropeSag(weight: number): number {
  return 3 * weight;
}

// Damped impulse from a landing: positive is downward; time is milliseconds.
export function springPosition(elapsedMs: number, weight: number): number {
  const seconds = Math.max(0, elapsedMs) / 1000;
  return Math.min(2, Math.max(0.5, weight)) * 8 * Math.exp(-4 * seconds) * Math.sin(10 * seconds);
}
