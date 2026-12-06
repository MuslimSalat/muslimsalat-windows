// Stands in for the app when the pages are looked at in an ordinary browser. Never shipped.
'use strict';
(() => {
  const query = new URLSearchParams(location.search);
  const state = structuredClone(window.PREVIEW.scenarios[query.get('s') || 'today']);
  if (query.get('theme')) state.settings.theme = query.get('theme');
  const calls = {
    snapshot: () => state,
    save: ({ settings }) => { state.settings = settings; return state; },
    methods: () => window.PREVIEW.methods,
    search: () => ({ query: 'springfield', label: 'Springfield, MO, USA', method: 'ISNA / Fiqh Council of North America (15°)' }),
    notifications_on: () => true,
    heading: () => null,
  };
  window.__TAURI__ = {
    core: { invoke: async (name, args) => (calls[name] ? calls[name](args) : null) },
    webviewWindow: { getCurrentWebviewWindow: () => ({ listen: async () => () => {} }) },
    window: { getCurrentWindow: () => ({ startDragging: async () => {} }) },
  };
  // Steps a page through to what is to be shown.
  addEventListener('load', () => setTimeout(() => {
    for (const step of (query.get('do') || '').split(';').filter(Boolean)) {
      const [verb, value] = step.split(':');
      if (verb === 'click') [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === value || b.getAttribute('aria-label') === value)?.click();
      if (verb === 'search') { const i = document.getElementById('search'); i.value = value; i.dispatchEvent(new Event('input')); i.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' })); }
    }
  }, 300));
  // Says what does not fit, for the render script to read.
  addEventListener('load', () => setTimeout(() => {
    const app = document.getElementById('app');
    const wide = [...document.querySelectorAll('body *')].filter((e) => e.getBoundingClientRect().right > innerWidth + 1).map((e) => e.className || e.tagName);
    const broken = [...document.images].filter((i) => !i.complete || i.naturalWidth === 0).map((i) => i.getAttribute('src'));
    parent.postMessage({ name: query.get('id'), height: Math.ceil(app.getBoundingClientRect().height), wide: wide.slice(0, 5), broken }, '*');
  }, 900));
})();
