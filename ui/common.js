// Shared by every page: talking to the app, building elements and the icons.
'use strict';

const T = window.__TAURI__;
const invoke = (command, args) => T.core.invoke(command, args);
const App = { state: null, skew: 0 };
const now = () => Date.now() + App.skew;

// A page's own failures go into the app's log, where they can be read on a real PC.
const report = (text) => T.core.invoke('page_error', { text: `${location.pathname}: ${text}`.slice(0, 500) }).catch(() => {});
addEventListener('error', (e) => report(`${e.message} (${e.filename}:${e.lineno})`));
addEventListener('unhandledrejection', (e) => report(`unhandled: ${e.reason}`));
addEventListener('securitypolicyviolation', (e) => report(`blocked by policy: ${e.violatedDirective} ${e.blockedURI}`));

function take(state) {
  App.state = state;
  App.skew = state.now_ms - Date.now();
  const theme = state.settings.theme;
  if (theme === 'system') delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;
}

/** Draws with `render` now and on every change; `tick` runs once a second. */
async function start(render, tick, page) {
  const here = T.webviewWindow.getCurrentWebviewWindow();
  await here.listen('state', (e) => { take(e.payload); render(); tick?.(); });
  if (page) await here.listen('page', (e) => page(e.payload));
  take(await invoke('snapshot'));
  render();
  tick?.();
  if (tick) setInterval(tick, 500);
}

/** Saves the settings with `change` applied. */
async function change(apply) {
  const settings = structuredClone(App.state.settings);
  apply(settings);
  take(await invoke('save', { settings }));
}

function el(tag, attrs, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs || {})) {
    if (value === undefined || value === null || value === false) continue;
    if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
    else if (key === 'class') node.className = value;
    else if (key === 'style') node.style.cssText = value;
    else if (key === 'value') node.value = value;
    else node.setAttribute(key, value === true ? '' : value);
  }
  if (tag === 'button' && !node.hasAttribute('type')) node.type = 'button';
  node.append(...children.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== false));
  return node;
}

const PATHS = {
  adhan: '<path d="M4 10v4h3l5 4V6L7 10H4z"/><path d="M15.5 9a4 4 0 0 1 0 6"/><path d="M18 6.5a8 8 0 0 1 0 11"/>',
  chime: '<path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15L6 16z"/><path d="M10 21h4"/>',
  silent: '<path d="M4 6h16v10H9l-5 4V6z"/>',
  off: '<path d="M6 12h12"/>',
  gear: '<circle cx="12" cy="12" r="3"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M5.6 18.4l2.1-2.1M16.3 7.7l2.1-2.1"/>',
  pin: '<path d="M9 4h6l-1 6 3 3H7l3-3-1-6z"/><path d="M12 13v7"/>',
  chev: '<path d="M6 9l6 6 6-6"/>',
  back: '<path d="M15 6l-6 6 6 6"/>',
  qibla: '<circle cx="12" cy="12" r="9"/><path d="M15.5 8.5l-2 5-5 2 2-5z"/>',
  pause: '<path d="M9 5v14M15 5v14"/>',
  play: '<path d="M8 5l11 7-11 7z"/>',
  pill: '<rect x="3" y="8" width="18" height="8" rx="4"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>',
  close: '<path d="M6 6l12 12M18 6L6 18"/>',
  warn: '<path d="M12 4l9 16H3z"/><path d="M12 10v4M12 17v.5"/>',
  cloudoff: '<path d="M7 18h10a4 4 0 0 0 1.6-7.7A6 6 0 0 0 9 7"/><path d="M6 10a4 4 0 0 0 1 8M4 4l16 16"/>',
  down: '<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8v.5"/>',
  moon: '<path d="M20 15A9 9 0 0 1 9 4a8.5 8.5 0 1 0 11 11z" fill="currentColor"/>',
};

function icon(name, size = 16) {
  const span = el('span', { 'aria-hidden': 'true', style: 'display:contents' });
  span.innerHTML = `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">${PATHS[name]}</svg>`;
  return span;
}

/** The tray mark: the sun's path over a dome. */
function mark(size = 18) {
  const span = el('span', { 'aria-hidden': 'true', style: 'display:contents' });
  span.innerHTML = `<svg width="${size}" height="${size}" viewBox="0 0 16 16"><path d="M1.6 9A6.4 6.4 0 0 1 14.4 9" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/><circle cx="12.5" cy="4.5" r="2.4" fill="var(--gold)"/><path d="M4.4 13.2c-1-1.8 0-2.9 1.9-3.7C7.3 9.1 7.9 8.5 8 7.4c.1 1.1.7 1.7 1.7 2.1 1.9.8 2.9 1.9 1.9 3.7z" fill="currentColor"/><rect x="3.6" y="13.9" width="8.8" height="1.5" rx=".75" fill="currentColor"/></svg>`;
  return span;
}

const MODES = { adhan: 'Adhan', chime: 'Chime', silent: 'Silent notification', off: 'Off' };
const two = (n) => String(n).padStart(2, '0');
const clock = (seconds) => { const s = Math.max(0, Math.ceil(seconds)); return `${Math.floor(s / 3600)}:${two(Math.floor(s / 60) % 60)}:${two(s % 60)}`; };
const hoursMinutes = (seconds) => { const m = Math.max(0, Math.ceil(seconds / 60)); return `${Math.floor(m / 60)}:${two(m % 60)}`; };
const minutesSeconds = (seconds) => { const s = Math.max(0, Math.floor(seconds)); return `${Math.floor(s / 60)}:${two(s % 60)}`; };

function toggle(on, label, flip) {
  return el('button', { class: 'switch', role: 'switch', 'aria-checked': String(on), 'aria-label': label, onclick: flip });
}

function segmented(label, options, chosen, pick) {
  return el('div', { class: 'seg', role: 'group', 'aria-label': label },
    options.map(([value, text]) => el('button', { 'aria-pressed': String(value === chosen), onclick: () => pick(value) }, text)));
}

function radio(on, title, note, pick, extra) {
  return el('div', { class: `card row gap10 ${on ? 'on' : ''}` },
    el('button', { class: `radio ${on ? 'on' : ''}`, role: 'radio', 'aria-checked': String(on), onclick: pick },
      el('span', { class: 'dot' }),
      el('span', { class: 'col grow' }, el('span', { class: 'strong' }, title), note ? el('span', { class: 'small muted' }, note) : null)),
    extra);
}

let openMenu = null;
function closeMenu() { openMenu?.remove(); openMenu = null; }

/** A small menu under (or over) `anchor`. Items: [text, action, chosen?] or null for a line. */
function menu(anchor, title, items) {
  closeMenu();
  const box = el('div', { class: 'menu', role: 'menu' },
    title ? el('div', { class: 'title small strong' }, title) : null,
    items.map((item) => item === null ? el('div', { class: 'sep' }) : el('button', { role: 'menuitem', onclick: () => { closeMenu(); item[1](); } },
      item[2] === undefined ? null : el('span', { class: `pip ${item[2] ? 'on' : ''}` }), item[0])));
  document.body.append(box);
  const a = anchor.getBoundingClientRect();
  const left = Math.min(Math.max(8, a.right - box.offsetWidth), window.innerWidth - box.offsetWidth - 8);
  const below = a.bottom + 4;
  const top = below + box.offsetHeight < window.innerHeight - 4 ? below : Math.max(4, a.top - box.offsetHeight - 4);
  box.style.left = `${Math.max(8, left)}px`;
  box.style.top = `${top}px`;
  openMenu = box;
  box.querySelector('button')?.focus();
}

addEventListener('pointerdown', (e) => { if (openMenu && !openMenu.contains(e.target)) closeMenu(); }, true);
addEventListener('contextmenu', (e) => { if (!(e.target instanceof HTMLInputElement)) e.preventDefault(); });
