import { useShelf } from './useShelf';
import { CaptureCard } from './CaptureCard';

type Engine = ReturnType<typeof useShelf>;

export function ListShelf({ shelf }: { shelf: Engine }) {
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  return <div className="shelf-list">{items.map(item => <CaptureCard item={item} viewerOpen={shelf.viewerOpen} confirming={shelf.deleteId !== null} remove={shelf.setDeleteId} toast={shelf.setMessage} close={shelf.closeCapture} pin={shelf.togglePin} durationSeconds={shelf.durationSeconds} persistIndefinitely={shelf.persistIndefinitely} variant="list" key={`${item.capture.id}-${item.addedAt}`} />)}</div>;
}
