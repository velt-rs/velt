/* Velt website — one small script, no dependencies, nothing loaded from third parties (the crates.io list on
   /packages.html loads only after the visitor asks for it).
   Theme · live region · tabs · copy · syntax highlighting · menus · nav · hero field (WebGL) · light/dark compare ·
   loupe · live-patch demo · docs table of contents · community packages. */
(() => {
  'use strict';

  const doc = document;
  const root = doc.documentElement;
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
  const $ = (sel, el = doc) => el.querySelector(sel);
  const $$ = (sel, el = doc) => Array.from(el.querySelectorAll(sel));
  const store = (key, value) => {
    try {
      if (value == null) localStorage.removeItem(key);
      else localStorage.setItem(key, value);
    } catch (_) {
      /* private mode: nothing to remember */
    }
  };
  const read = (key) => {
    try {
      return localStorage.getItem(key);
    } catch (_) {
      return null;
    }
  };
  const wait = (ms) => new Promise((r) => window.setTimeout(r, ms));
  const onView = (el, fn, threshold = 0.35) => {
    if (!('IntersectionObserver' in window)) return fn();
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          io.disconnect();
          fn();
        }
      },
      { threshold }
    );
    io.observe(el);
  };

  // ---------------------------------------------------------------- live region (announcements)
  const live = doc.createElement('div');
  live.className = 'sr-only';
  live.setAttribute('aria-live', 'polite');
  doc.body.appendChild(live);
  const say = (text) => {
    live.textContent = '';
    window.setTimeout(() => (live.textContent = text), 30);
  };

  // ---------------------------------------------------------------- theme (dark by default, remembered)
  const KEY_THEME = 'velt-theme';
  const themeColor = $('meta[name="theme-color"]');
  const themeListeners = [];
  const currentTheme = () => (root.dataset.theme === 'light' ? 'light' : 'dark');
  function applyTheme(theme) {
    root.dataset.theme = theme;
    if (themeColor) themeColor.setAttribute('content', theme === 'light' ? '#ffffff' : '#09090b');
    $$('.theme-toggle').forEach((b) =>
      b.setAttribute('aria-label', theme === 'light' ? 'Switch to dark theme' : 'Switch to light theme')
    );
    themeListeners.forEach((fn) => fn(theme));
  }
  applyTheme(currentTheme());
  $$('.theme-toggle').forEach((btn) =>
    btn.addEventListener('click', () => {
      const next = currentTheme() === 'light' ? 'dark' : 'light';
      store(KEY_THEME, next);
      if (!doc.startViewTransition || reduced.matches) {
        applyTheme(next);
        return;
      }
      // A circle that grows from the button, like Velt's own theme switch.
      const r = btn.getBoundingClientRect();
      const x = r.left + r.width / 2;
      const y = r.top + r.height / 2;
      const end = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
      root.classList.add('vt-theme');
      let switched = false;
      const vt = doc.startViewTransition(() => {
        switched = true;
        applyTheme(next);
      });
      // Never leave the theme waiting on a transition that doesn't start (background tabs, some headless setups).
      window.setTimeout(() => {
        if (switched) return;
        vt.skipTransition();
        applyTheme(next);
        root.classList.remove('vt-theme');
      }, 300);
      vt.ready
        .then(() =>
          root.animate(
            { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${end}px at ${x}px ${y}px)`] },
            { duration: 560, easing: 'cubic-bezier(0.2, 0.8, 0.2, 1)', pseudoElement: '::view-transition-new(root)' }
          )
        )
        .catch(() => {});
      vt.finished.finally(() => root.classList.remove('vt-theme'));
    })
  );

  // ---------------------------------------------------------------- tabs (ARIA, arrow keys, synced groups, OS detection)
  const platform = (() => {
    const p = ((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '') + ' ' +
      navigator.userAgent;
    if (/win/i.test(p)) return 'windows';
    if (/android|iphone|ipad/i.test(p)) return 'other';
    if (/linux|x11|cros/i.test(p)) return 'linux';
    return 'macos';
  })();
  function selectTab(list, tab, fromUser) {
    $$('[role="tab"]', list).forEach((t) => {
      const on = t === tab;
      t.setAttribute('aria-selected', String(on));
      t.tabIndex = on ? 0 : -1;
      const panel = doc.getElementById(t.getAttribute('aria-controls'));
      if (panel) panel.hidden = !on;
    });
    const group = list.dataset.sync;
    if (!fromUser || !group) return;
    store('velt-tab-' + group, tab.dataset.key);
    $$(`[role="tablist"][data-sync="${group}"]`).forEach((other) => {
      if (other === list) return;
      const twin = $(`[role="tab"][data-key="${tab.dataset.key}"]`, other);
      if (twin) selectTab(other, twin, false);
    });
  }
  $$('[role="tablist"]').forEach((list) => {
    const tabs = $$('[role="tab"]', list);
    tabs.forEach((tab, i) => {
      tab.addEventListener('click', () => selectTab(list, tab, true));
      tab.addEventListener('keydown', (e) => {
        let j = -1;
        if (e.key === 'ArrowRight') j = (i + 1) % tabs.length;
        else if (e.key === 'ArrowLeft') j = (i - 1 + tabs.length) % tabs.length;
        else if (e.key === 'Home') j = 0;
        else if (e.key === 'End') j = tabs.length - 1;
        if (j < 0) return;
        e.preventDefault();
        tabs[j].focus();
        selectTab(list, tabs[j], true);
      });
    });
    const remembered = list.dataset.sync && read('velt-tab-' + list.dataset.sync);
    const pick =
      (remembered && tabs.find((t) => t.dataset.key === remembered)) ||
      (list.dataset.detect === 'os' && tabs.find((t) => (t.dataset.os || '').split(' ').includes(platform))) ||
      tabs.find((t) => t.getAttribute('aria-selected') === 'true') ||
      tabs[0];
    if (pick) selectTab(list, pick, false);
  });

  // ---------------------------------------------------------------- copy
  function copyText(text) {
    const fallback = () =>
      new Promise((resolve, reject) => {
        const ta = doc.createElement('textarea');
        ta.value = text;
        ta.setAttribute('readonly', '');
        ta.style.cssText = 'position:fixed;top:-1000px;opacity:0';
        doc.body.appendChild(ta);
        ta.select();
        const ok = doc.execCommand('copy');
        ta.remove();
        ok ? resolve() : reject(new Error('copy failed'));
      });
    if (navigator.clipboard && window.isSecureContext) return navigator.clipboard.writeText(text).catch(fallback);
    return fallback();
  }
  function textOf(el) {
    const clone = el.cloneNode(true);
    $$('.prompt, .p, .o, [data-nocopy]', clone).forEach((n) => n.remove());
    return clone.textContent.replace(/\n+$/, '').replace(/^\n+/, '');
  }
  function copySource(btn) {
    if (btn.dataset.copy) return btn.dataset.copy;
    if (btn.dataset.copyFrom) {
      const el = $(btn.dataset.copyFrom);
      return el ? textOf(el) : '';
    }
    const box = btn.closest('.cmd, .code, .term');
    if (!box) return '';
    const cmds = $$('[data-cmd]', box);
    if (cmds.length) return cmds.map((c) => textOf(c).trim()).join('\n');
    const code = $('pre code', box) || $('code', box);
    return code ? textOf(code) : '';
  }
  doc.addEventListener('click', (e) => {
    const btn = e.target.closest('.copy');
    if (!btn) return;
    copyText(copySource(btn)).then(
      () => {
        btn.setAttribute('data-done', '');
        say('Copied to the clipboard');
        window.clearTimeout(btn._t);
        btn._t = window.setTimeout(() => btn.removeAttribute('data-done'), 1600);
      },
      () => say('Copying is not possible here. Select the text instead.')
    );
  });

  // ---------------------------------------------------------------- syntax highlighting (tiny, regex based)
  const RULES = {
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
    powershell: [
      ['c', /#[^\n]*/],
      ['s', /"(?:`.|[^"`\n])*"|'[^'\n]*'/],
      ['f', /^[a-z][\w.-]*|\|\s*[a-z][\w-]*/i],
      ['a', /\s-[a-zA-Z][\w-]*/]
    ],
    toml: [
      ['c', /#[^\n]*/],
      ['t', /^\[[^\]\n]*\]/],
      ['f', /^[A-Za-z0-9_.-]+(?=\s*=)/],
      ['s', /"(?:\\.|[^"\\\n])*"/],
      ['k', /\b(?:true|false)\b/],
      ['n', /\b\d+(?:\.\d+)*\b/]
    ],
    json: [
      ['f', /"(?:\\.|[^"\\\n])*"(?=\s*:)/],
      ['s', /"(?:\\.|[^"\\\n])*"/],
      ['k', /\b(?:true|false|null)\b/],
      ['n', /-?\b\d+(?:\.\d+)?\b/]
    ],
    yaml: [
      ['c', /#[^\n]*/],
      ['s', /"(?:\\.|[^"\\\n])*"|'[^'\n]*'/],
      ['f', /^\s*-?\s*[A-Za-z_][\w-]*(?=:)/]
    ],
    script: [
      ['c', /#[^\n]*/],
      ['f', /^[a-z][a-z-]*/]
    ]
  };
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  function highlight(code) {
    const lang = code.getAttribute('data-lang');
    const rules = RULES[lang];
    if (!rules) return;
    const text = code.textContent;
    const re = new RegExp(rules.map((r) => '(' + r[1].source + ')').join('|'), 'gm' + (lang === 'powershell' ? 'i' : ''));
    let out = '';
    let last = 0;
    let m;
    while ((m = re.exec(text))) {
      if (m[0] === '') {
        re.lastIndex++;
        continue;
      }
      let i = 1;
      while (m[i] === undefined) i++;
      const cls = rules[i - 1][0];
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
  $$('pre code[data-lang]').forEach(highlight);

  // ---------------------------------------------------------------- menus (details/summary): Escape, click outside, link
  doc.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    $$('details.menu[open]').forEach((d) => {
      d.open = false;
      const s = $('summary', d);
      if (s) s.focus();
    });
  });
  doc.addEventListener('click', (e) => {
    $$('details.menu[open]').forEach((d) => {
      if (!d.contains(e.target) || e.target.closest('.menu__panel a')) d.open = false;
    });
  });

  // ---------------------------------------------------------------- nav: a hairline once the page scrolls
  const nav = $('.nav');
  if (nav) {
    let ticking = false;
    const update = () => {
      ticking = false;
      if (window.scrollY > 8) nav.setAttribute('data-stuck', '');
      else nav.removeAttribute('data-stuck');
    };
    window.addEventListener(
      'scroll',
      () => {
        if (!ticking) {
          ticking = true;
          window.requestAnimationFrame(update);
        }
      },
      { passive: true }
    );
    update();
  }

  // ---------------------------------------------------------------- hero field: iso-lines of a squircle SDF (WebGL)
  // The same maths Velt's renderer uses for every corner, drawn as contour lines. A slow ring travels outward;
  // the pointer bends the lines on a spring. ≤30 fps, ≤1.5× DPR, paused off screen, one still frame for reduced motion.
  const field = $('.hero__field');
  if (field) heroField(field);
  function heroField(canvas) {
    const gl = canvas.getContext('webgl', { alpha: true, antialias: false, premultipliedAlpha: true, depth: false });
    if (!gl) return;
    const VS = 'attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}';
    const FS = `precision highp float;
uniform vec2 uRes;uniform float uDpr;uniform float uTime;uniform vec2 uCenter;uniform vec2 uPtr;uniform float uPtrOn;
uniform vec3 uLine;uniform vec3 uBrand;uniform vec3 uBrand2;uniform float uAmt;uniform float uAspect;
float sq(vec2 p){p=abs(p);p.x/=uAspect;vec2 q=p*p;q*=q;return pow(q.x+q.y,.25);}
void main(){
  vec2 px=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y)/uDpr;
  vec2 dp=px-uPtr;float pd=length(dp);
  float bump=uPtrOn*exp(-pd*pd/(2.*150.*150.));
  vec2 p=px-uCenter+dp/(pd+1.)*bump*22.;
  float d=sq(p);
  float sp=28.;
  float k=d/sp;
  float dist=abs(fract(k+.5)-.5)*sp;
  float aa=1.1/uDpr;
  float line=1.-smoothstep(.45,.45+aa,dist);
  float halo=exp(-d/520.);
  float far=exp(-d/1100.);
  float r=mod(uTime*140.,1800.)-140.;
  float ring=exp(-pow((d-r)/110.,2.))*smoothstep(1800.,1000.,r);
  float glow=bump;
  float w=uRes.x/uDpr;
  float m=line*smoothstep(w*.38,w*.86,px.x)*smoothstep(12.,40.,d);
  float wBase=.022+.05*halo;float wRing=ring*.34*far;float wGlow=glow*.42;
  vec3 col=(uLine*wBase+uBrand2*wRing+uBrand*wGlow)*m;
  float a=(wBase+wRing+wGlow)*m;
  gl_FragColor=vec4(col,min(a,1.))*uAmt;
}`;
    const sh = (type, src) => {
      const s = gl.createShader(type);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      return gl.getShaderParameter(s, gl.COMPILE_STATUS) ? s : null;
    };
    const vs = sh(gl.VERTEX_SHADER, VS);
    const fs = sh(gl.FRAGMENT_SHADER, FS);
    if (!vs || !fs) return;
    const prog = gl.createProgram();
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return;
    gl.useProgram(prog);
    const buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(prog, 'p');
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
    const U = {};
    ['uRes', 'uDpr', 'uTime', 'uCenter', 'uPtr', 'uPtrOn', 'uLine', 'uBrand', 'uBrand2', 'uAmt', 'uAspect'].forEach(
      (n) => (U[n] = gl.getUniformLocation(prog, n))
    );

    const hex = (v, fallback) => {
      const m = /#([0-9a-f]{6})/i.exec(v || '');
      const h = m ? m[1] : fallback;
      return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
    };
    function colours() {
      const cs = getComputedStyle(root);
      const light = currentTheme() === 'light';
      gl.uniform3fv(U.uLine, light ? [0.05, 0.06, 0.1] : [0.86, 0.9, 1.0]);
      gl.uniform3fv(U.uBrand, hex(cs.getPropertyValue('--brand'), '3376fb'));
      gl.uniform3fv(U.uBrand2, hex(cs.getPropertyValue(light ? '--brand' : '--brand-2'), 'accdfc'));
      gl.uniform1f(U.uAmt, parseFloat(cs.getPropertyValue('--field-intensity')) || 1);
    }

    let W = 0;
    let H = 0;
    let dpr = 1;
    const centre = { x: 0, y: 0 };
    function resize() {
      const r = canvas.getBoundingClientRect();
      W = r.width;
      H = r.height;
      dpr = Math.min(window.devicePixelRatio || 1, W > 1600 ? 1.25 : 1.5);
      canvas.width = Math.max(1, Math.round(W * dpr));
      canvas.height = Math.max(1, Math.round(H * dpr));
      gl.viewport(0, 0, canvas.width, canvas.height);
      const narrow = W < 760;
      centre.x = narrow ? W * 0.86 : W * 0.5 + Math.min(W, 1200) * 0.36;
      centre.y = narrow ? 150 : Math.min(330, H * 0.3);
      gl.uniform2f(U.uRes, canvas.width, canvas.height);
      gl.uniform1f(U.uDpr, dpr);
      gl.uniform2f(U.uCenter, centre.x, centre.y);
      gl.uniform1f(U.uAspect, narrow ? 1.0 : 1.35);
    }

    // The pointer follows on a spring (Velt's SMOOTH preset: response 0.42 s, damping 1.0).
    const k = Math.pow((2 * Math.PI) / 0.42, 2);
    const c = 2 * Math.sqrt(k);
    const ptr = { x: -9999, y: -9999, vx: 0, vy: 0, tx: -9999, ty: -9999, on: 0, ton: 0 };
    const hero = canvas.closest('.hero') || canvas.parentElement;
    if (window.matchMedia('(hover: hover) and (pointer: fine)').matches) {
      hero.addEventListener(
        'pointermove',
        (e) => {
          const r = canvas.getBoundingClientRect();
          ptr.tx = e.clientX - r.left;
          ptr.ty = e.clientY - r.top;
          if (ptr.x < -9000) {
            ptr.x = ptr.tx;
            ptr.y = ptr.ty;
          }
          ptr.ton = 1;
          wake();
        },
        { passive: true }
      );
      hero.addEventListener('pointerleave', () => (ptr.ton = 0));
    }

    let visible = true;
    let raf = 0;
    let last = 0;
    let clock = 2.4;
    function frame(now) {
      raf = 0;
      if (!visible || doc.hidden) return;
      const dt = Math.min(0.05, last ? (now - last) / 1000 : 0.016);
      if (last && now - last < 32) {
        raf = window.requestAnimationFrame(frame);
        return;
      }
      last = now;
      clock += dt;
      const ax = -k * (ptr.x - ptr.tx) - c * ptr.vx;
      const ay = -k * (ptr.y - ptr.ty) - c * ptr.vy;
      ptr.vx += ax * dt;
      ptr.vy += ay * dt;
      ptr.x += ptr.vx * dt;
      ptr.y += ptr.vy * dt;
      ptr.on += (ptr.ton - ptr.on) * Math.min(1, dt * 4);
      draw();
      raf = window.requestAnimationFrame(frame);
    }
    function draw() {
      gl.uniform1f(U.uTime, clock);
      gl.uniform2f(U.uPtr, ptr.x, ptr.y);
      gl.uniform1f(U.uPtrOn, ptr.on);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    function wake() {
      if (reduced.matches) return;
      if (!raf && visible && !doc.hidden) {
        last = 0;
        raf = window.requestAnimationFrame(frame);
      }
    }
    resize();
    colours();
    draw();
    canvas.setAttribute('data-ready', '');
    themeListeners.push(() => {
      colours();
      draw();
    });
    if ('ResizeObserver' in window)
      new ResizeObserver(() => {
        resize();
        draw();
      }).observe(canvas);
    if ('IntersectionObserver' in window)
      new IntersectionObserver((es) => {
        visible = es[0].isIntersecting;
        if (visible) wake();
      }).observe(canvas);
    doc.addEventListener('visibilitychange', wake);
    reduced.addEventListener('change', () => (reduced.matches ? draw() : wake()));
    wake();
  }

  // ---------------------------------------------------------------- light/dark compare (a range input under a divider)
  $$('.compare').forEach((box) => {
    const input = $('input[type="range"]', box);
    if (!input) return;
    let touched = false;
    const set = (v) => box.style.setProperty('--pos', v + '%');
    input.addEventListener('input', () => {
      touched = true;
      set(input.value);
    });
    set(input.value);
    if (reduced.matches) return;
    onView(
      box,
      () => {
        // One nudge so people see it moves: out to 30 %, over to 66 %, back to 50 % — on a smooth spring.
        const path = [50, 30, 66, 50];
        let seg = 0;
        let t0 = 0;
        const dur = 720;
        const ease = (x) => 1 - Math.pow(1 - x, 3);
        const step = (now) => {
          if (touched) return;
          if (!t0) t0 = now;
          const x = Math.min(1, (now - t0) / dur);
          const v = path[seg] + (path[seg + 1] - path[seg]) * ease(x);
          set(v.toFixed(2));
          input.value = Math.round(v);
          if (x < 1) return window.requestAnimationFrame(step);
          seg++;
          t0 = 0;
          if (seg < path.length - 1) window.requestAnimationFrame(step);
        };
        window.setTimeout(() => window.requestAnimationFrame(step), 300);
      },
      0.6
    );
  });

  // ---------------------------------------------------------------- loupe: the real pixels under the pointer
  $$('.loupe-stage').forEach((stage) => {
    const img = $('img', stage);
    const lens = $('.loupe', stage);
    if (!img || !lens) return;
    let ready = false;
    const prime = () => {
      lens.style.backgroundImage = `url("${img.currentSrc || img.src}")`;
      ready = true;
    };
    stage.addEventListener('pointermove', (e) => {
      if (e.pointerType === 'touch') return;
      if (!ready) prime();
      const s = stage.getBoundingClientRect();
      const r = img.getBoundingClientRect();
      const x = e.clientX - r.left;
      const y = e.clientY - r.top;
      if (x < 0 || y < 0 || x > r.width || y > r.height) {
        lens.removeAttribute('data-on');
        return;
      }
      const zoom = Math.max(2, (img.naturalWidth || r.width * 2) / r.width);
      const size = lens.offsetWidth;
      lens.style.backgroundSize = `${r.width * zoom}px ${r.height * zoom}px`;
      lens.style.backgroundPosition = `${size / 2 - x * zoom}px ${size / 2 - y * zoom}px`;
      lens.style.left = `${e.clientX - s.left}px`;
      lens.style.top = `${e.clientY - s.top}px`;
      lens.setAttribute('data-on', '');
    });
    stage.addEventListener('pointerleave', () => lens.removeAttribute('data-on'));
  });

  // ---------------------------------------------------------------- live patch: the quickstart counter, edited while it runs
  const patch = $('[data-patch]');
  if (patch) livePatch(patch);
  function livePatch(box) {
    const body = $('.mini__body', box);
    const countEl = $('[data-bind="count"]', box);
    const titleEl = $('[data-bind="title"]', box);
    const incEl = $('[data-bind="inc"]', box);
    const status = $('.patch__status', box);
    const statusText = $('[data-status]', box);
    const log = $('[data-log]', box);
    const play = $('[data-play]', box);
    const lit = (k) => $(`.lit[data-k="${k}"]`, box);
    let count = 0;
    let busy = false;
    let played = false;
    const show = () => (countEl.textContent = String(count));
    $('[data-act="inc"]', box).addEventListener('click', () => {
      count++;
      show();
    });
    $('[data-act="dec"]', box).addEventListener('click', () => {
      count--;
      show();
    });

    const EDITS = [
      { k: 'gap', from: '12.0', to: '24.0', apply: (v) => body.style.setProperty('--gap', parseFloat(v) + 'px'),
        label: (a, b) => `.gap(${a}) → .gap(${b})` },
      { k: 'size', from: '48.0', to: '72.0', apply: (v) => body.style.setProperty('--count-size', parseFloat(v)),
        label: (a, b) => `.font_size(${a}) → .font_size(${b})` },
      { k: 'title', from: '"Counter"', to: '"Clicks"', apply: (v) => (titleEl.textContent = v.slice(1, -1)),
        label: (a, b) => `title(${a}) → title(${b})` },
      { k: 'inc', from: '"+1"', to: '"Add one"', apply: (v) => (incEl.textContent = v.slice(1, -1)),
        label: (a, b) => `button_primary(${a}) → button_primary(${b})` }
    ];
    const setStatus = (state, text) => {
      status.dataset.state = state;
      statusText.textContent = text;
    };
    function reset() {
      EDITS.forEach((e) => {
        lit(e.k).textContent = e.from;
        e.apply(e.from);
      });
      setStatus('idle', 'velt dev · watching');
    }
    async function type(el, from, to) {
      if (reduced.matches) {
        el.textContent = to;
        return;
      }
      // Select the old literal, then type the new one.
      el.setAttribute('data-active', '');
      await wait(380);
      el.textContent = '';
      for (const ch of to) {
        await wait(55 + Math.random() * 45);
        el.textContent += ch;
      }
      await wait(160);
    }
    async function run() {
      if (busy) return;
      busy = true;
      play.disabled = true;
      if (played) {
        reset();
        await wait(reduced.matches ? 0 : 500);
      }
      // Some state first, so you can see it survive the edits.
      if (count === 0) {
        const inc = $('[data-act="inc"]', box);
        for (let i = 0; i < 3; i++) {
          inc.classList.add('is-pressed');
          count++;
          show();
          await wait(reduced.matches ? 0 : 150);
          inc.classList.remove('is-pressed');
          await wait(reduced.matches ? 0 : 260);
        }
      }
      for (let i = 0; i < EDITS.length; i++) {
        const e = EDITS[i];
        const el = lit(e.k);
        setStatus('editing', 'editing src/main.rs');
        await type(el, e.from, e.to);
        el.removeAttribute('data-active');
        await wait(reduced.matches ? 0 : 140);
        e.apply(e.to);
        setStatus('patched', 'patched · state kept');
        log.innerHTML = `Edit ${i + 1} of ${EDITS.length} · <b>${esc(e.label(e.from, e.to))}</b> · count is still ${count}`;
        await wait(reduced.matches ? 0 : 1100);
      }
      say(`All four literals changed while the counter kept its value, ${count}.`);
      played = true;
      busy = false;
      play.disabled = false;
      $('[data-play-label]', play).textContent = 'Replay the edits';
    }
    play.addEventListener('click', run);
    if (!reduced.matches) onView(box, () => window.setTimeout(run, 500), 0.55);
  }

  // ---------------------------------------------------------------- docs: table of contents follows the reading position
  const tocLinks = $$('.toc a[href^="#"]');
  if (tocLinks.length) {
    const targets = tocLinks.map((a) => doc.getElementById(decodeURIComponent(a.getAttribute('href').slice(1))));
    let ticking = false;
    const spy = () => {
      ticking = false;
      const line = 140;
      let active = -1;
      targets.forEach((t, i) => {
        if (t && t.getBoundingClientRect().top < line) active = i;
      });
      if (window.innerHeight + window.scrollY >= doc.documentElement.scrollHeight - 4) active = targets.length - 1;
      tocLinks.forEach((a, i) => {
        if (i === active) a.setAttribute('aria-current', 'true');
        else a.removeAttribute('aria-current');
      });
    };
    window.addEventListener(
      'scroll',
      () => {
        if (!ticking) {
          ticking = true;
          window.requestAnimationFrame(spy);
        }
      },
      { passive: true }
    );
    spy();
  }

  // ---------------------------------------------------------------- /packages.html: community packages from crates.io
  const box = doc.getElementById('community');
  if (!box) return;
  const KEY_CRATES = 'velt-crates-ok';
  // Velt's own crates: listed as official on the page, never as community packages.
  const OFFICIAL = ['velt', 'velt-kit', 'velt-core', 'velt-ui', 'velt-render', 'velt-text', 'velt-shell', 'velt-update', 'velt-cli'];
  const API = 'https://crates.io/api/v1/crates?per_page=50&sort=recent-updates';
  const list = doc.getElementById('community-list');
  const state = doc.getElementById('community-state');
  const loadBtn = doc.getElementById('community-load');
  const forget = doc.getElementById('community-forget');

  function fetchJson(url) {
    const ctrl = 'AbortController' in window ? new AbortController() : null;
    const timer = ctrl ? window.setTimeout(() => ctrl.abort(), 12000) : 0;
    return fetch(url, { headers: { Accept: 'application/json' }, signal: ctrl ? ctrl.signal : undefined }).then((r) => {
      window.clearTimeout(timer);
      if (!r.ok) throw new Error('HTTP ' + r.status);
      return r.json();
    });
  }
  function el(tag, cls, text) {
    const n = doc.createElement(tag);
    if (cls) n.className = cls;
    if (text !== undefined && text !== null) n.textContent = text;
    return n;
  }
  const dateFmt = new Intl.DateTimeFormat('en-US', { day: 'numeric', month: 'short', year: 'numeric' });
  const numFmt = new Intl.NumberFormat('en-US');
  const COPY_SVG =
    '<svg class="i-copy" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="12" height="12" rx="2.5"/><path d="M5 15V5a2 2 0 0 1 2-2h10"/></svg>' +
    '<svg class="i-check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>';

  function card(c) {
    const short = c.name.replace(/^velt-/, '');
    const li = el('li', 'card');
    const head = el('div', 'row');
    head.style.justifyContent = 'space-between';
    const h = el('h3');
    const a = el('a', 'link', c.name);
    a.href = 'https://crates.io/crates/' + encodeURIComponent(c.name);
    a.rel = 'noopener';
    h.appendChild(a);
    head.appendChild(h);
    head.appendChild(el('span', 'badge', 'Community'));
    li.appendChild(head);
    li.appendChild(el('p', null, c.description ? c.description.trim() : 'No description.'));
    const version = c.max_stable_version || c.newest_version || c.max_version;
    const meta = [version ? 'v' + version : null, numFmt.format(c.downloads || 0) + ' downloads',
      c.updated_at ? 'updated ' + dateFmt.format(new Date(c.updated_at)) : null].filter(Boolean).join(' · ');
    li.appendChild(el('p', 'card__meta', meta));
    const cmd = el('div', 'cmd cmd--plain');
    cmd.appendChild(el('code', null, 'velt add ' + short));
    const btn = el('button', 'copy');
    btn.type = 'button';
    btn.dataset.copy = 'velt add ' + short;
    btn.setAttribute('aria-label', 'Copy velt add ' + short);
    btn.innerHTML = COPY_SVG;
    cmd.appendChild(btn);
    li.appendChild(cmd);
    return li;
  }
  function showState(kind, title, text) {
    state.hidden = false;
    state.innerHTML = '';
    state.appendChild(el('h3', null, title));
    if (text) state.appendChild(el('p', null, text));
    if (kind === 'empty') {
      const a = el('a', 'btn btn--ghost btn--sm', 'How to publish a package');
      a.href = '#publish';
      state.appendChild(a);
    }
    if (kind === 'error') {
      const retry = el('button', 'btn btn--ghost btn--sm', 'Try again');
      retry.type = 'button';
      retry.addEventListener('click', load);
      state.appendChild(retry);
    }
  }
  const isVelt = (c) => typeof c.name === 'string' && c.name.indexOf('velt-') === 0 && OFFICIAL.indexOf(c.name) === -1;
  function load() {
    store(KEY_CRATES, '1');
    if (loadBtn) loadBtn.hidden = true;
    if (forget) forget.hidden = false;
    list.innerHTML = '';
    showState('loading', 'Loading packages from crates.io …');
    Promise.allSettled([fetchJson(API + '&keyword=velt-plugin'), fetchJson(API + '&q=velt-')]).then((res) => {
      if (res[0].status === 'rejected' && res[1].status === 'rejected') {
        showState('error', 'crates.io is not reachable right now.', 'You can also search in the terminal: velt search <term>.');
        return;
      }
      const found = {};
      // (a) Keyword `velt-plugin`: the convention from `velt new … --template plugin`.
      if (res[0].status === 'fulfilled') (res[0].value.crates || []).filter(isVelt).forEach((c) => (found[c.name] = c));
      // (b) Name search is fuzzy on crates.io (it also finds "svelte"), so only `velt-*` crates that name Velt count.
      if (res[1].status === 'fulfilled')
        (res[1].value.crates || [])
          .filter((c) => isVelt(c) && /\bVelt\b/.test(c.description || ''))
          .forEach((c) => (found[c.name] = c));
      const crates = Object.values(found).sort((a, b) => String(b.updated_at).localeCompare(String(a.updated_at)));
      if (!crates.length) {
        showState('empty', 'No community packages yet. Build the first one.',
          'Once a crate named velt-<name> with the keyword velt-plugin is on crates.io, it shows up here.');
        return;
      }
      state.hidden = true;
      crates.forEach((c) => list.appendChild(card(c)));
      say(crates.length + (crates.length === 1 ? ' package loaded' : ' packages loaded'));
    });
  }
  if (loadBtn) loadBtn.addEventListener('click', load);
  if (forget)
    forget.addEventListener('click', () => {
      store(KEY_CRATES, null);
      forget.hidden = true;
      say('The list will no longer load by itself.');
    });
  if (read(KEY_CRATES) === '1') load();
})();
