import { convertFileSrc } from '@tauri-apps/api/core';
import { CaptureActions } from './CaptureActions';
import { useDragPreview } from './DragPreview';
import type { ShelfItem, useShelf } from './useShelf';

type Engine = ReturnType<typeof useShelf>;

function Photo({ item, shelf, index }: { item: ShelfItem; shelf: Engine; index: number }) {
  const drag = useDragPreview(item.capture.id, shelf.setMessage, () => {}, () => {});
  return <article className="shelf-item clothesline-photo" style={{ width: 220, height: 160, padding: '9px 9px 24px', background: '#f3f0e9', borderRadius: 12, transform: `rotate(${index % 2 ? 1 : -1}deg)`, boxShadow: '0 3px 12px #0007' }}>
    <span aria-hidden="true" style={{ position: 'absolute', zIndex: 1, top: -9, left: 'calc(50% - 4px)', width: 8, height: 19, borderRadius: 2, background: '#a8a39a', boxShadow: '0 2px 3px #0006' }} />
    <img src={convertFileSrc(`thumb-${item.capture.id}`, 'clipora')} alt="Captura" draggable={false} style={{ borderRadius: 0, transform: drag.lifted ? 'translateY(-7px) scale(1.04)' : undefined, boxShadow: drag.lifted ? '0 12px 24px #0007' : undefined, transition: 'transform 180ms ease, box-shadow 180ms ease' }} onPointerDown={drag.onPointerDown} onPointerMove={drag.onPointerMove} onPointerUp={drag.onPointerUp} onPointerCancel={drag.onPointerCancel} onLostPointerCapture={drag.onLostPointerCapture} />
    <div style={{ color: '#475569', fontSize: 10 }}>{item.capture.width} × {item.capture.height}</div>
    <CaptureActions id={item.capture.id} pinned={item.pinned} toast={shelf.setMessage} close={shelf.closeCapture} pin={shelf.togglePin} />
  </article>;
}

export function ClotheslineShelf({ shelf }: { shelf: Engine }) {
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  return <div className="shelf-list" style={{ padding: '12px 10px', gap: 16, background: 'linear-gradient(90deg, transparent 18px, #a8a39a 18px, #a8a39a 20px, transparent 20px)' }}>
    <style>{`.clothesline-photo img:hover { transform: translateY(-4px) scale(1.02); box-shadow: 0 8px 18px #0006; }`}</style>
    {items.map((item, index) => <div className="shelf-entry" key={`${item.capture.id}-${item.addedAt}`}><Photo item={item} shelf={shelf} index={index} /></div>)}
  </div>;
}
