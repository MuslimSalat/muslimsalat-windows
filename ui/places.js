// Choosing a place: city search, as used by Settings and the first run.
'use strict';

const Places = { text: '', found: null, error: '', searching: false, locationError: '' };

async function searchPlace(redraw) {
  const text = Places.text.trim();
  if (!text) return;
  Object.assign(Places, { searching: true, found: null, error: '' });
  redraw();
  try {
    Places.found = await invoke('search', { text });
  } catch (e) {
    Places.error = e;
  }
  Places.searching = false;
  redraw();
}

async function useLocation(redraw) {
  Object.assign(Places, { locationError: '', searching: true });
  redraw();
  try {
    take(await invoke('use_location'));
    Object.assign(Places, { found: null, text: '' });
  } catch (e) {
    Places.locationError = e;
  }
  Places.searching = false;
  redraw();
}

function searchBox(redraw) {
  return el('label', { class: 'field' }, icon('search', 15),
    el('input', {
      type: 'search', id: 'search', placeholder: 'Search a city and press Enter', 'aria-label': 'Search a city', value: Places.text, autocomplete: 'off', spellcheck: 'false',
      oninput: (e) => { Places.text = e.target.value; },
      onkeydown: (e) => { if (e.key === 'Enter') searchPlace(redraw); },
    }));
}

function locationProblem(reason) {
  if (!reason) return null;
  return el('div', { class: 'col gap8' },
    el('span', { class: 'small' }, reason === 'denied' ? 'Windows location is off for this app. Searching works just as well.' : 'Windows could not tell where this PC is. Search for your city instead.'),
    reason === 'denied' ? el('div', {}, el('button', { class: 'btn', onclick: () => invoke('windows_settings', { page: 'location' }) }, 'Open Windows location settings')) : null);
}

/** What the search came back with. `use` takes the found place. */
function searchResult(redraw, use, save) {
  if (Places.searching) return el('span', { class: 'small muted', role: 'status' }, 'Looking…');
  if (Places.error) {
    const [title, hint] = Places.error === 'notfound' ? ['We could not find that place.', 'Try another spelling, or add the country.']
      : Places.error === 'offline' ? ['No connection.', 'Searching needs the internet.'] : ['The server did not answer.', 'Try again in a moment.'];
    return el('div', { class: 'col', role: 'alert' }, el('span', { class: 'row gap8 strong' }, icon('warn'), title), el('span', { class: 'small muted' }, hint));
  }
  const f = Places.found;
  if (!f) return null;
  return el('div', { class: 'col gap8' },
    el('div', { class: 'card on col' }, el('span', { class: 'strong' }, f.label), el('span', { class: 'small muted' }, `Times: ${f.method}`)),
    el('span', { class: 'small muted' }, 'Not this one? Add the state or country to your search.'),
    el('div', { class: 'row gap8' },
      el('button', { class: 'btn primary', onclick: () => use(f) }, 'Use this place'),
      save ? el('button', { class: 'btn', onclick: () => save(f) }, 'Save to list') : null));
}
