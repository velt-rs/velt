/* Theme und interaktive Beispiele der Velt-Startseite. */
const root = document.documentElement;
const themeButton = document.querySelector('[data-theme-toggle]');
const themeColor = document.querySelector('meta[name="theme-color"]');
function setTheme(dark) {
  const theme = dark ? 'dark' : 'light';
  root.dataset.theme = theme;
  themeButton.setAttribute('aria-pressed', String(dark));
  themeColor.content = dark ? '#08090a' : '#ffffff';
  return theme;
}

setTheme(root.dataset.theme === 'dark');

themeButton.addEventListener('click', () => {
  const theme = setTheme(root.dataset.theme !== 'dark');
  try { localStorage.setItem('velt-theme', theme); } catch {}
});

const patch = document.querySelector('[data-patch]');
if (patch) {
  const counter = patch.querySelector('[data-count]');
  const sizeLiteral = patch.querySelector('[data-size]');
  const patchStatus = patch.querySelector('[data-status]');
  let count = 0;

  patch.querySelector('[data-increment]').addEventListener('click', () => {
    count += 1;
    counter.value = count;
  });

  patch.querySelector('[data-edit]').addEventListener('click', () => {
    const enlarged = patch.toggleAttribute('data-enlarged');
    sizeLiteral.textContent = enlarged ? '72.0' : '48.0';
    patchStatus.textContent = `Font size changed to ${sizeLiteral.textContent} px. Count stayed at ${count}.`;
  });
}

const prompt = document.querySelector('[data-prompt]');
if (prompt) {
  const copyButton = prompt.querySelector('[data-copy]');
  const copyLabel = prompt.querySelector('[data-copy-label]');
  const text = prompt.querySelector('[data-prompt-text]');
  let reset;
  copyButton.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(text.value);
      copyLabel.textContent = 'Copied';
    } catch {
      text.removeAttribute('aria-hidden');
      text.select();
      copyLabel.textContent = document.execCommand('copy') ? 'Copied' : 'Copy failed';
    }
    copyButton.toggleAttribute('data-done', true);
    clearTimeout(reset);
    reset = setTimeout(() => {
      copyLabel.textContent = 'Copy prompt';
      copyButton.removeAttribute('data-done');
    }, 2000);
  });
}

/* ------------------------------------------------------------------
   Unterseiten: Tabs (mit Betriebssystem-Erkennung und gekoppelten
   Gruppen), Kopierknöpfe und die Community-Pakete von crates.io.
   ------------------------------------------------------------------ */
const readStore = (key) => { try { return localStorage.getItem(key); } catch { return null; } };
const writeStore = (key, value) => {
  try { value == null ? localStorage.removeItem(key) : localStorage.setItem(key, value); } catch {}
};

// Ansage für Screenreader (z. B. „Copied").
const live = document.createElement('div');
live.className = 'sr-only';
live.setAttribute('aria-live', 'polite');
document.body.appendChild(live);
const say = (text) => { live.textContent = ''; setTimeout(() => { live.textContent = text; }, 30); };

// Tabs: ARIA, Pfeiltasten, gleiche data-sync-Gruppen schalten mit, OS wird erkannt.
const platform = (() => {
  const p = `${navigator.userAgentData?.platform || navigator.platform || ''} ${navigator.userAgent}`;
  if (/win/i.test(p)) return 'windows';
  if (/android|iphone|ipad/i.test(p)) return 'other';
  if (/linux|x11|cros/i.test(p)) return 'linux';
  return 'macos';
})();
function selectTab(list, tab, fromUser) {
  list.querySelectorAll('[role="tab"]').forEach((t) => {
    const on = t === tab;
    t.setAttribute('aria-selected', String(on));
    t.tabIndex = on ? 0 : -1;
    const panel = document.getElementById(t.getAttribute('aria-controls'));
    if (panel) panel.hidden = !on;
  });
  const group = list.dataset.sync;
  if (!fromUser || !group) return;
  writeStore(`velt-tab-${group}`, tab.dataset.key);
  document.querySelectorAll(`[role="tablist"][data-sync="${group}"]`).forEach((other) => {
    const twin = other !== list && other.querySelector(`[role="tab"][data-key="${tab.dataset.key}"]`);
    if (twin) selectTab(other, twin, false);
  });
}
document.querySelectorAll('[role="tablist"]').forEach((list) => {
  const tabs = [...list.querySelectorAll('[role="tab"]')];
  tabs.forEach((tab, i) => {
    tab.addEventListener('click', () => selectTab(list, tab, true));
    tab.addEventListener('keydown', (e) => {
      const keys = { ArrowRight: (i + 1) % tabs.length, ArrowLeft: (i - 1 + tabs.length) % tabs.length, Home: 0, End: tabs.length - 1 };
      if (!(e.key in keys)) return;
      e.preventDefault();
      tabs[keys[e.key]].focus();
      selectTab(list, tabs[keys[e.key]], true);
    });
  });
  const remembered = list.dataset.sync && readStore(`velt-tab-${list.dataset.sync}`);
  const pick = (remembered && tabs.find((t) => t.dataset.key === remembered))
    || (list.dataset.detect === 'os' && tabs.find((t) => (t.dataset.os || '').split(' ').includes(platform)))
    || tabs.find((t) => t.getAttribute('aria-selected') === 'true')
    || tabs[0];
  if (pick) selectTab(list, pick, false);
});

// Kopieren: Text aus .cmd bzw. .code, ohne Prompt-Zeichen (.dim).
function copyText(text) {
  const fallback = () => {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.cssText = 'position:fixed;top:-1000px;opacity:0';
    document.body.appendChild(ta);
    ta.select();
    const ok = document.execCommand('copy');
    ta.remove();
    return ok ? Promise.resolve() : Promise.reject(new Error('copy failed'));
  };
  return navigator.clipboard && window.isSecureContext ? navigator.clipboard.writeText(text).catch(fallback) : fallback();
}
function copySource(btn) {
  if (btn.dataset.copy) return btn.dataset.copy;
  const box = btn.closest('.cmd, .code');
  const code = box && (box.querySelector('pre code') || box.querySelector('code'));
  if (!code) return '';
  const clone = code.cloneNode(true);
  clone.querySelectorAll('.dim').forEach((n) => n.remove());
  return clone.textContent.replace(/^\n+|\n+$/g, '');
}
document.addEventListener('click', (e) => {
  const btn = e.target.closest('.copy');
  if (!btn) return;
  copyText(copySource(btn)).then(() => {
    btn.setAttribute('data-done', '');
    say('Copied to the clipboard');
    clearTimeout(btn.resetTimer);
    btn.resetTimer = setTimeout(() => btn.removeAttribute('data-done'), 1600);
  }, () => say('Copying is not possible here. Select the text instead.'));
});

// Community-Pakete: erst nach Klick (oder gemerkter Zustimmung) von crates.io laden.
const community = document.getElementById('community');
if (community) {
  const KEY = 'velt-crates-ok';
  // Velts eigene Crates stehen oben als offiziell, nie als Community-Paket.
  const OFFICIAL = ['velt', 'velt-kit', 'velt-core', 'velt-ui', 'velt-render', 'velt-text', 'velt-shell', 'velt-update', 'velt-cli'];
  const API = 'https://crates.io/api/v1/crates?per_page=50&sort=recent-updates';
  const list = document.getElementById('community-list');
  const state = document.getElementById('community-state');
  const loadBtn = document.getElementById('community-load');
  const forget = document.getElementById('community-forget');
  const dateFmt = new Intl.DateTimeFormat('en-US', { day: 'numeric', month: 'short', year: 'numeric' });
  const numFmt = new Intl.NumberFormat('en-US');
  const COPY_SVG = '<svg class="i-copy" viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="9" width="12" height="12" rx="2.5"/><path d="M5 15V5a2 2 0 0 1 2-2h10"/></svg><svg class="i-check" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>';
  const el = (tag, cls, text) => {
    const n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text != null) n.textContent = text;
    return n;
  };
  const fetchJson = (url) => {
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), 12000);
    return fetch(url, { headers: { Accept: 'application/json' }, signal: ctrl.signal }).then((r) => {
      clearTimeout(timer);
      if (!r.ok) throw new Error(`HTTP ${r.status}`);
      return r.json();
    });
  };
  function item(c) {
    const short = c.name.replace(/^velt-/, '');
    const li = el('li');
    const head = el('div', 'name-row');
    const h = el('h3');
    const a = el('a', null, c.name);
    a.href = `https://crates.io/crates/${encodeURIComponent(c.name)}`;
    a.rel = 'noopener';
    h.appendChild(a);
    head.append(h, el('span', 'tag', 'Community'));
    const version = c.max_stable_version || c.newest_version || c.max_version;
    const meta = [version ? `v${version}` : null, `${numFmt.format(c.downloads || 0)} downloads`,
      c.updated_at ? `updated ${dateFmt.format(new Date(c.updated_at))}` : null].filter(Boolean).join(' · ');
    const cmd = el('div', 'cmd');
    cmd.appendChild(el('code', null, `velt add ${short}`));
    const btn = el('button', 'copy');
    btn.type = 'button';
    btn.setAttribute('aria-label', `Copy velt add ${short}`);
    btn.innerHTML = COPY_SVG;
    cmd.appendChild(btn);
    li.append(head, el('p', null, c.description ? c.description.trim() : 'No description.'), el('p', 'meta', meta), cmd);
    return li;
  }
  function showState(kind, title, text) {
    state.hidden = false;
    state.replaceChildren(el('h3', null, title));
    if (text) state.appendChild(el('p', null, text));
    if (kind === 'empty') {
      const a = el('a', 'btn btn-outline', 'How to publish a package');
      a.href = '#publish';
      state.appendChild(a);
    }
    if (kind === 'error') {
      const retry = el('button', 'btn btn-outline', 'Try again');
      retry.type = 'button';
      retry.addEventListener('click', load);
      state.appendChild(retry);
    }
  }
  const isVelt = (c) => typeof c.name === 'string' && c.name.startsWith('velt-') && !OFFICIAL.includes(c.name);
  function load() {
    writeStore(KEY, '1');
    loadBtn.hidden = true;
    forget.hidden = false;
    list.replaceChildren();
    showState('loading', 'Loading packages from crates.io …');
    Promise.allSettled([fetchJson(`${API}&keyword=velt-plugin`), fetchJson(`${API}&q=velt-`)]).then((res) => {
      if (res.every((r) => r.status === 'rejected')) {
        showState('error', 'crates.io is not reachable right now.', 'You can also search in the terminal: velt search <term>.');
        return;
      }
      const found = {};
      // (a) Stichwort velt-plugin: die Konvention aus `velt new … --template plugin`.
      if (res[0].status === 'fulfilled') (res[0].value.crates || []).filter(isVelt).forEach((c) => { found[c.name] = c; });
      // (b) Die Namenssuche ist unscharf (findet auch „svelte"), daher nur velt-*-Crates, die Velt nennen.
      if (res[1].status === 'fulfilled') {
        (res[1].value.crates || []).filter((c) => isVelt(c) && /\bVelt\b/.test(c.description || '')).forEach((c) => { found[c.name] = c; });
      }
      const crates = Object.values(found).sort((a, b) => String(b.updated_at).localeCompare(String(a.updated_at)));
      if (!crates.length) {
        showState('empty', 'No community packages yet. Build the first one.',
          'Once a crate named velt-<name> with the keyword velt-plugin is on crates.io, it shows up here.');
        return;
      }
      state.hidden = true;
      crates.forEach((c) => list.appendChild(item(c)));
      say(`${crates.length} ${crates.length === 1 ? 'package' : 'packages'} loaded`);
    });
  }
  loadBtn.addEventListener('click', load);
  forget.addEventListener('click', () => {
    writeStore(KEY, null);
    forget.hidden = true;
    say('The list will no longer load by itself.');
  });
  if (readStore(KEY) === '1') load();
}
