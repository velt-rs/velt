/* Velt website – the only script. No dependencies, no tracking.
   Theme toggle, code highlighting, copy buttons, docs table of contents, menus and the
   community package list on /packages/ (loaded from crates.io only after the visitor asks for it). */
(function () {
  'use strict';

  var root = document.documentElement;
  var KEY_THEME = 'velt-theme';
  var KEY_CRATES = 'velt-crates-ok';

  function store(key, value) {
    try {
      if (value === null) localStorage.removeItem(key);
      else localStorage.setItem(key, value);
    } catch (e) { /* private mode */ }
  }
  function read(key) {
    try { return localStorage.getItem(key); } catch (e) { return null; }
  }

  // ---------------------------------------------------------------- live region for screen readers
  var live = document.createElement('div');
  live.className = 'sr-only';
  live.setAttribute('role', 'status');
  live.setAttribute('aria-live', 'polite');
  document.body.appendChild(live);
  function say(text) {
    live.textContent = '';
    window.setTimeout(function () { live.textContent = text; }, 30);
  }

  // ---------------------------------------------------------------- theme
  var metaColor = document.querySelector('meta[name="theme-color"]');
  function applyTheme(theme) {
    root.setAttribute('data-theme', theme);
    if (metaColor) metaColor.setAttribute('content', theme === 'light' ? '#ffffff' : '#09090b');
    document.querySelectorAll('[data-theme-toggle]').forEach(function (b) {
      b.setAttribute('aria-label', theme === 'light' ? 'Switch to dark theme' : 'Switch to light theme');
      b.setAttribute('title', theme === 'light' ? 'Dark theme' : 'Light theme');
    });
  }
  applyTheme(root.getAttribute('data-theme') === 'light' ? 'light' : 'dark');
  document.querySelectorAll('[data-theme-toggle]').forEach(function (b) {
    b.addEventListener('click', function () {
      var next = root.getAttribute('data-theme') === 'light' ? 'dark' : 'light';
      applyTheme(next);
      store(KEY_THEME, next);
      say(next === 'light' ? 'Light theme' : 'Dark theme');
    });
  });

  // ---------------------------------------------------------------- syntax highlighting
  var RULES = {
    rust: [
      ['c', /\/\/[^\n]*/],
      ['s', /"(?:\\.|[^"\\\n])*"/],
      ['a', /#!?\[[^\]\n]*\]/],
      ['m', /\b[a-z_][a-z0-9_]*!(?=[(\[{])/],
      ['k', /\b(?:use|fn|let|mut|move|pub|impl|struct|enum|match|if|else|for|in|while|loop|return|self|Self|true|false|mod|const|static|as|where|type|crate|super|async|await|dyn|ref|Some|None|Ok|Err)\b/],
      ['n', /\b\d[\d_]*(?:\.\d+)?(?:f32|f64|i32|u32|u64|usize)?\b/],
      ['t', /\b[A-Z][A-Za-z0-9_]*\b/],
      ['f', /\b[a-z_][a-z0-9_]*(?=\()/]
    ],
    bash: [
      ['c', /#[^\n]*/],
      ['s', /"(?:\\.|[^"\\\n])*"|'[^'\n]*'/],
      ['t', /\b[A-Z][A-Z0-9_]*=(?=\S)/],
      ['f', /^[a-z][\w.-]*/],
      ['a', /\s--?[a-zA-Z][\w-]*/]
    ],
    toml: [
      ['c', /#[^\n]*/],
      ['t', /^\[[^\]\n]*\]/],
      ['f', /^[A-Za-z0-9_.-]+(?=\s*=)/],
      ['s', /"(?:\\.|[^"\\\n])*"/],
      ['k', /\b(?:true|false)\b/],
      ['n', /\b\d+(?:\.\d+)*\b/]
    ],
    script: [
      ['c', /#[^\n]*/],
      ['f', /^[a-z][a-z-]*/]
    ]
  };
  function esc(s) {
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }
  function highlight(code) {
    var lang = code.getAttribute('data-lang');
    var rules = RULES[lang];
    if (!rules) return;
    var text = code.textContent;
    var re = new RegExp(rules.map(function (r) { return '(' + r[1].source + ')'; }).join('|'), 'gm');
    var out = '';
    var last = 0;
    var m;
    while ((m = re.exec(text))) {
      if (m[0] === '') { re.lastIndex++; continue; }
      var i = 1;
      while (m[i] === undefined) i++;
      var cls = rules[i - 1][0];
      // A shell comment only starts at the line start or after whitespace.
      if (cls === 'c' && lang !== 'rust' && m.index > 0 && !/\s/.test(text.charAt(m.index - 1))) {
        re.lastIndex = m.index + 1;
        continue;
      }
      out += esc(text.slice(last, m.index)) + '<span class="tok-' + cls + '">' + esc(m[0]) + '</span>';
      last = m.index + m[0].length;
    }
    code.innerHTML = out + esc(text.slice(last));
  }
  document.querySelectorAll('pre code[data-lang]').forEach(highlight);

  // ---------------------------------------------------------------- copy
  var COPY_ICON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15V5a2 2 0 0 1 2-2h10"/></svg>';
  function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) return navigator.clipboard.writeText(text);
    return new Promise(function (resolve, reject) {
      var ta = document.createElement('textarea');
      ta.value = text;
      ta.setAttribute('readonly', '');
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      try { document.execCommand('copy') ? resolve() : reject(new Error('copy')); } catch (e) { reject(e); }
      ta.remove();
    });
  }
  function done(btn) {
    var label = btn.querySelector('.copy__label');
    var before = label ? label.textContent : null;
    btn.setAttribute('data-done', '');
    if (label) label.textContent = 'Copied';
    say('Copied to clipboard');
    window.setTimeout(function () {
      btn.removeAttribute('data-done');
      if (label) label.textContent = before;
    }, 1600);
  }
  function makeCopyButton(getText, name) {
    var b = document.createElement('button');
    b.type = 'button';
    b.className = 'copy';
    b.innerHTML = COPY_ICON + '<span class="copy__label">Copy</span>';
    b.setAttribute('aria-label', name ? 'Copy ' + name : 'Copy code');
    b.addEventListener('click', function () {
      copyText(getText()).then(function () { done(b); }, function () { say('Copying is not possible'); });
    });
    return b;
  }
  document.querySelectorAll('.code').forEach(function (block) {
    var pre = block.querySelector('pre');
    if (!pre) return;
    var bar = block.querySelector('.code__bar');
    var title = bar ? bar.textContent.trim() : '';
    var btn = makeCopyButton(function () { return pre.textContent.replace(/\n$/, ''); }, title || null);
    if (bar) bar.appendChild(btn);
    else block.appendChild(btn);
  });
  function bindCmd(btn) {
    btn.addEventListener('click', function () {
      copyText(btn.getAttribute('data-copy')).then(function () {
        var t = btn.textContent;
        btn.textContent = 'Copied';
        btn.setAttribute('data-done', '');
        say('Copied to clipboard');
        window.setTimeout(function () { btn.textContent = t; btn.removeAttribute('data-done'); }, 1600);
      }, function () { say('Copying is not possible'); });
    });
  }
  document.querySelectorAll('button[data-copy]').forEach(bindCmd);

  // ---------------------------------------------------------------- menus (<details>) close like menus
  var menus = document.querySelectorAll('details.menu, .toc details');
  menus.forEach(function (d) {
    d.addEventListener('click', function (e) {
      if (e.target.closest('a')) d.removeAttribute('open');
    });
  });
  document.addEventListener('keydown', function (e) {
    if (e.key !== 'Escape') return;
    menus.forEach(function (d) {
      if (d.open && d.classList.contains('menu')) {
        d.removeAttribute('open');
        var s = d.querySelector('summary');
        if (s) s.focus();
      }
    });
  });
  document.addEventListener('click', function (e) {
    document.querySelectorAll('details.menu[open]').forEach(function (d) {
      if (!d.contains(e.target)) d.removeAttribute('open');
    });
  });

  // ---------------------------------------------------------------- docs: highlight the section in view
  var tocLinks = Array.prototype.slice.call(document.querySelectorAll('.toc a[href^="#"]'));
  if (tocLinks.length) {
    var targets = tocLinks.map(function (a) { return document.getElementById(a.getAttribute('href').slice(1)); });
    var ticking = false;
    var spy = function () {
      ticking = false;
      var current = 0;
      for (var i = 0; i < targets.length; i++) {
        if (targets[i] && targets[i].getBoundingClientRect().top < 140) current = i;
      }
      tocLinks.forEach(function (a, i) {
        if (i === current) a.setAttribute('aria-current', 'true');
        else a.removeAttribute('aria-current');
      });
    };
    window.addEventListener('scroll', function () {
      if (!ticking) { ticking = true; window.requestAnimationFrame(spy); }
    }, { passive: true });
    spy();
  }

  // ---------------------------------------------------------------- /packages/: community packages from crates.io
  var box = document.getElementById('community');
  if (!box) return;

  // Velt's own crates: shown as official above, never as community packages.
  var OFFICIAL = ['velt', 'velt-kit', 'velt-core', 'velt-ui', 'velt-render', 'velt-text', 'velt-shell', 'velt-update', 'velt-cli'];
  var API = 'https://crates.io/api/v1/crates?per_page=50&sort=recent-updates';
  var list = document.getElementById('community-list');
  var state = document.getElementById('community-state');
  var loadBtn = document.getElementById('community-load');
  var forget = document.getElementById('community-forget');

  function fetchJson(url) {
    var ctrl = 'AbortController' in window ? new AbortController() : null;
    var timer = ctrl ? window.setTimeout(function () { ctrl.abort(); }, 12000) : 0;
    return fetch(url, { headers: { Accept: 'application/json' }, signal: ctrl ? ctrl.signal : undefined })
      .then(function (r) {
        window.clearTimeout(timer);
        if (!r.ok) throw new Error('HTTP ' + r.status);
        return r.json();
      });
  }

  function el(tag, cls, text) {
    var n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text !== undefined && text !== null) n.textContent = text;
    return n;
  }

  var dateFmt = new Intl.DateTimeFormat('en-US', { day: 'numeric', month: 'short', year: 'numeric' });
  var numFmt = new Intl.NumberFormat('en-US');

  function card(c) {
    var short = c.name.replace(/^velt-/, '');
    var li = el('li', 'pkg');
    var head = el('div', 'pkg__head');
    var a = el('a', 'pkg__name link', c.name);
    a.href = 'https://crates.io/crates/' + encodeURIComponent(c.name);
    a.rel = 'noopener';
    head.appendChild(a);
    head.appendChild(el('span', 'badge', 'Community'));
    li.appendChild(head);
    var body = el('div', 'stack');
    body.style.gap = '12px';
    body.appendChild(el('p', null, c.description ? c.description.trim() : 'No description.'));
    var meta = el('p', 'pkg__meta');
    var version = c.max_stable_version || c.newest_version || c.max_version;
    if (version) meta.appendChild(el('span', null, 'v' + version));
    meta.appendChild(el('span', null, numFmt.format(c.downloads || 0) + ' Downloads'));
    if (c.updated_at) meta.appendChild(el('span', null, 'updated ' + dateFmt.format(new Date(c.updated_at))));
    body.appendChild(meta);
    li.appendChild(body);
    var cmd = el('div', 'cmd');
    cmd.appendChild(el('code', null, 'velt add ' + short));
    var btn = el('button', null, 'Copy');
    btn.type = 'button';
    btn.setAttribute('data-copy', 'velt add ' + short);
    btn.setAttribute('aria-label', 'Copy velt add ' + short);
    bindCmd(btn);
    cmd.appendChild(btn);
    li.appendChild(cmd);
    return li;
  }

  function showState(kind, title, text) {
    state.hidden = false;
    state.innerHTML = '';
    if (kind === 'loading') state.appendChild(el('div', 'spinner'));
    state.appendChild(el('h3', null, title));
    if (text) state.appendChild(el('p', null, text));
    if (kind === 'empty') {
      var a = el('a', 'btn btn--ghost btn--sm', 'How to publish a package');
      a.href = '#veroeffentlichen';
      state.appendChild(a);
    }
    if (kind === 'error') {
      var retry = el('button', 'btn btn--ghost btn--sm', 'Try again');
      retry.type = 'button';
      retry.addEventListener('click', load);
      state.appendChild(retry);
    }
  }

  function isVelt(c) {
    return typeof c.name === 'string' && c.name.indexOf('velt-') === 0 && OFFICIAL.indexOf(c.name) === -1;
  }

  function load() {
    store(KEY_CRATES, '1');
    if (loadBtn) loadBtn.hidden = true;
    if (forget) forget.hidden = false;
    list.innerHTML = '';
    showState('loading', 'Loading packages from crates.io …');
    Promise.allSettled([fetchJson(API + '&keyword=velt-plugin'), fetchJson(API + '&q=velt-')]).then(function (res) {
      if (res[0].status === 'rejected' && res[1].status === 'rejected') {
        showState('error', 'crates.io is not reachable right now.',
          'You can also search in the terminal: velt search <term>.');
        return;
      }
      var found = {};
      // (a) Keyword `velt-plugin` – the convention from `velt new … --template plugin`.
      if (res[0].status === 'fulfilled') {
        (res[0].value.crates || []).filter(isVelt).forEach(function (c) { found[c.name] = c; });
      }
      // (b) Name search: crates.io searches fuzzy (it also finds "svelte"), so only `velt-*` crates whose
      //     description names Velt count.
      if (res[1].status === 'fulfilled') {
        (res[1].value.crates || []).filter(function (c) {
          return isVelt(c) && /\bVelt\b/.test(c.description || '');
        }).forEach(function (c) { found[c.name] = c; });
      }
      var crates = Object.keys(found).map(function (k) { return found[k]; });
      crates.sort(function (a, b) { return String(b.updated_at).localeCompare(String(a.updated_at)); });
      if (!crates.length) {
        showState('empty', 'No community packages yet — build the first one!',
          'As soon as a crate named velt-<name> with the keyword velt-plugin is on crates.io, it shows up here.');
        return;
      }
      state.hidden = true;
      crates.forEach(function (c) { list.appendChild(card(c)); });
      say(crates.length + (crates.length === 1 ? ' package loaded' : ' packages loaded'));
    });
  }

  if (loadBtn) loadBtn.addEventListener('click', load);
  if (forget) {
    forget.addEventListener('click', function () {
      store(KEY_CRATES, null);
      forget.hidden = true;
      say('The list will no longer load automatically.');
    });
  }
  if (read(KEY_CRATES) === '1') load();
})();
