'use strict';

const root = document.getElementById('app');

function render() {
  const { view } = App.state;
  const p = view.playing;
  const n = view.next;
  root.replaceChildren(...[
    mark(18),
    el('span', { class: 'what' }, p ? `Adhan · ${p.name}` : n ? `${n.name.replace(' — Maghrib', '')} ${n.time}` : 'No prayer times'),
    p ? el('button', { class: 'btn primary', onclick: () => invoke('stop') }, 'Stop') : n ? el('span', { class: 'count', id: 'count' }) : null,
    el('div', { class: 'bar' }, el('i', { id: 'progress' })),
  ].filter(Boolean));
}

function tick() {
  const view = App.state?.view;
  if (!view) return;
  const n = view.next;
  const p = view.playing;
  const count = document.getElementById('count');
  if (n && count) count.textContent = hoursMinutes((n.at_ms - now()) / 1000);
  const done = p ? (now() - p.started_ms) / (p.seconds * 1000) : n ? (now() - n.from_ms) / Math.max(1, n.at_ms - n.from_ms) : 0;
  document.getElementById('progress').style.width = `${Math.min(100, Math.max(0, done * 100))}%`;
}

// A press that stays put opens the flyout; one that moves drags the pill.
let down = null;
root.addEventListener('pointerdown', (e) => { if (e.button === 0 && !e.target.closest('button')) down = [e.screenX, e.screenY]; });
root.addEventListener('pointermove', (e) => {
  if (down && Math.hypot(e.screenX - down[0], e.screenY - down[1]) > 4) {
    down = null;
    T.window.getCurrentWindow().startDragging();
  }
});
root.addEventListener('pointerup', () => { if (down) invoke('show', { window: 'flyout' }); down = null; });

start(render, tick);
