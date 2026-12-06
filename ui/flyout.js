'use strict';

const root = document.getElementById('app');
let page = location.hash === '#qibla' ? 'qibla' : 'today';
let heading = null;
let problem = '';
let height = 0;

function fit() {
  // Measuring lays the page out at once: a window not yet on screen gets no animation frames.
  const wanted = Math.ceil(root.getBoundingClientRect().height);
  if (wanted && wanted !== height) {
    height = wanted;
    invoke('fit', { height: wanted });
  }
}

function openSettings(section) { invoke('show', { window: 'settings', section }); }

function placeMenu(anchor) {
  const { settings } = App.state;
  const saved = settings.saved_places.map((p) => [p.label, () => invoke('choose_place', { query: p.query, label: p.label }),
    !settings.auto_location && settings.place?.query === p.query]);
  menu(anchor, null, [...saved, saved.length ? null : undefined, ['Change place…', () => openSettings('location')]].filter((i) => i !== undefined));
}

function header() {
  const { view, pinned } = App.state;
  return [
    el('header', { class: 'row gap4' },
      el('button', { class: 'place grow', onclick: (e) => placeMenu(e.currentTarget) },
        el('span', { class: 'name' }, view.place || 'Choose your place'), icon('chev', 14)),
      el('button', { class: `iconbtn ${pinned ? 'on' : ''}`, 'aria-label': 'Keep open', 'aria-pressed': String(pinned), title: 'Keep open', onclick: () => invoke('pin', { on: !pinned }) }, icon('pin')),
      el('button', { class: 'iconbtn', 'aria-label': 'Settings', title: 'Settings', onclick: () => openSettings() }, icon('gear'))),
    view.times_by ? el('div', { class: 'timesby small muted' }, view.times_by) : null,
  ];
}

async function update(banner) {
  problem = '';
  try {
    await invoke('update', { url: banner.url });
  } catch (e) {
    problem = e === 'soon' ? 'A prayer is about to be called. Update after it.' : 'The Store could not be opened.';
    render();
  }
}

function banner(b) {
  if (!b) return null;
  const kinds = { offline: 'cloudoff', error: 'warn', required: 'warn', notice: 'info', update: 'down' };
  const action = b.kind === 'required' ? el('button', { class: 'btn primary wide', onclick: () => update(b) }, 'Update now')
    : b.kind === 'update' ? el('button', { class: 'btn primary', onclick: () => update(b) }, 'Update')
      : b.kind === 'notice' && b.url ? el('button', { class: 'link small', onclick: () => invoke('open_link', { url: b.url }) }, 'Learn more ›') : null;
  return el('section', { class: `banner ${b.kind}`, role: 'status' },
    icon(kinds[b.kind] || 'info'),
    el('div', { class: 'col grow' },
      el('span', { class: 'strong small' }, b.title),
      b.body ? el('span', { class: 'small muted' }, b.body) : null,
      action ? el('div', { class: 'actions' }, action) : null,
      problem ? el('span', { class: 'small gold' }, problem) : null),
    b.dismiss ? el('button', { class: 'iconbtn', 'aria-label': 'Close', onclick: () => invoke('dismiss', { kind: b.kind, id: b.dismiss }) }, icon('close', 14)) : null);
}

function hero() {
  const { view } = App.state;
  const n = view.next;
  if (!n) return null;
  return el('section', { class: 'card hero' },
    el('div', { class: 'row between' }, el('span', { class: 'label' }, n.tomorrow ? 'Next · tomorrow' : 'Next prayer'), el('span', { class: 'strong gold small' }, n.time)),
    el('div', { class: 'name serif' }, n.name),
    el('div', { class: 'count serif', id: 'count', role: 'timer' }),
    el('div', { class: 'bar' }, el('i', { id: 'progress' })),
    el('div', { class: 'small muted' }, [view.date, view.hijri].filter(Boolean).join(' · ')));
}

function alertMenu(anchor, row) {
  const set = (mode) => change((s) => {
    if (row.key === 'imsak') s.imsak_alert = mode !== 'off';
    else s.alerts[row.key] = mode;
  }).then(render);
  const modes = row.key === 'sunrise' ? ['silent', 'off'] : row.key === 'imsak' ? ['chime', 'off'] : ['adhan', 'chime', 'silent', 'off'];
  menu(anchor, `${row.name} alert`, [...modes.map((m) => [MODES[m], () => set(m), m === row.mode]), null,
    row.key === 'imsak' ? ['Ramadan settings…', () => openSettings('ramadan')] : ['Set all prayers…', () => openSettings('alerts')]]);
}

function timeRow(row) {
  const tag = row.state === 'now' ? 'NOW' : row.state === 'next' ? 'NEXT' : '';
  const control = row.key === 'suhoor'
    ? el('button', { class: 'alert', 'aria-label': 'Suhoor reminder settings', onclick: () => openSettings('ramadan') }, icon('chime', 15))
    : el('button', { class: 'alert', 'aria-label': `${row.name} alert: ${MODES[row.mode]}`, title: MODES[row.mode], onclick: (e) => alertMenu(e.currentTarget, row) }, icon(row.mode, 15));
  return el('div', { class: `time ${row.state}` },
    el('div', { class: 'col grow' },
      el('span', {}, row.name, tag ? el('span', { class: 'tag' }, tag) : null),
      row.sub ? el('span', { class: 'small muted' }, row.sub) : null),
    el('span', { class: 'when' }, row.time),
    control);
}

function playingCard() {
  const p = App.state.view.playing;
  const volume = App.state.settings.volume;
  return el('section', { class: 'playing' },
    el('span', { class: 'label' }, 'ADHAN PLAYING'),
    el('span', { class: 'name serif' }, p.name),
    el('span', { class: 'arabic', lang: 'ar', dir: 'rtl' }, 'الله أكبر'),
    el('span', { class: 'small muted' }, `${p.time} · ${p.place}`),
    el('div', { class: 'bar' }, el('i', { id: 'elapsedbar' })),
    el('div', { class: 'row between small muted' }, el('span', { id: 'elapsed' }, '0:00'), el('span', {}, minutesSeconds(p.seconds))),
    el('button', { class: 'btn primary wide', id: 'stop', onclick: () => invoke('stop') }, 'Stop adhan'),
    el('div', { class: 'row gap10', style: 'justify-content:center' }, icon('adhan', 15),
      el('input', { type: 'range', min: 0, max: 100, value: volume, 'aria-label': 'Adhan volume', onchange: (e) => change((s) => { s.volume = Number(e.target.value); }).then(render) }),
      el('span', { class: 'small muted' }, `${volume}%`)));
}

function quick() {
  const { view, settings, paused_until_ms: until } = App.state;
  const pause = view.paused
    ? el('button', { class: 'on', title: until ? `Until ${new Date(until - App.skew).toLocaleString([], { weekday: 'short', hour: 'numeric', minute: '2-digit' })}` : null, onclick: () => invoke('pause', { kind: 'resume' }) }, icon('play'), 'Resume sounds')
    : el('button', { onclick: (e) => menu(e.currentTarget, 'Pause sounds', [['For 1 hour', () => invoke('pause', { kind: 'hour' })], ['Until tomorrow', () => invoke('pause', { kind: 'tomorrow' })]]) }, icon('pause'), 'Pause sounds');
  return el('nav', { class: 'quick' },
    pause,
    el('button', { class: settings.pill ? 'on' : '', 'aria-pressed': String(settings.pill), onclick: () => change((s) => { s.pill = !s.pill; }).then(render) }, icon('pill'), 'Pill'),
    el('button', { disabled: view.qibla === null, onclick: () => { page = 'qibla'; render(); } }, icon('qibla'), view.qibla === null ? 'Qibla' : `Qibla ${Math.round(view.qibla)}°`));
}

function qibla() {
  const { view } = App.state;
  const bearing = view.qibla;
  const turned = (deg) => `transform:rotate(${deg}deg)`;
  const image = (name, style) => el('img', { src: `assets/${name}.webp`, alt: '', style });
  let guide = null;
  if (heading !== null) {
    const off = ((bearing - heading + 540) % 360) - 180;
    guide = Math.abs(off) < 3 ? 'You are facing the Qibla' : `Turn ${Math.round(Math.abs(off))}° ${off > 0 ? 'right' : 'left'}`;
  }
  return [
    el('button', { class: 'row gap8 strong', onclick: () => { page = 'today'; render(); } }, icon('back'), view.place),
    el('div', { class: 'dial', role: 'img', 'aria-label': `Qibla ${Math.round(bearing)} degrees from north` },
      el('div', { class: 'layers', style: heading === null ? '' : turned(-heading) },
        image('throne'), image('body'), image('rete'), image('kaaba', turned(bearing)), image('needle', turned(bearing)), image('hub'))),
    el('div', { class: 'col center' },
      el('span', { class: 'bearing serif' }, `${Math.round(bearing)}°`),
      el('span', { class: 'muted' }, `from true north, clockwise (${view.qibla_words})`),
      el('span', { class: 'gold strong' }, `${view.makkah_km.toLocaleString('en-GB')} km to Makkah`),
      guide ? el('span', { class: 'strong', style: 'margin-top:8px' }, guide) : null),
    heading === null ? el('p', { class: 'small muted center', style: 'margin:0' },
      `This PC reports no compass, so the dial keeps north at the top. Find north with your phone or a map, then turn ${Math.round(bearing)}° to the right.`) : null,
  ];
}

function today() {
  const { view, place_problem: unknown, locating } = App.state;
  if (view.status === 'noplace') {
    return [el('div', { class: 'empty' }, mark(44), el('span', { class: 'strong' }, locating ? 'Finding where you are…' : 'Where are you?'),
      el('span', {}, 'Prayer times start once your place is chosen.'),
      el('button', { class: 'btn primary', onclick: () => openSettings('location') }, 'Choose your place'))];
  }
  if (view.status === 'loading') {
    return [el('div', { class: 'skeleton big' }, `Fetching times for ${view.place.split(',')[0] || 'your place'}…`), [1, 2, 3, 4, 5].map(() => el('div', { class: 'skeleton' }))];
  }
  if (view.status === 'nodata') {
    return [banner(view.banner), el('div', { class: 'empty' }, icon(unknown ? 'warn' : 'cloudoff', 34),
      el('span', { class: 'strong' }, unknown ? 'We could not find that place.' : 'We never guess prayer times.'),
      el('button', { class: 'btn primary', onclick: () => (unknown ? openSettings('location') : invoke('check_again')) }, unknown ? 'Choose another' : 'Try again'))];
  }
  if (view.playing) {
    const from = Math.max(0, view.rows.findIndex((r) => r.state === 'now'));
    const n = view.next;
    return [playingCard(), el('div', { class: 'times' }, view.rows.slice(from, from + 3).map(timeRow)),
      el('div', { class: 'small muted' }, n ? el('span', { id: 'nextin' }) : null, ' Esc also stops the adhan.')];
  }
  return [
    banner(view.banner),
    view.ramadan ? el('div', { class: 'ramadan row gap10' }, icon('moon', 15), el('span', { class: 'strong' }, `Ramadan ${view.ramadan.day}`), el('span', { class: 'small muted' }, `Iftar today ${view.ramadan.iftar}`)) : null,
    hero(),
    el('div', { class: 'times' }, view.rows.map(timeRow)),
    quick(),
  ];
}

function render() {
  if (page === 'qibla' && App.state.view.qibla === null) page = 'today';
  const parts = page === 'qibla' ? qibla() : [header(), today()];
  root.replaceChildren(...parts.flat(Infinity).filter(Boolean));
  tick();
  fit();
}

function tick() {
  const view = App.state?.view;
  if (!view) return;
  const n = view.next;
  const count = document.getElementById('count');
  if (n && count) {
    count.textContent = clock((n.at_ms - now()) / 1000);
    const done = (now() - n.from_ms) / Math.max(1, n.at_ms - n.from_ms);
    document.getElementById('progress').style.width = `${Math.min(100, Math.max(0, done * 100))}%`;
  }
  const elapsed = document.getElementById('elapsed');
  if (view.playing && elapsed) {
    const seconds = Math.min(view.playing.seconds, (now() - view.playing.started_ms) / 1000);
    elapsed.textContent = minutesSeconds(seconds);
    document.getElementById('elapsedbar').style.width = `${(seconds / view.playing.seconds) * 100}%`;
    const next = document.getElementById('nextin');
    if (next && n) next.textContent = `Next: ${n.name} in ${hoursMinutes((n.at_ms - now()) / 1000)}.`;
  }
}

async function readCompass() {
  if (page !== 'qibla' || document.hidden) return;
  const found = await invoke('heading');
  const rounded = found === null ? null : Math.round(found);
  if (rounded !== heading) { heading = rounded; render(); }
}
setInterval(readCompass, 500);

addEventListener('keydown', (e) => {
  if (e.key !== 'Escape') return;
  if (openMenu) closeMenu();
  else if (App.state?.view.playing) invoke('stop');
  else if (page === 'qibla') { page = 'today'; render(); }
  else invoke('hide', { window: 'flyout' });
});

start(render, tick, (wanted) => { page = wanted; closeMenu(); height = 0; render(); });
// Pictures and fonts arriving can change the height.
addEventListener('load', fit);
document.fonts.ready.then(() => App.state && fit());
