import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { monitorAction, monitorLabel, type MonitorState } from '../monitor';
import { Button } from './Button';

type DiagnosticInfo = {
  version: string;
  commit: string;
  monitor_running: boolean;
  monitor_consent: boolean | null;
  monitor_paused: boolean;
  last_event: string | null;
  last_error: string | null;
  diagnostic_logs: string[];
  shelf_items: number;
  shelf_visible: number;
};

export function MonitorPanel({ onError }: { onError: (message: string) => void }) {
  const [state, setState] = useState<MonitorState | null>(null);
  const [diagnostics, setDiagnostics] = useState<DiagnosticInfo | null>(null);
  const [diagnosticsOpen, setDiagnosticsOpen] = useState(false);
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);

  const refreshState = useCallback(async () => {
    try { setState(await invoke<MonitorState>('get_monitor_state')); } catch { /* Keep last known state. */ }
  }, []);

  useEffect(() => {
    void refreshState();
  }, [refreshState]);

  const update = async (command: string, args: Record<string, boolean>) => {
    setBusy(true);
    try {
      await invoke(command, args);
      setState(await invoke<MonitorState>('get_monitor_state'));
      setAsking(false);
    } catch (error) {
      onError(error instanceof Error ? error.message : String(error));
      try { setState(await invoke<MonitorState>('get_monitor_state')); } catch { /* Keep the last known state. */ }
    } finally { setBusy(false); }
  };

  const refreshDiagnostics = async () => {
    try {
      setDiagnostics(await invoke<DiagnosticInfo>('get_diagnostics'));
    } catch (error) {
      onError(error instanceof Error ? error.message : String(error));
    }
  };

  const showTestThumbnail = async () => {
    setBusy(true);
    try {
      await invoke('show_test_thumbnail');
      await refreshDiagnostics();
    } catch (error) {
      onError(error instanceof Error ? error.message : String(error));
    } finally { setBusy(false); }
  };

  if (!state) return null;
  const label = monitorLabel(state);
  const action = monitorAction(state);

  const consentCard = <section className="monitor-panel" aria-labelledby="monitor-consent-title">
    <h2 id="monitor-consent-title">Monitoreo de imágenes del portapapeles</h2>
    <p>Clipora vigilará el portapapeles del sistema en busca de imágenes y las almacenará solo en este dispositivo. Nada se sube.</p>
    <p>Clipora no puede saber con fiabilidad de qué aplicación proviene una imagen ni si es una captura de pantalla. Respeta los marcadores de exclusión de Windows para contenido sensible del portapapeles.</p>
    <p>Clipora nunca bloquea ni cambia los atajos del sistema: Win+Shift+S e Impr Pant siguen funcionando. Puedes pausar o desactivar el monitoreo en cualquier momento.</p>
    <div className="monitor-actions"><Button variant="primary" disabled={busy} onClick={() => void update('set_monitor_consent', { granted: true })}>Habilitar monitoreo</Button><Button disabled={busy} onClick={() => void update('set_monitor_consent', { granted: false })}>Ahora no</Button></div>
  </section>;

  const statusCard = <section className="monitor-panel monitor-status" aria-label="Clipboard monitoring">
    <span role="status">Monitoreo del portapapeles: {label === 'on' ? 'Activado' : label === 'paused' ? 'Pausado' : label === 'off' ? 'Desactivado' : 'No disponible'}</span>
    <div className="monitor-actions">{action === 'enable' ? <Button disabled={busy} onClick={() => setAsking(true)}>Habilitar</Button> : <><Button disabled={busy} onClick={() => void update('set_monitor_paused', { paused: action === 'pause' })}>{action === 'resume' ? 'Reanudar' : 'Pausar'}</Button><Button disabled={busy} onClick={() => void update('set_monitor_consent', { granted: false })}>Desactivar</Button></>}</div>
  </section>;

  const diagnosticsCard = diagnostics && <section className="monitor-panel monitor-diagnostics" aria-label="Diagnostics">
    <h2>Diagnóstico</h2>
    <button className="diagnostics-toggle" onClick={() => setDiagnosticsOpen(!diagnosticsOpen)} aria-expanded={diagnosticsOpen}>
      {diagnosticsOpen ? 'Ocultar' : 'Mostrar'} información de diagnóstico
    </button>
    {diagnosticsOpen && <div className="diagnostics-content">
      <table>
        <tbody>
          <tr><td>Versión</td><td>{diagnostics.version}</td></tr>
          <tr><td>Commit de compilación</td><td>{diagnostics.commit}</td></tr>
          <tr><td>Monitor en ejecución</td><td>{diagnostics.monitor_running ? 'Sí' : 'No'}</td></tr>
          <tr><td>Consentimiento</td><td>{diagnostics.monitor_consent === null ? 'No preguntado' : diagnostics.monitor_consent ? 'Concedido' : 'Denegado'}</td></tr>
          <tr><td>Monitor pausado</td><td>{diagnostics.monitor_paused ? 'Sí' : 'No'}</td></tr>
          <tr><td>Elementos de la bandeja</td><td>{diagnostics.shelf_items}</td></tr>
          <tr><td>Elementos visibles</td><td>{diagnostics.shelf_visible}</td></tr>
          <tr><td>Último evento</td><td>{diagnostics.last_event ?? '—'}</td></tr>
          <tr><td>Último error</td><td>{diagnostics.last_error ?? '—'}</td></tr>
        </tbody>
      </table>
      <div className="diagnostics-logs">
        <h3>Registros recientes</h3>
        <pre>{diagnostics.diagnostic_logs.slice(-20).join('\n') || 'Sin registros aún.'}</pre>
      </div>
      <div className="monitor-actions">
        <Button disabled={busy} onClick={refreshDiagnostics}>Actualizar diagnóstico</Button>
        <Button variant="primary" disabled={busy} onClick={showTestThumbnail}>Mostrar miniatura de prueba</Button>
      </div>
    </div>}
  </section>;

  if (label === 'ask' || asking) return consentCard;
  return <section className="monitor-panel monitor-status" aria-label="Clipboard monitoring">{statusCard.props.children}{diagnosticsCard}</section>;
}
