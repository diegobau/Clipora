export const DEFAULT_SHELF_HOTKEY = 'Ctrl+Shift+5';

type KeyEvent = Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey'>;

export function acceleratorFromKeydown(event: KeyEvent): string | null {
  const modifiers = [event.ctrlKey && 'Ctrl', event.shiftKey && 'Shift', event.altKey && 'Alt', event.metaKey && 'Super'].filter(Boolean);
  const key = /^Key[A-Z]$/.test(event.code) ? event.code.slice(3) : /^Digit[0-9]$/.test(event.code) ? event.code.slice(5) : /^(F([1-9]|1[0-2])|Space|Enter|Tab|Escape|ArrowUp|ArrowDown|ArrowLeft|ArrowRight)$/.test(event.code) ? event.code : null;
  return modifiers.length && key ? [...modifiers, key].join('+') : null;
}

export function validateHotkey(value: string): string | null {
  const parts = value.split('+');
  const key = parts.pop();
  if (!key || !parts.length || parts.some(part => !['Ctrl', 'Shift', 'Alt', 'Super'].includes(part))) return 'Atajo inválido: usa un modificador y una tecla';
  if (parts.includes('Super')) return 'Los atajos con la tecla Windows están reservados';
  if (parts.length === 2 && parts.includes('Ctrl') && parts.includes('Shift') && key === '4') return 'Este atajo ya se usa para capturar';
  return null;
}
