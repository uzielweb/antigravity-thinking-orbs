import esbuild from 'esbuild';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const srcEntry = path.join(__dirname, 'src', 'app.ts');
const distDir = path.join(__dirname, 'dist');
const outHtml = path.join(distDir, 'app.html');

const result = await esbuild.build({
  entryPoints: [srcEntry],
  bundle: true,
  format: 'esm',
  platform: 'browser',
  target: ['es2022'],
  minify: true,
  write: false,
});

const jsCode = result.outputFiles[0].text;
const safeJs = jsCode.replace(/<\/script>/gi, '<\\/script>');

const css = `
:root {
  color-scheme: light dark;
}
* {
  box-sizing: border-box;
}
html, body {
  margin: 0;
  padding: 0;
  width: 100%;
  min-height: 100%;
  background: var(--color-background-primary, #111318);
  color: var(--color-text-primary, #e6e9ef);
  font-family: var(--font-sans, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif);
  font-size: 13px;
  line-height: 1.4;
  -webkit-font-smoothing: antialiased;
}
#app {
  display: flex;
  flex-direction: column;
  min-height: 100vh;
}
.topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 10px 14px;
  border-bottom: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.22));
  background: var(--color-background-secondary, rgba(128, 134, 150, 0.06));
  position: sticky;
  top: 0;
  z-index: 10;
  backdrop-filter: blur(8px);
}
.brand {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}
.brand-title {
  font-size: 13px;
  font-weight: 600;
  letter-spacing: -0.01em;
  white-space: nowrap;
}
.live-dot {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  background: var(--color-text-tertiary, #7a8194);
  flex-shrink: 0;
  transition: background 0.2s ease, box-shadow 0.2s ease;
}
.live-dot.live {
  background: #22c55e;
  box-shadow: 0 0 0 3px rgba(34, 197, 94, 0.22);
}
.live-dot.error {
  background: var(--color-text-danger, #ef4444);
  box-shadow: 0 0 0 3px rgba(239, 68, 68, 0.24);
}
.live-dot.preview {
  background: var(--color-ring-primary, #60a5fa);
  box-shadow: 0 0 0 3px rgba(96, 165, 250, 0.2);
}
.segmented {
  display: inline-flex;
  padding: 2px;
  border-radius: 8px;
  background: var(--color-background-tertiary, rgba(128, 134, 150, 0.14));
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.2));
}
.seg-btn {
  appearance: none;
  border: 0;
  background: transparent;
  color: var(--color-text-secondary, #9aa3b2);
  font: inherit;
  font-size: 11.5px;
  font-weight: 500;
  padding: 4px 10px;
  border-radius: 6px;
  cursor: pointer;
  transition: background 0.15s ease, color 0.15s ease;
  white-space: nowrap;
}
.seg-btn:hover {
  color: var(--color-text-primary, #e6e9ef);
}
.seg-btn.active {
  background: var(--color-background-primary, #111318);
  color: var(--color-text-primary, #e6e9ef);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.16);
}
.content {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 16px 14px 20px;
  max-width: 720px;
  width: 100%;
  margin: 0 auto;
}
.stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 18px 14px 14px;
  border-radius: 14px;
  background: var(--color-background-secondary, rgba(128, 134, 150, 0.06));
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.2));
  gap: 12px;
}
.orb-frame {
  width: 148px;
  height: 148px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 999px;
  background: radial-gradient(
    circle at center,
    var(--color-background-tertiary, rgba(128, 134, 150, 0.12)) 0%,
    transparent 70%
  );
  transition: width 0.18s ease, height 0.18s ease;
}
.orb-frame.compact {
  width: 80px;
  height: 80px;
}
.status-meta {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  width: 100%;
}
.status-label-row {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  flex-wrap: wrap;
}
.status-label {
  font-size: 16px;
  font-weight: 600;
  letter-spacing: -0.015em;
}
.state-chip {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 10.5px;
  font-weight: 500;
  padding: 2px 7px;
  border-radius: 999px;
  background: var(--color-background-tertiary, rgba(128, 134, 150, 0.16));
  color: var(--color-text-secondary, #9aa3b2);
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.2));
}
.state-chip.error {
  color: var(--color-text-danger, #ef4444);
  border-color: rgba(239, 68, 68, 0.45);
  background: rgba(239, 68, 68, 0.1);
}
.status-sub {
  font-size: 12px;
  color: var(--color-text-secondary, #9aa3b2);
}
.detail-row {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 100%;
  margin-top: 2px;
  flex-wrap: wrap;
  justify-content: center;
}
.tool-badge {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 10.5px;
  padding: 2px 6px;
  border-radius: 5px;
  background: var(--color-background-primary, #111318);
  color: var(--color-text-primary, #e6e9ef);
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.24));
}
.detail-text {
  font-size: 11.5px;
  color: var(--color-text-tertiary, #7a8194);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 280px;
}
.error-banner {
  margin-top: 4px;
  padding: 6px 10px;
  border-radius: 8px;
  font-size: 11.5px;
  color: var(--color-text-danger, #ef4444);
  background: rgba(239, 68, 68, 0.1);
  border: 1px solid rgba(239, 68, 68, 0.3);
  max-width: 100%;
  word-break: break-word;
}
.stale-hint {
  margin-top: 4px;
  font-size: 11px;
  color: var(--color-text-tertiary, #7a8194);
}
.controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 10px 16px;
  padding-top: 10px;
  border-top: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.16));
  width: 100%;
}
.control-group {
  display: flex;
  align-items: center;
  gap: 6px;
}
.control-label {
  font-size: 11px;
  color: var(--color-text-tertiary, #7a8194);
}
.pill-group {
  display: inline-flex;
  gap: 4px;
}
.pill-btn {
  appearance: none;
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.24));
  background: transparent;
  color: var(--color-text-secondary, #9aa3b2);
  font: inherit;
  font-size: 11px;
  padding: 3px 8px;
  border-radius: 999px;
  cursor: pointer;
  transition: border-color 0.15s ease, color 0.15s ease, background 0.15s ease;
  white-space: nowrap;
}
.pill-btn:hover {
  color: var(--color-text-primary, #e6e9ef);
  border-color: var(--color-border-secondary, rgba(128, 134, 150, 0.45));
}
.pill-btn.active {
  background: var(--color-text-primary, #e6e9ef);
  color: var(--color-background-primary, #111318);
  border-color: transparent;
  font-weight: 600;
}
.panel {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 2px;
}
.panel-header h2 {
  margin: 0;
  font-size: 11.5px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--color-text-secondary, #9aa3b2);
}
.panel-hint {
  font-size: 11px;
  color: var(--color-text-tertiary, #7a8194);
}
.gallery-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
  gap: 6px;
}
.state-card {
  appearance: none;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 9px;
  border-radius: 10px;
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.2));
  background: var(--color-background-secondary, rgba(128, 134, 150, 0.05));
  color: var(--color-text-primary, #e6e9ef);
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: border-color 0.15s ease, background 0.15s ease, transform 0.12s ease;
  min-width: 0;
}
.state-card:hover {
  border-color: var(--color-border-secondary, rgba(128, 134, 150, 0.42));
  background: var(--color-background-tertiary, rgba(128, 134, 150, 0.12));
}
.state-card.active {
  border-color: var(--color-text-primary, #e6e9ef);
  background: var(--color-background-tertiary, rgba(128, 134, 150, 0.16));
}
.state-card.error {
  border-color: rgba(239, 68, 68, 0.65);
  background: rgba(239, 68, 68, 0.08);
}
.mini-canvas {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  display: block;
}
.state-card-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
}
.state-card-name {
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.2;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.state-card-key {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 10px;
  color: var(--color-text-tertiary, #7a8194);
  line-height: 1.25;
}
.ghost-btn {
  appearance: none;
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.22));
  background: transparent;
  color: var(--color-text-secondary, #9aa3b2);
  font: inherit;
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 6px;
  cursor: pointer;
}
.ghost-btn:hover:not(:disabled) {
  color: var(--color-text-primary, #e6e9ef);
  border-color: var(--color-border-secondary, rgba(128, 134, 150, 0.45));
}
.ghost-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
.history-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-radius: 10px;
  border: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.2));
  background: var(--color-background-secondary, rgba(128, 134, 150, 0.04));
  overflow: hidden;
}
.history-empty {
  padding: 12px;
  font-size: 11.5px;
  color: var(--color-text-tertiary, #7a8194);
  text-align: center;
}
.history-item {
  display: grid;
  grid-template-columns: auto auto 1fr;
  align-items: baseline;
  gap: 8px;
  padding: 7px 10px;
  border-bottom: 1px solid var(--color-border-primary, rgba(128, 134, 150, 0.12));
  font-size: 11.5px;
}
.history-item:last-child {
  border-bottom: 0;
}
.history-item.is-error .history-state {
  color: var(--color-text-danger, #ef4444);
}
.history-time {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 10px;
  color: var(--color-text-tertiary, #7a8194);
  white-space: nowrap;
}
.history-state {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 10px;
  color: var(--color-text-secondary, #9aa3b2);
  white-space: nowrap;
}
.history-main {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 5px;
  min-width: 0;
}
.history-label {
  color: var(--color-text-primary, #e6e9ef);
  font-weight: 500;
}
.history-tool {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 10px;
  padding: 1px 4px;
  border-radius: 4px;
  background: var(--color-background-tertiary, rgba(128, 134, 150, 0.16));
  color: var(--color-text-secondary, #9aa3b2);
}
.history-detail {
  color: var(--color-text-tertiary, #7a8194);
  font-size: 11px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 100%;
}
button:focus-visible {
  outline: 2px solid var(--color-ring-primary, #60a5fa);
  outline-offset: 2px;
}
`;

const html = `<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Thinking Orbs</title>
  <style>${css}</style>
</head>
<body>
  <div id="app"></div>
  <script type="module">${safeJs}</script>
</body>
</html>
`;

fs.mkdirSync(distDir, { recursive: true });
fs.writeFileSync(outHtml, html, 'utf8');
console.log(`Built ${outHtml} (${Buffer.byteLength(html, 'utf8')} bytes)`);
