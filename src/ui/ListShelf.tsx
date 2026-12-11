import { convertFileSrc } from '@tauri-apps/api/core';
import { CaptureActions } from './CaptureActions';
import { useShelf } from './useShelf';

type Engine = ReturnType<typeof useShelf>;

export function ListShelf({ shelf }: { shelf: Engine }) {
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  return <div className="shelf-list">{items.map(item => <article key={`${item.capture.id}-${item.addedAt}`} className="shelf-item" style={{ height: 48, display: 'flex', alignItems: 'center', gap: 6 }}>
    <img src={convertFileSrc(`thumb-${item.capture.id}`, 'clipora')} alt="Captura" draggable={false} style={{ width: 48, height: 48, flexShrink: 0 }} />
    <div>{item.capture.width} × {item.capture.height} · {new Date(item.addedAt).toLocaleTimeString()}</div>
    <CaptureActions id={item.capture.id} pinned={item.pinned} toast={shelf.setMessage} close={shelf.closeCapture} pin={shelf.togglePin} />
  </article>)}</div>;
}
