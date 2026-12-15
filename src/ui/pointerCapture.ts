export function capturePointer(el: Element, id: number) {
  try { el.setPointerCapture?.(id); }
  catch (error) { if (!(error instanceof DOMException && error.name === 'NotFoundError')) throw error; }
}

export function releasePointer(el: Element, id: number) {
  try { el.releasePointerCapture?.(id); }
  catch (error) { if (!(error instanceof DOMException && error.name === 'NotFoundError')) throw error; }
}
