import { useLayoutEffect, useRef, useState, type PointerEvent, type WheelEvent } from 'react';
import { useShelf } from './useShelf';
import { capturePointer, releasePointer } from './pointerCapture';
import { CaptureCard } from './CaptureCard';
import { clampScroll, HISTORY_CARD_WIDTH, inertiaStep, positionLabel, ropeScrollLeft, wheelScrollLeft } from './historyView';
import { imageWeight, ropeSag, springPosition } from './ropePhysics';

type Engine = ReturnType<typeof useShelf>;
type RopeDrag = { pointerId: number; startX: number; startScroll: number; lastX: number; lastT: number; velocity: number };
const FRAME_MS = 16;
// A pause before release means the rope stopped moving; releasing then should not throw the cards.
const FLING_STALE_MS = 80;
const ENTER_CLASSES = ['clothesline-drop', 'clothesline-slide', 'clothesline-fade'];

export function ClotheslineShelf({ shelf, onInertiaChange }: { shelf: Engine; onInertiaChange?: (active: boolean) => void }) {
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  const history = shelf.mode === 'history';
  // One row, scrolled sideways: the full-width style and the history view share this layout.
  const horizontal = history || shelf.style === 'ClotheslineFull';
  const animation = shelf.animation ?? 'Full';
  const scroller = useRef<HTMLDivElement>(null);
  const drag = useRef<RopeDrag | null>(null);
  const fling = useRef<number | undefined>(undefined);
  const placed = useRef(new Map<string, number>());
  const springs = useRef(new Map<HTMLElement, { timer?: number; frame?: number }>());
  const land = (row: HTMLElement, weight: number, sag: number, delay: number) => {
    if (animation !== 'Full' || window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) return;
    const state: { timer?: number; frame?: number } = {};
    springs.current.set(row, state);
    state.timer = window.setTimeout(() => {
      let start: number | undefined;
      const frame = (now: number) => {
        start ??= now;
        const elapsed = now - start;
        const offset = elapsed >= 2000 ? 0 : springPosition(elapsed, weight);
        row.style.setProperty('--sag', `${sag + offset}px`);
        row.querySelector('path')?.setAttribute('d', `M 0 1 Q 115 ${1 + (sag + offset) * 2} 230 1`);
        if (elapsed < 2000 && row.isConnected) state.frame = window.requestAnimationFrame(frame);
        else springs.current.delete(row);
      };
      state.frame = window.requestAnimationFrame(frame);
    }, delay + (650 + weight * 150) / 2);
  };
  const [position, setPosition] = useState('');

  const sync = (el: HTMLDivElement) => setPosition(positionLabel(el.scrollLeft, HISTORY_CARD_WIDTH, shelf.items.length));
  const stopFling = () => { if (fling.current !== undefined) { window.clearTimeout(fling.current); fling.current = undefined; onInertiaChange?.(false); } };
  const glide = (el: HTMLDivElement, velocity: number) => {
    stopFling();
    if (animation !== 'Full' || velocity === 0) return;
    let current = velocity;
    onInertiaChange?.(true);
    const frame = () => {
      const before = el.scrollLeft;
      const step = inertiaStep(current, FRAME_MS);
      el.scrollLeft = clampScroll(before + step.delta, el.scrollWidth, el.clientWidth);
      sync(el);
      current = step.velocity;
      fling.current = current !== 0 && el.scrollLeft !== before ? window.setTimeout(frame, FRAME_MS) : undefined;
      if (fling.current === undefined) onInertiaChange?.(false);
    };
    fling.current = window.setTimeout(frame, FRAME_MS);
  };

  // Rope drag: start on the rope background (never on a card, so image drag-out keeps its own handlers).
  const ropeDown = (event: PointerEvent<HTMLDivElement>) => {
    const el = scroller.current;
    if (!horizontal || !el || event.button !== 0 || (event.target as HTMLElement).closest('.shelf-item')) return;
    stopFling();
    drag.current = { pointerId: event.pointerId, startX: event.clientX, startScroll: el.scrollLeft, lastX: event.clientX, lastT: Date.now(), velocity: 0 };
    capturePointer(el, event.pointerId);
  };
  const ropeMove = (event: PointerEvent<HTMLDivElement>) => {
    const el = scroller.current;
    const pull = drag.current;
    if (!el || !pull || pull.pointerId !== event.pointerId) return;
    const now = Date.now();
    // Scroll moves opposite to the pointer; velocity is kept in px per ms for the glide.
    pull.velocity = -(event.clientX - pull.lastX) / Math.max(1, now - pull.lastT);
    pull.lastX = event.clientX;
    pull.lastT = now;
    el.scrollLeft = ropeScrollLeft(pull.startScroll, pull.startX, event.clientX, el.scrollWidth, el.clientWidth);
    sync(el);
  };
  const ropeUp = (event: PointerEvent<HTMLDivElement>) => {
    const el = scroller.current;
    const pull = drag.current;
    if (!el || !pull || pull.pointerId !== event.pointerId) return;
    drag.current = null;
    releasePointer(el, event.pointerId);
    glide(el, Date.now() - pull.lastT > FLING_STALE_MS ? 0 : pull.velocity);
  };
  const onWheel = (event: WheelEvent<HTMLDivElement>) => {
    const el = scroller.current;
    if (!horizontal || !el) return;
    stopFling();
    el.scrollLeft = wheelScrollLeft(el.scrollLeft, event.deltaX, event.deltaY, el.scrollWidth, el.clientWidth);
    sync(el);
  };

  // Arrival and reflow: new cards drop with a pendulum swing, the others slide to their new place (FLIP on offsetLeft).
  useLayoutEffect(() => {
    const el = scroller.current;
    if (!el) return;
    const next = new Map<string, number>();
    for (const row of Array.from(el.querySelectorAll<HTMLElement>('.clothesline-row'))) {
      const key = row.dataset.key ?? '';
      const left = row.offsetLeft;
      next.set(key, left);
      if (!horizontal || animation === 'None') continue;
      const before = placed.current.get(key);
      if (before === undefined) {
        row.classList.add(animation === 'Full' ? 'clothesline-drop' : 'clothesline-fade');
        if (animation === 'Full') {
          const index = items.findIndex(item => `${item.capture.id}-${item.addedAt}` === key);
          const item = items[index];
          if (item) { const weight = imageWeight(item.capture.width, item.capture.height); land(row, weight, ropeSag(weight), Math.min(index, 8) * 55); }
        }
      }
      else if (before !== left && animation === 'Full') {
        row.style.setProperty('--shift', `${before - left}px`);
        row.classList.add('clothesline-slide');
      }
    }
    placed.current = next;
  });
  useLayoutEffect(() => () => {
    stopFling();
    for (const state of springs.current.values()) { window.clearTimeout(state.timer); if (state.frame !== undefined) window.cancelAnimationFrame(state.frame); }
    springs.current.clear();
  }, []);

  return <>
    <div ref={scroller} className={`shelf-list clothesline-list${shelf.expanded && !horizontal ? ' clothesline-expanded' : ''}${horizontal ? ' clothesline-full' : ''}${history ? ' clothesline-rope' : ''}`}
      style={{ overflowX: horizontal ? 'hidden' : undefined, overflowY: horizontal || !shelf.expanded ? 'hidden' : 'auto' }}
      onScroll={() => { if (scroller.current) sync(scroller.current); }} onWheel={onWheel}
      onPointerDown={ropeDown} onPointerMove={ropeMove} onPointerUp={ropeUp} onPointerCancel={ropeUp}>
      {items.map((item, index) => {
        const key = `${item.capture.id}-${item.addedAt}`;
        const weight = imageWeight(item.capture.width, item.capture.height);
        const sag = ropeSag(weight);
        return <div className="clothesline-row" data-key={key} key={key} style={{ '--sag': `${sag}px`, '--weight': weight, '--delay': `${Math.min(index, 8) * 55}ms` } as React.CSSProperties}
          onAnimationEnd={event => { if (event.target === event.currentTarget) event.currentTarget.classList.remove(...ENTER_CLASSES); }}>
          {horizontal && <svg className="clothesline-curve" viewBox="0 0 230 16" preserveAspectRatio="none" aria-hidden="true"><path d={`M 0 1 Q 115 ${1 + sag * 2} 230 1`} /></svg>}
          <CaptureCard item={item} viewerOpen={shelf.viewerOpen} confirming={shelf.deleteId !== null} remove={shelf.setDeleteId} toast={shelf.setMessage} close={shelf.closeCapture} pin={shelf.togglePin} durationSeconds={shelf.durationSeconds} persistIndefinitely={shelf.persistIndefinitely} variant="clothesline" index={index} timed={!history} />
        </div>;
      })}
    </div>
    {history && <div className="shelf-position" role="status">{position || positionLabel(0, HISTORY_CARD_WIDTH, shelf.items.length)}</div>}
  </>;
}
