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
    <h2 id="monitor-consent-title">Clipboard image monitoring</h2>
    <p>Clipora will watch the system clipboard for images and store them only on this device. Nothing is uploaded.</p>
    <p>Clipora cannot reliably know which app an image came from or whether it is a screenshot. It honors Windows opt-out markers for sensitive clipboard content.</p>
    <p>Clipora never blocks or changes system shortcuts: Win+Shift+S and Print Screen keep working. You can pause or turn off monitoring at any time.</p>
    <div className="monitor-actions"><Button variant="primary" disabled={busy} onClick={() => void update('set_monitor_consent', { granted: true })}>Enable monitoring</Button><Button disabled={busy} onClick={() => void update('set_monitor_consent', { granted: false })}>Not now</Button></div>
  </section>;

  const statusCard = <section className="monitor-panel monitor-status" aria-label="Clipboard monitoring">
    <span role="status">Clipboard monitoring: {label === 'on' ? 'On' : label === 'paused' ? 'Paused' : label === 'off' ? 'Off' : 'Unavailable'}</span>
    <div className="monitor-actions">{action === 'enable' ? <Button disabled={busy} onClick={() => setAsking(true)}>Enable</Button> : <><Button disabled={busy} onClick={() => void update('set_monitor_paused', { paused: action === 'pause' })}>{action === 'resume' ? 'Resume' : 'Pause'}</Button><Button disabled={busy} onClick={() => void update('set_monitor_consent', { granted: false })}>Turn off</Button></>}</div>
  </section>;

  const diagnosticsCard = diagnostics && <section className="monitor-panel monitor-diagnostics" aria-label="Diagnostics">
    <h2>Diagnostics</h2>
    <button className="diagnostics-toggle" onClick={() => setDiagnosticsOpen(!diagnosticsOpen)} aria-expanded={diagnosticsOpen}>
      {diagnosticsOpen ? 'Hide' : 'Show'} diagnostic information
    </button>
    {diagnosticsOpen && <div className="diagnostics-content">
      <table>
        <tbody>
          <tr><td>Version</td><td>{diagnostics.version}</td></tr>
          <tr><td>Build commit</td><td>{diagnostics.commit}</td></tr>
          <tr><td>Monitor running</td><td>{diagnostics.monitor_running ? 'Yes' : 'No'}</td></tr>
          <tr><td>Consent</td><td>{diagnostics.monitor_consent === null ? 'Not asked' : diagnostics.monitor_consent ? 'Granted' : 'Declined'}</td></tr>
          <tr><td>Monitor paused</td><td>{diagnostics.monitor_paused ? 'Yes' : 'No'}</td></tr>
          <tr><td>Shelf items</td><td>{diagnostics.shelf_items}</td></tr>
          <tr><td>Shelf visible</td><td>{diagnostics.shelf_visible}</td></tr>
          <tr><td>Last event</td><td>{diagnostics.last_event ?? '—'}</td></tr>
          <tr><td>Last error</td><td>{diagnostics.last_error ?? '—'}</td></tr>
        </tbody>
      </table>
      <div className="diagnostics-logs">
        <h3>Recent logs</h3>
        <pre>{diagnostics.diagnostic_logs.slice(-20).join('\n') || 'No logs yet.'}</pre>
      </div>
      <div className="monitor-actions">
        <Button disabled={busy} onClick={refreshDiagnostics}>Refresh diagnostics</Button>
        <Button variant="primary" disabled={busy} onClick={showTestThumbnail}>Show test thumbnail</Button>
      </div>
    </div>}
  </section>;

  if (label === 'ask' || asking) return consentCard;
  return <section className="monitor-panel monitor-status" aria-label="Clipboard monitoring">{statusCard.props.children}{diagnosticsCard}</section>;
}
