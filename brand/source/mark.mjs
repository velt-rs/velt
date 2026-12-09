// Die Velt-Marke, exakt konstruiert: ein Velt-Squircle (Superellipsen-Ecken, n = 4) unter konstanter Beschleunigung.
// Jeder Punkt rückt um A·h·t² vor, t = Höhe über der Unterkante in Höhen (ein Rolling Shutter erwischt einen Körper,
// der beschleunigt: unten noch in Ruhe, oben schon voraus, die Seiten werden Parabeln).
// Ergebnis: 8 Segmente, 8 Ankerpunkte. Gerade Kanten bleiben gerade, die senkrechten werden Parabeln (als Kubik exakt),
// jede Ecke ist eine Kubik, an die verschobene Superellipsen-Ecke angepasst, mit festen Endtangenten.
import * as G from './geo.mjs';

const k4 = G.kFor(4);
/** Punkt auf einer Kubik. */
const bz = (p0, p1, p2, p3, t) => { const u = 1 - t; return [0, 1].map((i) => u * u * u * p0[i] + 3 * u * u * t * p1[i] + 3 * u * t * t * p2[i] + t * t * t * p3[i]); };

/**
 * h: Höhe, ratio: Breite/Höhe, R: hinterer Eckradius in Höhen, lead: führende Ecke (oben vorn) als Anteil von R,
 * A: Vorlauf der Oberkante in Höhen, at: [x, y] links unten der unverschobenen Box.
 */
export function velt({ h = 400, ratio = 1.28, R = 0.34, lead = 0.42, A = 0.55, at = [0, 0] } = {}) {
  const w = h * ratio, r = h * R, rl = r * lead, [x0, y0] = at, yb = y0 + h;
  const S = (p) => [p[0] + A * h * Math.pow((yb - p[1]) / h, 2), p[1]]; // die Verschiebung
  const dS = (p, v) => [v[0] - (2 * A * (yb - p[1]) / h) * v[1], v[1]]; // ihre Jacobi-Matrix auf eine Richtung angewandt
  // Ecken der Ausgangsform: [Eckpunkt, Radius, Eintritts-, Austrittsrichtung], im Uhrzeigersinn ab oben links (y nach unten)
  const C = [
    { c: [x0, y0], r, a: [0, -1], b: [1, 0] }, // oben links: von der linken Kante (aufwärts) in die Oberkante
    { c: [x0 + w, y0], r: rl, a: [1, 0], b: [0, 1] }, // oben rechts (führend)
    { c: [x0 + w, y0 + h], r, a: [0, 1], b: [-1, 0] }, // unten rechts
    { c: [x0, y0 + h], r, a: [-1, 0], b: [0, -1] }, // unten links
  ];
  const segs = []; // Eck-Kubiken im verschobenen Raum
  for (const q of C) {
    // unverschobene Eck-Kubik: Start = c − a·r, Ende = c + b·r, Anfasser zum Eckpunkt hin
    const P0 = [q.c[0] - q.a[0] * q.r, q.c[1] - q.a[1] * q.r], P3 = [q.c[0] + q.b[0] * q.r, q.c[1] + q.b[1] * q.r];
    const P1 = [P0[0] + q.a[0] * q.r * k4, P0[1] + q.a[1] * q.r * k4], P2 = [P3[0] - q.b[0] * q.r * k4, P3[1] - q.b[1] * q.r * k4];
    const pts = Array.from({ length: 41 }, (_, i) => S(bz(P0, P1, P2, P3, i / 40)));
    const s0 = S(P0), s3 = S(P3), t0 = dS(P0, q.a), t3 = dS(P3, q.b);
    const n0 = Math.hypot(...t0), n3 = Math.hypot(...t3), u0 = [t0[0] / n0, t0[1] / n0], u3 = [t3[0] / n3, t3[1] / n3];
    // Anfasserlängen anpassen (l0 entlang u0 ab s0, l3 gegen u3 ab s3): Raster, dann Verfeinern
    let best = { e: Infinity };
    const L = Math.hypot(s3[0] - s0[0], s3[1] - s0[1]);
    const err = (l0, l3) => {
      const p1 = [s0[0] + u0[0] * l0, s0[1] + u0[1] * l0], p2 = [s3[0] - u3[0] * l3, s3[1] - u3[1] * l3];
      let e = 0;
      for (const p of pts) { // Abstand Stützpunkt – Kurve (nächster von 60 Kurvenpunkten)
        let m = Infinity;
        for (let j = 0; j <= 60; j++) { const c = bz(s0, p1, p2, s3, j / 60); m = Math.min(m, (c[0] - p[0]) ** 2 + (c[1] - p[1]) ** 2); }
        e = Math.max(e, m);
      }
      return e;
    };
    for (let a = 0.2; a <= 1.2; a += 0.05) for (let b = 0.2; b <= 1.2; b += 0.05) { const e = err(a * L, b * L); if (e < best.e) best = { e, a, b }; }
    for (let step = 0.02; step > 0.002; step /= 2) {
      for (const [da, db] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const a = best.a + da * step, b = best.b + db * step, e = err(a * L, b * L); if (e < best.e) best = { e, a, b }; }
    }
    const l0 = best.a * L, l3 = best.b * L;
    segs.push({ s0, p1: [s0[0] + u0[0] * l0, s0[1] + u0[1] * l0], p2: [s3[0] - u3[0] * l3, s3[1] - u3[1] * l3], s3, err: Math.sqrt(best.e) });
  }
  // Kanten zwischen den Ecken: oben (gerade), vorn (Parabel), unten (gerade), hinten (Parabel)
  const para = (a, b) => { // a, b: verschobene Punkte derselben senkrechten Ausgangslinie; die Parabel als Kubik
    const ta = dS([0, a[1]], [0, 1]); // Tangentenrichtung (dy = +1)
    // Kontrollpunkt der Quadratik: Schnitt der Tangenten; bei einer Parabel liegt er auf halber Höhe
    const dy = b[1] - a[1], cy = a[1] + dy / 2;
    const cx = a[0] + ta[0] * (cy - a[1]);
    const q = [cx, cy];
    return [[a[0] + (2 / 3) * (q[0] - a[0]), a[1] + (2 / 3) * (q[1] - a[1])], [b[0] + (2 / 3) * (q[0] - b[0]), b[1] + (2 / 3) * (q[1] - b[1])]];
  };
  const f = G.f, P = (p) => `${f(p[0])} ${f(p[1])}`;
  const [tl, tr, br, bl] = segs;
  let d = `M${P(tl.s0)}C${P(tl.p1)} ${P(tl.p2)} ${P(tl.s3)}`; // Ecke oben links
  d += `L${P(tr.s0)}C${P(tr.p1)} ${P(tr.p2)} ${P(tr.s3)}`; // Oberkante, führende Ecke
  { const [c1, c2] = para(tr.s3, br.s0); d += `C${P(c1)} ${P(c2)} ${P(br.s0)}`; } // Vorderkante (Parabel)
  d += `C${P(br.p1)} ${P(br.p2)} ${P(br.s3)}L${P(bl.s0)}C${P(bl.p1)} ${P(bl.p2)} ${P(bl.s3)}`; // unten
  { const [c1, c2] = para(bl.s3, tl.s0); d += `C${P(c1)} ${P(c2)} ${P(tl.s0)}`; } // Hinterkante (Parabel)
  return { d: d + 'Z', err: Math.max(...segs.map((s) => s.err)), w: w + A * h, h };
}
