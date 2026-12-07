/* Procedural audio: the game ships no sample files, so every sound is made here
   from noise and oscillators with the Web Audio API. WAVs would outweigh the
   wasm bundle and break the "no binary assets" rule; the game seed makes the
   noise beds deterministic. */

const A = { ctx: null, out: null, wet: null, noise: null, rand: null, bed: null, vol: 0.7 };

// xorshift32. The Rust seed is u64; truncation is plenty for noise.
function makeRand(seed) {
  let s = (Number(seed) >>> 0) || 0x9e3779b9;
  return () => {
    s ^= s << 13; s >>>= 0;
    s ^= s >>> 17; s ^= s << 5; s >>>= 0;
    return s / 4294967296;
  };
}
A.rand = makeRand(1);

const gain = (v, d) => { const g = A.ctx.createGain(); g.gain.value = v; if (d) g.connect(d); return g; };
const osc = (t, f, d) => { const o = A.ctx.createOscillator(); o.type = t; o.frequency.value = f; o.connect(d); return o; };
const filt = (t, f, q, d) => { const b = A.ctx.createBiquadFilter(); b.type = t; b.frequency.value = f; b.Q.value = q; b.connect(d); return b; };
const noise = (d) => { const s = A.ctx.createBufferSource(); s.buffer = A.noise; s.loop = true; s.connect(d); return s; };

// Fast attack, exponential tail; starts near zero so nothing clicks.
function hit(g, t, peak, atk, dec) {
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(peak, t + atk);
  g.gain.exponentialRampToValueAtTime(0.0001, t + atk + dec);
}

function ensure() {
  try {
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return false;
    if (!A.ctx) {
      A.ctx = new AC();
      A.out = gain(A.vol, A.ctx.destination);
      // Small room of decayed noise so dry hits still sit in a space.
      const sr = A.ctx.sampleRate, len = Math.floor(sr * 1.6), ir = A.ctx.createBuffer(2, len, sr);
      for (let c = 0; c < 2; c++) {
        const d = ir.getChannelData(c);
        for (let i = 0; i < len; i++) d[i] = (A.rand() * 2 - 1) * Math.pow(1 - i / len, 3);
      }
      const conv = A.ctx.createConvolver(); conv.buffer = ir;
      A.wet = gain(0.16, A.out); A.wet.connect(conv); conv.connect(A.out);
      A.noise = A.ctx.createBuffer(1, Math.floor(sr * 2), sr); const nd = A.noise.getChannelData(0);
      for (let i = 0; i < nd.length; i++) nd[i] = A.rand() * 2 - 1;
    }
    if (A.ctx.state === "suspended") A.ctx.resume();
    return true;
  } catch (e) { return false; }
}

/* ---------- one-shots ---------- */
function cue(name) {
  if (!ensure()) return;
  const t = A.ctx.currentTime;
  try {
    switch (name) {
      case "step": {
        const g = gain(0.0001, A.out), s = noise(filt("bandpass", 760 + A.rand() * 380, 1.1, g));
        hit(g, t, 0.22, 0.004, 0.11); s.start(t); s.stop(t + 0.15); break;
      }
      case "knock": {
        for (let i = 0; i < 3; i++) {
          const tt = t + i * 0.17, g = gain(0.0001, A.out), o = osc("sine", 120, g);
          o.frequency.setValueAtTime(120, tt); o.frequency.exponentialRampToValueAtTime(52, tt + 0.1);
          hit(g, tt, 0.32, 0.004, 0.13); o.start(tt); o.stop(tt + 0.2);
        }
        break;
      }
      case "whisper": {
        const g = gain(0.0001, A.out), f = filt("bandpass", 900, 6, g), depth = gain(340);
        depth.connect(f.frequency);
        const lfo = osc("sine", 3.7, depth), s = noise(f);
        hit(g, t, 0.16, 0.18, 0.9); lfo.start(t); s.start(t); lfo.stop(t + 1.1); s.stop(t + 1.1); break;
      }
      case "pickup": {
        [660, 990].forEach((fq, i) => {
          const tt = t + i * 0.14, g = gain(0.0001, A.out), o = osc("sine", fq, g);
          hit(g, tt, 0.14, 0.01, 0.22); o.start(tt); o.stop(tt + 0.3);
        });
        break;
      }
      case "rift": {
        const g = gain(0.0001, A.out), f = filt("lowpass", 1400, 0.8, g);
        [-14, 14].forEach((d) => {
          const o = osc("sawtooth", 120, f);
          o.detune.value = d;
          o.frequency.setValueAtTime(120, t); o.frequency.exponentialRampToValueAtTime(900, t + 1.1);
          o.start(t); o.stop(t + 1.2);
        });
        hit(g, t, 0.12, 0.3, 0.85); break;
      }
      case "stinger": { // dissonant low cluster, two-second swell
        [55, 58.3, 82.4].forEach((fq, i) => {
          const g = gain(0.0001, A.out), o = osc("sine", fq, g);
          g.gain.setValueAtTime(0.0001, t); g.gain.linearRampToValueAtTime(0.26 - i * 0.06, t + 0.08);
          g.gain.exponentialRampToValueAtTime(0.0001, t + 2); o.start(t); o.stop(t + 2.1);
        });
        break;
      }
      case "door": {
        const g = gain(0.0001, A.out), f = filt("lowpass", 1100, 1.4, g), o = osc("sawtooth", 220, f);
        o.frequency.setValueAtTime(220, t); o.frequency.exponentialRampToValueAtTime(90, t + 1.1);
        const vib = gain(9), lfo = osc("sine", 7.3, vib), s = noise(f);
        vib.connect(o.frequency);
        hit(g, t, 0.13, 0.06, 1.05); o.start(t); lfo.start(t); s.start(t);
        o.stop(t + 1.15); lfo.stop(t + 1.15); s.stop(t + 1.15); break;
      }
      case "heart": {
        [0, 0.28].forEach((d, i) => {
          const g = gain(0.0001, A.out), o = osc("sine", 55, g);
          hit(g, t + d, i ? 0.2 : 0.3, 0.01, 0.18); o.start(t + d); o.stop(t + d + 0.25);
        });
        break;
      }
      case "earth": {
        const g = gain(0.0001, A.out), f = filt("lowpass", 120, 4, g), s = noise(f);
        const trem = gain(0.5), lfo = osc("sine", 7.5, trem);
        trem.connect(g.gain);
        hit(g, t, 0.3, 0.08, 0.75); s.start(t); lfo.start(t); s.stop(t + 0.9); lfo.stop(t + 0.9); break;
      }
      case "bell": {
        [1, 2.01, 3.03, 4.2].forEach((mult, i) => {
          const g = gain(0.0001, A.out), o = osc("sine", 523 * mult, g);
          hit(g, t, 0.12 / (i + 1), 0.005, 1.8 / (i * 0.5 + 1)); o.start(t); o.stop(t + 2);
        });
        break;
      }
    }
  } catch (e) { /* a failed node must not break the game */ }
}

/* ---------- continuous beds ---------- */

function stopBed() {
  const b = A.bed;
  A.bed = null;
  if (!b) return;
  b.alive = false;
  b.timers.forEach(clearTimeout);
  const t = A.ctx.currentTime;
  b.gain.gain.cancelScheduledValues(t);
  b.gain.gain.setTargetAtTime(0, t, 0.6); // ~2s fade
  b.nodes.forEach((x) => { try { x.stop(t + 2.2); } catch (e) {} });
}

function ambience(name) {
  if (!ensure()) return;
  if (A.bed && A.bed.name === name) return;
  stopBed();
  try {
    const b = { name, gain: gain(0.0001, A.out), nodes: [], timers: [], alive: true, rnd: A.rand };
    A.bed = b;
    b.gain.gain.setTargetAtTime(1, A.ctx.currentTime, 0.8); // ~2s fade in
    const wind = (lp, lvl) => { const s = noise(filt("lowpass", lp, 0.7, gain(lvl, b.gain))); s.start(); b.nodes.push(s); };
    const drone = (f, lvl) => {
      const g = gain(lvl, b.gain), am = gain(lvl * 0.35), o = osc("sine", f, g), l = osc("sine", 0.06 + b.rnd() * 0.08, am);
      am.connect(g.gain); o.start(); l.start(); b.nodes.push(o, l);
    };
    const chirp = (det, lvl) => {
      const t = A.ctx.currentTime, g = gain(0.0001, b.gain), o = osc("sine", 2400, g);
      o.detune.value = det;
      o.frequency.setValueAtTime(2200 * (0.9 + b.rnd() * 0.3), t);
      o.frequency.exponentialRampToValueAtTime(3200, t + 0.07);
      hit(g, t, lvl, 0.01, 0.09); o.start(t); o.stop(t + 0.15);
    };
    const creak = () => {
      const t = A.ctx.currentTime, g = gain(0.0001, b.gain), o = osc("sawtooth", 190, filt("lowpass", 700, 1.2, g));
      o.frequency.setValueAtTime(190, t); o.frequency.exponentialRampToValueAtTime(85, t + 0.8);
      hit(g, t, 0.08, 0.05, 0.75); o.start(t); o.stop(t + 0.9);
    };
    const beat = () => [0, 0.28].forEach((d) => {
      const tt = A.ctx.currentTime + d, g = gain(0.0001, b.gain), o = osc("sine", 55, g);
      hit(g, tt, 0.07, 0.01, 0.16); o.start(tt); o.stop(tt + 0.2);
    });
    // Timers live on the bed and are cleared on switch: no interval leaks.
    const every = (ms, fn) => {
      const tick = () => {
        if (!b.alive) return;
        fn();
        b.timers.push(setTimeout(tick, ms * (0.7 + b.rnd() * 0.6)));
      };
      b.timers.push(setTimeout(tick, ms * (0.3 + b.rnd() * 0.7)));
    };
    switch (name) {
      case "happy": wind(700, 0.05); every(4200, () => chirp(0, 0.09)); break;
      case "distorted": wind(600, 0.05); every(2400, () => chirp(35, 0.05)); break;
      case "corrupted": drone(55, 0.06); drone(82.4, 0.02); every(5200, creak); break;
      case "forgotten": wind(260, 0.012); every(1700, beat); break;
      case "ending": drone(174.6, 0.035); drone(220, 0.03); drone(261.6, 0.022); wind(500, 0.015); break;
      default: drone(110, 0.05); drone(164.8, 0.025); wind(420, 0.03); // title
    }
  } catch (e) { /* stay silent */ }
}

function setVolume(v) {
  A.vol = Math.min(1, Math.max(0, Number(v) || 0));
  if (A.out) try { A.out.gain.setTargetAtTime(A.vol, A.ctx.currentTime, 0.05); } catch (e) {}
}

function start(seed) {
  try {
    A.rand = makeRand(seed);
    if (!ensure()) return;
    ambience("title");
  } catch (e) {}
}

const harvestAudio = { start, cue, ambience, setVolume };
if (typeof window !== "undefined") {
  window.harvestAudio = harvestAudio;
  const unlock = () => { if (A.ctx && A.ctx.state !== "running") A.ctx.resume().catch(() => {}); };
  ["pointerdown", "keydown", "visibilitychange"].forEach((e) =>
    window.addEventListener(e, unlock, { passive: true }),
  );
}
export { start, cue, ambience, setVolume };
export default harvestAudio;
