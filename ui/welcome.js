'use strict';

const root = document.getElementById('app');
let step = 0;
let call = null;
let notifications = null;

function dots() { return el('div', { class: 'dots', 'aria-label': `Step ${step + 1} of 3` }, [0, 1, 2].map((i) => el('i', { class: i === step ? 'on' : '' }))); }
const go = (to) => { step = to; render(); };
const footer = (back, label, next, blocked) => el('div', { class: 'footer' },
  back === null ? null : el('button', { class: 'btn', onclick: () => go(back) }, 'Back'),
  el('button', { class: 'btn primary', disabled: blocked, onclick: next }, label));

async function use(found) {
  take(await invoke('choose_place', { query: found.query, label: found.label }));
  Object.assign(Places, { found: null, text: '' });
  render();
}

function welcome() {
  return [el('div', { class: 'body' },
    el('img', { class: 'logo', src: 'assets/logo.png', alt: '' }),
    el('h1', {}, 'Prayer times, quietly'),
    el('p', { class: 'lead' }, 'MuslimSalat lives by your clock. It calls the adhan on time, counts down to the next prayer and shows the Qibla.')),
  footer(null, 'Get started', () => go(1)), dots()];
}

function place() {
  const { settings, view } = App.state;
  return [el('div', { class: 'body' },
    el('h1', {}, 'Where are you?'),
    el('p', { class: 'lead' }, 'Only used to work out your prayer times.'),
    Places.locationError ? null : el('button', { class: 'btn primary wide', disabled: Places.searching, onclick: () => useLocation(render) }, 'Use my location'),
    Places.locationError ? locationProblem(Places.locationError) : el('span', { class: 'small muted' }, 'Windows will ask for permission.'),
    el('span', { class: 'small muted center' }, 'or search for a city'),
    searchBox(render),
    searchResult(render, use),
    settings.place && !Places.found ? el('div', { class: 'card on col' }, el('span', { class: 'strong' }, view.place || settings.place.label), view.times_by ? el('span', { class: 'small muted' }, view.times_by) : null) : null),
  footer(0, 'Next', () => go(2), !settings.place), dots()];
}

function alerts() {
  const chosen = call ?? App.state.settings.alerts.dhuhr;
  const option = (mode, title, note) => radio(chosen === mode, title, note, () => { call = mode; render(); });
  if (notifications === null) invoke('notifications_on').then((on) => { notifications = on ?? undefined; render(); });
  const done = async () => {
    await change((s) => ['fajr', 'dhuhr', 'asr', 'maghrib', 'isha'].forEach((k) => { s.alerts[k] = chosen; }));
    invoke('stop');
    go(3);
  };
  return [el('div', { class: 'body' },
    el('h1', {}, 'How should it call you?'),
    option('adhan', 'Adhan', 'The full call at each prayer'),
    option('chime', 'Chime', 'A short ring'),
    option('silent', 'Silent notification', 'Message only'),
    el('span', { class: 'small muted' }, 'A PC cannot vibrate, so that choice is hidden here.'),
    el('div', { class: 'row gap12' },
      el('button', { class: 'btn row gap6', disabled: chosen === 'silent', onclick: () => invoke(App.state.preview ? 'stop' : 'preview', App.state.preview ? undefined : { kind: chosen }) }, icon(App.state.preview ? 'pause' : 'play', 13), App.state.preview ? 'Stop' : 'Preview'),
      notifications === true ? el('span', { class: 'small strong', style: 'color:var(--ok)' }, 'Notifications: on') : null,
      notifications === false ? el('button', { class: 'link small', onclick: () => { notifications = null; invoke('windows_settings', { page: 'notifications' }); } }, 'Notifications are off — open settings') : null)),
  footer(1, 'Done', done), dots()];
}

function summary() {
  const { settings, view } = App.state;
  const change_ = (section) => el('button', { class: 'link', onclick: () => invoke('show', { window: 'settings', section }) }, 'Change');
  return [el('div', { class: 'body' },
    el('h1', {}, 'All set'),
    el('div', { class: 'card col gap10' },
      el('span', { class: 'strong' }, view.times_by || view.place),
      el('div', { class: 'facts' },
        el('span', { class: 'muted' }, 'Method'), el('span', {}, settings.method ? 'Your choice' : 'My local mosque'), change_('method'),
        el('span', { class: 'muted' }, 'Asr'), el('span', {}, settings.asr === 'hanafi' ? 'Hanafi' : settings.asr === 'shafi' ? 'Standard' : 'As my mosque'), change_('asr'),
        el('span', { style: 'grid-column: span 2' }, 'Start with Windows'), toggle(settings.launch_at_login, 'Start with Windows', () => change((s) => { s.launch_at_login = !s.launch_at_login; }).then(render)))),
    el('div', { class: 'card on col gap8 keep' },
      el('span', { class: 'strong' }, 'Keep it in sight'),
      el('span', { class: 'small muted' }, 'Click ^ by the clock and drag this icon onto the taskbar.'),
      el('div', { class: 'row gap12' }, el('span', {}, '^'), el('span', {}, '→'), el('span', { class: 'sample' }, '45')),
      el('button', { class: 'btn wide', onclick: () => invoke('windows_settings', { page: 'taskbar' }) }, 'Open taskbar settings'))),
  el('div', { class: 'footer' }, el('button', { class: 'btn primary', onclick: () => invoke('finish_welcome') }, 'Finish'))];
}

function render() {
  const held = document.activeElement;
  const caret = held?.id === 'search' ? held.selectionStart : null;
  root.replaceChildren(...[welcome, place, alerts, summary][step]().filter(Boolean));
  if (caret !== null) {
    const input = document.getElementById('search');
    input?.focus();
    input?.setSelectionRange(caret, caret);
  }
}

start(render);
