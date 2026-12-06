'use strict';

const SECTIONS = [['location', 'Location'], ['method', 'Calculation method'], ['asr', 'Asr'], ['alerts', 'Alerts'], ['ramadan', 'Ramadan'], ['display', 'Display'], ['general', 'General']];
const PRAYERS = [['fajr', 'Fajr'], ['sunrise', 'Sunrise'], ['dhuhr', 'Dhuhr'], ['asr', 'Asr'], ['maghrib', 'Maghrib'], ['isha', 'Isha']];
const FIVE = PRAYERS.map((p) => p[0]).filter((k) => k !== 'sunrise');
const SHORT = [['adhan', 'Adhan'], ['chime', 'Chime'], ['silent', 'Silent'], ['off', 'Off']];

const root = document.getElementById('app');
const nav = document.getElementById('nav');
let section = SECTIONS.some((s) => s[0] === location.hash.slice(1)) ? location.hash.slice(1) : 'location';
let methods = null;
let methodsError = false;
let filter = '';
let about = false;

const save = (apply) => change(apply).then(render);
const setting = (title, note, control, on) => el('div', { class: `card setting ${on ? 'on' : ''}` },
  el('div', { class: 'text' }, el('span', { class: 'strong' }, title), note ? el('span', { class: 'small muted' }, note) : null), control);
const select = (label, options, chosen, pick) => el('select', { 'aria-label': label, onchange: (e) => pick(e.target.value) },
  options.map(([value, text]) => el('option', { value, selected: String(value) === String(chosen) }, text)));

async function choose(found, keepOld) {
  take(await invoke('choose_place', { query: found.query, label: found.label }));
  Object.assign(Places, { found: null, text: '' });
  render();
}

function locationSection() {
  const { settings, view, location_problem: following, place_problem: unknown } = App.state;
  const flip = () => (settings.auto_location ? save((s) => { s.auto_location = false; }) : useLocation(render));
  const current = (p) => !settings.auto_location && settings.place?.query === p.query;
  return [
    setting('Automatic', 'Windows location. Move about 5 km or into another city and you get that place’s mosque.',
      toggle(settings.auto_location, 'Automatic location', flip), settings.auto_location),
    settings.auto_location && view.place ? el('span', { class: 'small muted' }, `${view.place} · ${view.times_by}`) : null,
    locationProblem(Places.locationError || following),
    unknown ? el('span', { class: 'small gold', role: 'alert' }, unknown) : null,
    searchBox(render),
    searchResult(render, choose, (f) => { save((s) => { s.saved_places = [{ query: f.query, label: f.label }, ...s.saved_places.filter((p) => p.label !== f.label)].slice(0, 12); }); Places.found = null; }),
    settings.saved_places.length ? el('h2', {}, 'Saved places') : null,
    settings.saved_places.map((p) => radio(current(p), p.label, current(p) ? view.times_by : null, () => choose(p),
      el('button', { class: 'iconbtn', 'aria-label': `Remove ${p.label}`, onclick: async () => { take(await invoke('forget_place', { label: p.label })); render(); } }, icon('close', 14)))),
  ];
}

async function loadMethods() {
  methodsError = false;
  try {
    methods = await invoke('methods');
  } catch {
    methodsError = true;
  }
  if (section === 'method') render();
}

function methodRows() {
  const { settings } = App.state;
  const wanted = filter.trim().toLowerCase();
  const shown = methods.filter((m) => !wanted || m.name.toLowerCase().includes(wanted));
  if (!shown.length) return el('span', { class: 'small muted' }, 'No method by that name.');
  return shown.map((m) => radio(settings.method === m.id, m.name,
    [m.verified ? 'Verified' : null, ...m.settings.filter((x) => x.label === 'Fajr' || x.label === 'Isha').map((x) => `${x.label} ${x.value.replace(' below the horizon', '')}`)].filter(Boolean).join(' · '),
    () => save((s) => { s.method = m.id; })));
}

function methodSection() {
  const { settings, view } = App.state;
  if (methods === null && !methodsError) loadMethods();
  return [
    radio(!settings.method, 'Automatic: my local mosque', `Recommended${!settings.method && view.times_by ? ` · ${view.times_by}` : ''}`, () => save((s) => { s.method = null; })),
    settings.method ? el('p', { class: 'note gold strong' }, 'Your choice replaces your local mosque’s timetable. Automatic is always one tap away.') : null,
    el('label', { class: 'field' }, icon('search', 15), el('input', {
      type: 'search', id: 'filter', placeholder: 'Filter methods', 'aria-label': 'Filter methods', value: filter,
      oninput: (e) => { filter = e.target.value; document.getElementById('methods').replaceChildren(...[methodRows()].flat()); },
    })),
    methodsError ? el('div', { class: 'row gap10' }, el('span', { class: 'small' }, 'The list could not be fetched.'), el('button', { class: 'btn', onclick: loadMethods }, 'Try again'))
      : methods === null ? el('span', { class: 'small muted' }, 'Fetching the list…')
        : el('div', { id: 'methods', class: 'col gap8' }, methodRows()),
    el('p', { class: 'note muted' }, 'Choosing one replaces your local mosque’s timetable.'),
  ];
}

function asrSection() {
  const { settings, view } = App.state;
  const today = view.rows.find((r) => r.key === 'asr')?.time;
  const option = (value, title, note) => radio((settings.asr ?? null) === value, title,
    [(settings.asr ?? null) === value && today ? `Today ${today}` : null, note].filter(Boolean).join(' · '), () => save((s) => { s.asr = value; }));
  return [
    option(null, 'Automatic: as my local mosque', ''),
    option('shafi', 'Standard', 'Shafi’i, Maliki, Hanbali · replaces the mosque’s Asr'),
    option('hanafi', 'Hanafi', 'Replaces the mosque’s Asr'),
    el('p', { class: 'note muted' }, view.times_by),
  ];
}

function playButton(kind) {
  const on = App.state.preview === kind;
  return el('button', { class: 'btn row gap6', onclick: () => invoke(on ? 'stop' : 'preview', on ? undefined : { kind }) }, icon(on ? 'pause' : 'play', 13), on ? 'Stop' : 'Test');
}

function alertsSection() {
  const { settings } = App.state;
  const all = FIVE.every((k) => settings.alerts[k] === settings.alerts.fajr) ? settings.alerts.fajr : null;
  return [
    el('div', { class: 'card alerts' },
      el('span', { class: 'name gold' }, 'Set all'),
      segmented('All prayers', SHORT, all, (m) => save((s) => FIVE.forEach((k) => { s.alerts[k] = m; }))),
      PRAYERS.map(([key, name]) => [el('span', { class: 'name' }, name),
        segmented(`${name} alert`, key === 'sunrise' ? SHORT.slice(2) : SHORT, settings.alerts[key], (m) => save((s) => { s.alerts[key] = m; }))])),
    setting('Reminder before prayer', null, select('Reminder before prayer',
      [0, 5, 10, 15, 20, 30].map((m) => [m, m ? `${m} minutes` : 'Off']), settings.reminder_minutes, (v) => save((s) => { s.reminder_minutes = Number(v); }))),
    setting('Adhan volume', 'Separate from the Windows volume', el('div', { class: 'row gap10' },
      el('input', { type: 'range', min: 0, max: 100, value: settings.volume, 'aria-label': 'Adhan volume', onchange: (e) => save((s) => { s.volume = Number(e.target.value); }) }),
      playButton('adhan'))),
    setting('Chime', 'The short ring', playButton('chime')),
    setting('Let the adhan break through Do not disturb', 'Off: stay silent. Windows must also be told to let MuslimSalat through.',
      toggle(settings.break_through, 'Break through Do not disturb', () => save((s) => { s.break_through = !s.break_through; }))),
    settings.break_through ? el('div', {}, el('button', { class: 'btn', onclick: () => invoke('windows_settings', { page: 'notifications' }) }, 'Open notification settings')) : null,
  ];
}

function ramadanSection() {
  const { settings, view } = App.state;
  return [
    setting('Suhoor reminder', 'Chime before Imsak. Never an adhan.', select('Suhoor reminder',
      [0, 15, 30, 45, 60].map((m) => [m, m ? `${m} minutes before` : 'Off']), settings.suhoor_minutes, (v) => save((s) => { s.suhoor_minutes = Number(v); }))),
    setting('Imsak alert', 'Chime, where Imsak is earlier than Fajr', toggle(settings.imsak_alert, 'Imsak alert', () => save((s) => { s.imsak_alert = !s.imsak_alert; }))),
    setting('Hijri date adjustment', `For local moon sighting${view.hijri ? ` · today: ${view.hijri}` : ''}`,
      segmented('Hijri date adjustment', [[-2, '−2'], [-1, '−1'], [0, '0'], [1, '+1'], [2, '+2']], settings.hijri_adjust, (v) => save((s) => { s.hijri_adjust = v; }))),
    el('p', { class: 'note muted' }, 'Ramadan mode turns itself on and off. Iftar is the Maghrib alert, once.'),
  ];
}

function displaySection() {
  const { settings, view, h24 } = App.state;
  const next = view.next;
  return [
    setting('Time format', null, segmented('Time format', [[false, '12 h'], [true, '24 h']], h24, (v) => save((s) => { s.time_24h = v; }))),
    setting('Theme', null, segmented('Theme', [['system', 'System'], ['light', 'Light'], ['dark', 'Dark']], settings.theme, (v) => save((s) => { s.theme = v; }))),
    setting('Tray shows', 'A tray icon holds two characters', select('Tray shows',
      [['countdown', 'Countdown'], ['nametime', 'Next name and time'], ['icon', 'Icon only']], settings.tray_shows, (v) => save((s) => { s.tray_shows = v; }))),
    el('div', { class: 'preview' },
      el('div', { class: 'row gap12' }, el('span', { class: 'taskbar' }, '45'), 'Countdown: a number in the tray, the exact time in its tooltip'),
      el('div', { class: 'row gap12' }, el('span', { class: 'pillpreview' }, mark(16), next ? `${next.name} ${next.time}` : 'Asr 1:37 PM'), 'Next name and time: uses the pill'),
      el('div', { class: 'row gap12' }, el('span', { class: 'taskbar' }, mark(18)), 'Icon only')),
    setting('Countdown pill', settings.tray_shows === 'nametime' ? 'On while the tray shows name and time' : 'Floats above the clock',
      toggle(settings.pill || settings.tray_shows === 'nametime', 'Countdown pill', () => save((s) => {
        if (s.tray_shows === 'nametime') { s.tray_shows = 'countdown'; s.pill = false; } else s.pill = !s.pill;
      }))),
  ];
}

function aboutPanel() {
  const { site_url: site, version } = App.state;
  return [
    el('button', { class: 'row gap8 strong', onclick: () => { about = false; render(); } }, icon('back'), 'General'),
    el('h1', {}, 'About and privacy'),
    el('div', { class: 'card about' },
      el('p', {}, `MuslimSalat ${version}. Prayer times, the adhan and the Qibla from muslimsalat.com.`),
      el('p', {}, 'There is no account, no advertising and no tracking.'),
      el('p', {}, 'To fetch times, the app sends muslimsalat.com the place you chose (a city name, or the position Windows reports when automatic location is on), any method or Asr choice you made, and the app’s own key. Like any website, the server sees your internet address.'),
      el('p', {}, 'Your settings, saved places and fetched times stay on this PC. Removing the app removes them.'),
      el('p', {}, 'Fonts: Fraunces and Amiri, under the SIL Open Font License.')),
    el('div', {}, el('button', { class: 'btn', onclick: () => invoke('open_link', { url: site }) }, 'Open muslimsalat.com')),
  ];
}

function generalSection() {
  const s = App.state;
  if (about) return aboutPanel();
  const blocked = s.startup === 'blocked_user' || s.startup === 'blocked_policy';
  const checked = s.checked_ms ? `Up to date · checked ${new Date(s.checked_ms - App.skew).toLocaleDateString([], { day: 'numeric', month: 'long' })}` : 'Not checked yet';
  const from = s.packaged ? ' Updates come from the Microsoft Store.' : '';
  return [
    setting('Start with Windows', blocked ? (s.startup === 'blocked_user' ? 'Switched off in Windows: turn it on under Startup apps.' : 'Turned off by your organisation.') : 'You can also turn it off in Task Manager',
      s.startup === 'blocked_user' ? el('button', { class: 'btn', onclick: () => invoke('windows_settings', { page: 'startup' }) }, 'Open Startup apps')
        : toggle(s.settings.launch_at_login && !blocked, 'Start with Windows', () => save((x) => { x.launch_at_login = !x.launch_at_login; }))),
    setting('Keep notifications if I quit', 'Windows shows them without the full adhan',
      toggle(s.settings.keep_notifications_on_quit, 'Keep notifications if I quit', () => save((x) => { x.keep_notifications_on_quit = !x.keep_notifications_on_quit; }))),
    setting(`Version ${s.version}`, s.update_version ? `${s.update_version} is available` : `${checked}.${from}`,
      s.update_version ? el('button', { class: 'btn primary', onclick: () => invoke('update', { url: s.update_url }).catch(() => {}) }, 'Update')
        : el('button', { class: 'btn', onclick: () => invoke('check_again') }, 'Check now'), Boolean(s.update_version)),
    el('h2', {}, 'About'),
    setting('About and privacy', 'No account, no ads. Your place is sent to muslimsalat.com only to fetch times.',
      el('button', { class: 'link', onclick: () => { about = true; render(); } }, 'Open ›')),
    s.support_enabled ? setting('Support MuslimSalat', 'Opens in your browser', el('button', { class: 'btn primary', onclick: () => invoke('open_link', { url: s.donate_url }) }, 'Donate')) : null,
  ];
}

const DRAW = { location: locationSection, method: methodSection, asr: asrSection, alerts: alertsSection, ramadan: ramadanSection, display: displaySection, general: generalSection };

function go(name) {
  section = name;
  about = false;
  render();
  root.scrollTop = 0;
}

function render() {
  const held = document.activeElement;
  const caret = held instanceof HTMLInputElement && held.type === 'search' ? [held.id, held.selectionStart] : null;
  const scroll = root.scrollTop;
  nav.replaceChildren(...SECTIONS.map(([key, name]) => el('button', { 'aria-current': key === section ? 'page' : null, onclick: () => go(key) }, name)));
  const body = DRAW[section]();
  const title = about && section === 'general' ? null : el('h1', {}, SECTIONS.find((s) => s[0] === section)[1]);
  root.replaceChildren(el('div', {}, title, body));
  root.scrollTop = scroll;
  if (caret) {
    const input = document.getElementById(caret[0]);
    input?.focus();
    input?.setSelectionRange(caret[1], caret[1]);
  }
}

addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && App.state?.preview) invoke('stop');
});

start(render, null, (wanted) => { if (DRAW[wanted]) go(wanted); });
