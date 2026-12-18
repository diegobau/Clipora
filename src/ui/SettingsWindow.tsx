import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ShelfStyleSettings } from './ShelfStyleSettings';
import { MonitorPanel } from './MonitorPanel';
import { useShelfSettings, type ShelfSettings } from '../shelfSettings';
import { useTheme } from './useTheme';
import { acceleratorFromKeydown, DEFAULT_SHELF_HOTKEY, validateHotkey } from './hotkey';

export function SettingsWindow() {
  const appearance = useTheme();
  const theme = useShelfSettings(state => state.theme);
  const position = useShelfSettings(state => state.shelfPosition);
  const fullPosition = useShelfSettings(state => state.shelfFullPosition);
  const fullOffset = useShelfSettings(state => state.shelfFullOffsetPx);
  const historyDays = useShelfSettings(state => state.shelfHistoryDays);
  const maxVisible = useShelfSettings(state => state.shelfMaxVisible);
  const duration = useShelfSettings(state => state.shelfDurationSeconds);
  const persist = useShelfSettings(state => state.shelfPersistIndefinitely);
  const copyOnCapture = useShelfSettings(state => state.copyOnCapture);
  const allowShelfCapture = useShelfSettings(state => state.allowShelfCapture);
  const shelfHotkey = useShelfSettings(state => state.shelfHotkey);
  const shelfHotkeyError = useShelfSettings(state => state.shelfHotkeyError);
  const opacity = useShelfSettings(state => state.shelfOpacity);
  const animation = useShelfSettings(state => state.shelfAnimation);
  const setField = useShelfSettings(state => state.setField);
  const [autostart, setAutostart] = useState<boolean | null>(null);
  const [error, setError] = useState('');
  const [hotkey, setHotkey] = useState<string | null>(null);
  const [savingHotkey, setSavingHotkey] = useState(false);
  const saveHotkey = (value: string | null) => {
    const invalid = value ? validateHotkey(value) : null;
    if (invalid) { setError(invalid); return; }
    setSavingHotkey(true);
    void setField('shelfHotkey', value).then(() => { setError(''); useShelfSettings.setState({ shelfHotkeyError: null }); }).catch(e => setError(String(e))).finally(() => setSavingHotkey(false));
  };
  useEffect(() => { void invoke<boolean>('get_autostart').then(setAutostart).catch(e => setError(String(e))); void invoke<string | null>('hotkey_error').then(setHotkey).catch(e => setHotkey(String(e))); }, []);
  return <main className="app-shell" data-theme={appearance}><section className="content"><h1>Configuración</h1>
    <section className="settings-group" aria-labelledby="settings-shelf"><h2 id="settings-shelf">Bandeja</h2>
    <ShelfStyleSettings />
    <label>Posición <select value={position} onChange={e => { void setField('shelfPosition', e.target.value as ShelfSettings['shelfPosition']).catch(e => setError(String(e))); }}><option value="BottomRight">Abajo derecha</option><option value="BottomLeft">Abajo izquierda</option><option value="TopRight">Arriba derecha</option><option value="TopLeft">Arriba izquierda</option></select></label>
    <label>Posición del tendedero completo <select value={fullPosition} onChange={e => { void setField('shelfFullPosition', e.target.value as ShelfSettings['shelfFullPosition']).catch(e => setError(String(e))); }}><option value="TopRight">Arriba</option><option value="BottomRight">Abajo</option></select></label>
    <label>Margen vertical <input type="number" min={0} max={400} value={fullOffset} onChange={e => { const value = Number(e.target.value); if (Number.isInteger(value) && value >= 0 && value <= 400) void setField('shelfFullOffsetPx', value).catch(e => setError(String(e))); }} /></label>
    <label>Días de historial <select value={historyDays} onChange={e => { void setField('shelfHistoryDays', Number(e.target.value)).catch(e => setError(String(e))); }}><option value={1}>1</option><option value={3}>3</option><option value={7}>7</option><option value={30}>30</option><option value={90}>90</option><option value={0}>Todo</option></select></label>
    <button className="button" onClick={() => { void invoke('open_shelf').catch(e => setError(String(e))); }}>Mostrar tendedero</button>
    <label><input type="checkbox" checked={allowShelfCapture} onChange={e => { void setField('allowShelfCapture', e.target.checked).catch(e => setError(String(e))); }} /> Permitir que Clipora aparezca en capturas y grabaciones de pantalla</label>
    <label>Máximo visible <select value={maxVisible} onChange={e => { void setField('shelfMaxVisible', Number(e.target.value)).catch(e => setError(String(e))); }}><option value={1}>1</option><option value={2}>2</option><option value={3}>3</option></select></label>
    <label>Duración (segundos) <input type="number" min={1} max={3600} value={duration} onChange={e => { const value = Number(e.target.value); if (Number.isInteger(value) && value >= 1 && value <= 3600) void setField('shelfDurationSeconds', value).catch(e => setError(String(e))); }} /></label>
    <label><input type="checkbox" checked={persist} onChange={e => { void setField('shelfPersistIndefinitely', e.target.checked).catch(e => setError(String(e))); }} /> Permanencia indefinida</label>
    <label>Opacidad <input type="range" min={0.1} max={1} step={0.05} value={opacity} onChange={e => { void setField('shelfOpacity', Number(e.target.value)).catch(e => setError(String(e))); }} /></label>
    <label>Animaciones <select value={animation} onChange={e => { void setField('shelfAnimation', e.target.value as ShelfSettings['shelfAnimation']).catch(e => setError(String(e))); }}><option value="Full">Completas</option><option value="Reduced">Reducidas</option><option value="None">Ninguna</option></select></label>
    <button className="button" onClick={() => { void invoke('show_test_thumbnail').catch(e => setError(String(e))); }}>Mostrar miniatura de prueba</button>
    </section>
    <section className="settings-group" aria-labelledby="settings-appearance"><h2 id="settings-appearance">Apariencia</h2>
    <label>Tema <select value={theme} onChange={e => { void setField('theme', e.target.value as ShelfSettings['theme']).catch(e => setError(String(e))); }}><option value="System">Sistema</option><option value="Dark">Oscuro</option><option value="Light">Claro</option></select></label>
    </section>
    <section className="settings-group" aria-labelledby="settings-clipboard"><h2 id="settings-clipboard">Portapapeles</h2><MonitorPanel onError={setError} />
    <label><input type="checkbox" checked={copyOnCapture} onChange={e => { void setField('copyOnCapture', e.target.checked).catch(e => setError(String(e))); }} /> Copiar al capturar</label></section>
    <section className="settings-group" aria-labelledby="settings-system"><h2 id="settings-system">Sistema</h2>
    <p role="status">Ctrl+Shift+4: {hotkey ?? 'disponible'}</p>
    <label>Atajo para mostrar el tendedero <input readOnly value={shelfHotkey ?? 'Desactivado'} disabled={savingHotkey} onKeyDown={e => { e.preventDefault(); const value = acceleratorFromKeydown(e.nativeEvent); if (value && !e.repeat) saveHotkey(value); }} /></label>
    <p>Presiona una combinación con un modificador y una tecla. Las combinaciones con Windows están reservadas.</p>
    {shelfHotkeyError && <p role="alert">{shelfHotkeyError}</p>}
    <button className="button" disabled={savingHotkey} onClick={() => saveHotkey(null)}>Desactivar atajo</button>
    <button className="button" disabled={savingHotkey} onClick={() => saveHotkey(DEFAULT_SHELF_HOTKEY)}>Restablecer</button>
    <button className="button" onClick={() => { void invoke('start_capture').catch(e => setError(String(e))); }}>Realizar captura</button>
    <label><input type="checkbox" checked={autostart ?? false} disabled={autostart === null} onChange={e => { const enabled = e.target.checked; void invoke('set_autostart', { enabled }).then(() => setAutostart(enabled)).catch(e => setError(String(e))); }} /> Iniciar con el sistema</label>
    </section>
    {error && <p role="alert">{error}</p>}
  </section></main>;
}
