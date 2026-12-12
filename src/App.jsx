import { useCallback, useEffect, useRef, useState } from "react";
import chart from "../charts/mariners-apartment-complex.json";

const HIT_WINDOW = 0.2;
const FALL_TIME = 2.25;
const HOLD_NOTE_THRESHOLD = 0.35;
const BEST_KEY = "ritma:piano-tiles:mariners-apartment-complex";
const LANES = [
  { key: "A", label: "Jalur 1, tombol A" },
  { key: "S", label: "Jalur 2, tombol S" },
  { key: "D", label: "Jalur 3, tombol D" },
  { key: "F", label: "Jalur 4, tombol F" },
];
const KEY_TO_LANE = { a: 0, s: 1, d: 2, f: 3 };

const APP_CSS = `
:root {
  font-family: "DM Sans", "Segoe UI", sans-serif;
  color: #111827;
  background: #f9fafb;
  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  font-optical-sizing: auto;
  --ground: #f9fafb;
  --surface: #ffffff;
  --raised: #f3f4f6;
  --border: #e5e7eb;
  --text: #111827;
  --muted: #5f6672;
  --accent: #b8336a;
  --accent-soft: #fdf2f7;
  --accent-track: #f8dbe8;
  --accent-ink: #6b1d3e;
  --negative: #b4232a;
  --radius-card: 8px;
  --radius-control: 6px;
}

* { box-sizing: border-box; }
.hidden { display: none !important; }
audio { display: none; }

body {
  min-width: 320px;
  min-height: 100svh;
  margin: 0;
  background: var(--ground);
}

button { font: inherit; }
button:focus-visible, [tabindex="0"]:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 3px;
}

::selection { color: var(--accent-ink); background: var(--accent-track); }

.app-shell { min-height: 100svh; }
.topbar {
  height: 68px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  padding: 0 max(28px, calc((100vw - 1120px) / 2));
  border-bottom: 1px solid var(--border);
  background: var(--surface);
}
.brand { display: flex; align-items: center; gap: 11px; color: var(--text); text-decoration: none; }
.brand-mark { display: grid; grid-template-columns: repeat(3, 4px); align-items: end; gap: 3px; height: 20px; }
.brand-mark i { display: block; width: 4px; border-radius: 2px; background: var(--accent); }
.brand-mark i:nth-child(1) { height: 10px; }
.brand-mark i:nth-child(2) { height: 17px; }
.brand-mark i:nth-child(3) { height: 13px; }
.brand-name { font-size: 17px; font-weight: 700; letter-spacing: -0.025em; }
.mode-nav { display: flex; align-items: center; gap: 6px; }
.mode-tab {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  min-height: 38px;
  padding: 0 13px;
  border: 0;
  border-radius: var(--radius-control);
  background: transparent;
  color: var(--muted);
  font-size: 14px;
  font-weight: 600;
}
.mode-tab[aria-current="page"] { color: var(--accent-ink); background: var(--accent-soft); }
.mode-tab:disabled { cursor: not-allowed; opacity: 0.58; }
.soon-label { padding: 3px 6px; border-radius: 4px; background: #f3f4f6; color: #5f6672; font-size: 10px; font-weight: 600; }

.page { width: min(100% - 56px, 1040px); margin: 0 auto; padding: 53px 0 72px; }
.intro { display: flex; align-items: end; justify-content: space-between; gap: 30px; margin-bottom: 34px; }
.intro h1 { margin: 0; font-size: 32px; line-height: 1.1; letter-spacing: -0.035em; font-weight: 600; }
.intro p { max-width: 430px; margin: 9px 0 0; color: var(--muted); font-size: 15px; line-height: 1.55; }
.track-heading { display: flex; align-items: baseline; justify-content: space-between; gap: 16px; margin: 0 0 13px; }
.track-heading h2 { margin: 0; font-size: 18px; font-weight: 600; letter-spacing: -0.02em; }
.track-heading span { color: var(--muted); font-size: 13px; }
.track-row {
  display: grid;
  grid-template-columns: 58px minmax(0, 1fr) auto;
  align-items: center;
  gap: 17px;
  min-height: 96px;
  padding: 16px 18px;
  border: 1px solid var(--border);
  border-radius: var(--radius-card);
  background: var(--surface);
}
.cover-art { display: grid; place-items: center; width: 58px; height: 58px; border-radius: 6px; background: #18191c; color: #fff; }
.cover-art svg { width: 30px; height: 30px; }
.track-info h3 { margin: 0; font-size: 16px; font-weight: 600; letter-spacing: -0.02em; }
.track-info p { margin: 4px 0 0; color: var(--muted); font-size: 13px; }
.track-duration { margin-top: 8px; color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; }
.play-button, .dark-button, .secondary-button {
  min-height: 42px;
  padding: 0 17px;
  border: 0;
  border-radius: var(--radius-control);
  cursor: pointer;
  font-size: 14px;
  font-weight: 600;
  transition: background-color 140ms ease, transform 140ms ease;
}
.play-button { background: var(--accent); color: #fff; }
.play-button:hover:not(:disabled) { background: #9e2858; }
.play-button:active:not(:disabled), .dark-button:active, .secondary-button:active { transform: translateY(1px); }
.play-button:disabled { cursor: wait; opacity: 0.58; }
.loading-note { min-height: 20px; margin: 13px 0 0; color: var(--muted); font-size: 13px; }
.error-note { margin: 13px 0 0; color: var(--negative); font-size: 13px; line-height: 1.5; }
.support-row { display: grid; grid-template-columns: 1fr 1fr; gap: 13px; margin-top: 38px; padding-top: 20px; border-top: 1px solid var(--border); }
.support-item { display: flex; align-items: center; gap: 9px; color: var(--muted); font-size: 13px; }
.support-item strong { color: var(--text); font-weight: 600; }
.key-pair { display: inline-flex; align-items: center; gap: 3px; }
kbd { min-width: 22px; padding: 3px 5px; border: 1px solid #d1d5db; border-radius: 4px; background: var(--surface); color: var(--text); font-family: inherit; font-size: 11px; font-weight: 600; text-align: center; }

.game-page { width: min(100% - 32px, 880px); padding-top: 27px; }
.game-topline { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 18px; }
.text-button { padding: 8px 0; border: 0; background: none; color: var(--muted); cursor: pointer; font-size: 14px; font-weight: 600; }
.text-button:hover { color: var(--text); }
.playing-track { color: var(--muted); font-size: 13px; text-align: right; }
.playing-track strong { display: block; margin-top: 3px; color: var(--text); font-size: 14px; font-weight: 600; }
.score-strip { display: grid; grid-template-columns: repeat(3, 1fr); margin-bottom: 13px; padding: 11px 0; border-top: 1px solid var(--border); border-bottom: 1px solid var(--border); }
.score-cell { padding: 0 18px; border-right: 1px solid var(--border); }
.score-cell:first-child { padding-left: 0; }
.score-cell:last-child { border-right: 0; }
.score-label { display: block; color: var(--muted); font-size: 12px; }
.score-value { display: block; margin-top: 4px; color: var(--text); font-size: 20px; line-height: 1; font-variant-numeric: tabular-nums; font-weight: 600; }
.score-cell:first-child .score-value { color: var(--accent-ink); }
.game-board {
  position: relative;
  width: min(100%, 520px);
  height: min(60vh, 520px);
  min-height: 360px;
  margin: 0 auto;
  overflow: hidden;
  border: 1px solid #303137;
  border-radius: 8px;
  background: #141519;
  touch-action: manipulation;
  user-select: none;
}
.lane-grid { position: absolute; inset: 0; display: grid; grid-template-columns: repeat(4, 1fr); }
.lane { position: relative; display: block; min-width: 0; padding: 0; border: 0; border-right: 1px solid #34353b; background: transparent; color: #fff; cursor: pointer; touch-action: manipulation; }
.lane:last-child { border-right: 0; }
.lane:hover { background: rgba(255,255,255,0.025); }
.lane:active { background: rgba(255,255,255,0.1); }
.hit-zone { position: absolute; right: 4px; bottom: 13%; left: 4px; height: 22%; border-radius: 4px; background: #f3f4f6; transition: background-color 100ms ease, transform 100ms ease; }
.lane:active .hit-zone { background: #f8dbe8; transform: scale(0.97); }
.keycap { position: absolute; bottom: 4.5%; left: 50%; color: #c5c5ca; font-size: 12px; font-weight: 600; transform: translateX(-50%); }
.tile-layer { position: absolute; inset: 0; overflow: hidden; pointer-events: none; }
.tile { position: absolute; width: calc(25% - 10px); border-radius: 4px; background: #b8336a; will-change: top; transition: top 70ms linear, height 70ms linear, background-color 120ms ease; }
.tile-accent { background: #e45791; }
.tile-hold { border-radius: 4px 4px 2px 2px; background: #9d2859; }
.tile-hold.tile-accent { background: #d74782; }
.tile-holding { background: #ffd5e5; }
.tile::after { position: absolute; inset: 0 0 auto; height: 3px; background: rgba(255,255,255,0.32); content: ""; }
.tile-hold::after { inset: auto 0 0; height: 5px; background: rgba(255,255,255,0.72); }
.tile-holding::after { background: #9d2859; }
.board-caption { display: flex; justify-content: space-between; width: min(100%, 520px); margin: 11px auto 0; color: var(--muted); font-size: 12px; }
.tile-legend { display: inline-flex; align-items: center; gap: 6px; }
.accent-dot { width: 7px; height: 7px; border-radius: 50%; background: #e45791; }
.progress-track { height: 3px; margin-top: 8px; overflow: hidden; border-radius: 2px; background: #e5e7eb; }
.progress-fill { height: 100%; background: var(--accent); transition: width 180ms linear; }
.game-hint { margin: 16px 0 0; color: var(--muted); font-size: 13px; text-align: center; }
.game-error { width: min(100%, 520px); margin: 14px auto 0; padding: 10px 12px; border-radius: 6px; background: #ffedea; color: #831c1e; font-size: 13px; }

.result-panel { width: min(100%, 540px); margin: 55px auto 0; text-align: center; }
.result-panel h1 { margin: 0; font-size: 36px; font-weight: 600; letter-spacing: -0.04em; }
.result-panel > p { margin: 8px 0 25px; color: var(--muted); font-size: 14px; }
.result-score { margin: 0 0 22px; color: var(--accent-ink); font-size: 56px; line-height: 1; font-variant-numeric: tabular-nums; font-weight: 600; letter-spacing: -0.05em; }
.result-stats { display: grid; grid-template-columns: repeat(3, 1fr); padding: 15px 0; border-top: 1px solid var(--border); border-bottom: 1px solid var(--border); }
.result-stat { border-right: 1px solid var(--border); }
.result-stat:last-child { border: 0; }
.result-stat strong { display: block; font-size: 18px; font-weight: 600; }
.result-stat span { display: block; margin-top: 4px; color: var(--muted); font-size: 12px; }
.result-actions { display: flex; justify-content: center; gap: 9px; margin-top: 23px; }
.dark-button { background: #111827; color: #fff; }
.dark-button:hover { background: #2b2e36; }
.secondary-button { border: 1px solid var(--border); background: var(--surface); color: var(--text); }
.secondary-button:hover { background: var(--raised); }

.sr-only { position: absolute; width: 1px; height: 1px; padding: 0; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; clip-path: inset(50%); }

@media (max-width: 700px) {
  .topbar { height: 58px; gap: 12px; padding: 0 16px; }
  .brand-name { font-size: 15px; }
  .mode-nav { gap: 1px; }
  .mode-tab { min-height: 35px; gap: 6px; padding: 0 9px; font-size: 12px; }
  .soon-label { font-size: 9px; }
  .page { width: calc(100% - 32px); padding-top: 37px; }
  .intro { display: block; margin-bottom: 27px; }
  .intro h1 { font-size: 32px; }
  .intro p { font-size: 14px; }
  .track-row { grid-template-columns: 48px minmax(0,1fr); gap: 12px; padding: 14px 12px; }
  .cover-art { width: 48px; height: 48px; }
  .track-info h3 { font-size: 14px; }
  .track-row .play-button { grid-column: 1 / -1; width: 100%; }
  .support-row { grid-template-columns: 1fr; gap: 12px; margin-top: 28px; }
  .game-page { width: calc(100% - 24px); padding-top: 15px; }
  .game-topline { margin: 0 5px 13px; }
  .score-strip { margin-bottom: 10px; }
  .score-cell { padding: 0 11px; }
  .score-value { font-size: 18px; }
  .game-board { height: min(64svh, 520px); min-height: 330px; }
  .hit-zone { right: 3px; left: 3px; }
  .board-caption { padding: 0 2px; }
  .result-panel { margin-top: 44px; }
  .result-panel h1 { font-size: 30px; }
  .result-score { font-size: 48px; }
}

@media (max-width: 380px) {
  .topbar { padding: 0 10px; }
  .brand { gap: 7px; }
  .brand-name { font-size: 14px; }
  .mode-tab { padding: 0 6px; font-size: 11px; }
  .page { width: calc(100% - 24px); }
  .game-page { width: calc(100% - 16px); }
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { scroll-behavior: auto !important; transition-duration: 0.01ms !important; }
}
`;

function loadBestScore() {
  try {
    const value = window.localStorage.getItem(BEST_KEY);
    const parsed = value ? Number.parseInt(value, 10) : 0;
    return Number.isFinite(parsed) && parsed > 0 ? parsed : 0;
  } catch {
    return 0;
  }
}

function formatClock(seconds) {
  const value = Math.floor(Math.max(0, seconds));
  const minutes = Math.floor(value / 60);
  const remainder = value % 60;
  return `${minutes}:${String(remainder).padStart(2, "0")}`;
}

export default function App() {
  const audioRef = useRef(null);
  const boardRef = useRef(null);

  const [screen, setScreen] = useState("library");
  const [audioReady, setAudioReady] = useState(false);
  const [audioError, setAudioError] = useState(null);
  const [currentTime, setCurrentTime] = useState(0);
  const [nextNote, setNextNote] = useState(0);
  const [activeHold, setActiveHold] = useState(null);
  const [score, setScore] = useState(0);
  const [bestScore, setBestScore] = useState(loadBestScore);
  const [hits, setHits] = useState(0);
  const [misses, setMisses] = useState(0);
  const [wrongTaps, setWrongTaps] = useState(0);

  // Refs mirror hot game state so the 50ms interval and input handlers never read stale closures.
  const playingRef = useRef(false);
  const currentTimeRef = useRef(0);
  const nextNoteRef = useRef(0);
  const activeHoldRef = useRef(null);
  const heldLaneRef = useRef(null);
  const scoreRef = useRef(0);
  const bestScoreRef = useRef(bestScore);

  const updateBestScore = useCallback((nextValue) => {
    if (nextValue <= bestScoreRef.current) return;
    bestScoreRef.current = nextValue;
    setBestScore(nextValue);
    try {
      window.localStorage.setItem(BEST_KEY, String(nextValue));
    } catch {
      // Ignore storage quota / privacy mode errors.
    }
  }, []);

  const resolveHold = useCallback(
    (completed) => {
      const index = activeHoldRef.current;
      if (index === null) return;
      const note = chart.notes[index];
      activeHoldRef.current = null;
      setActiveHold(null);

      if (completed) {
        setHits((v) => v + 1);
        const points = 100 + Math.round(note.duration * 50);
        const updated = scoreRef.current + points;
        scoreRef.current = updated;
        setScore(updated);
        updateBestScore(updated);
      } else {
        setMisses((v) => v + 1);
        const updated = Math.max(0, scoreRef.current - 50);
        scoreRef.current = updated;
        setScore(updated);
      }
    },
    [updateBestScore],
  );

  const tick = useCallback(() => {
    const audio = audioRef.current;
    if (!audio) return;
    const now = audio.currentTime;
    currentTimeRef.current = now;
    setCurrentTime(now);

    if (!playingRef.current) return;

    if (activeHoldRef.current !== null) {
      const note = chart.notes[activeHoldRef.current];
      if (now >= note.at + note.duration) {
        resolveHold(heldLaneRef.current === note.lane);
      }
    }

    let index = nextNoteRef.current;
    let missed = 0;
    while (index < chart.notes.length && now > chart.notes[index].at + HIT_WINDOW) {
      missed += 1;
      index += 1;
    }
    if (missed > 0) {
      setMisses((v) => v + missed);
      const updated = Math.max(0, scoreRef.current - 50 * missed);
      scoreRef.current = updated;
      setScore(updated);
      nextNoteRef.current = index;
      setNextNote(index);
    }
  }, [resolveHold]);

  useEffect(() => {
    const id = window.setInterval(tick, 50);
    return () => window.clearInterval(id);
  }, [tick]);

  useEffect(() => {
    if (audioRef.current && audioRef.current.readyState >= 3) {
      setAudioReady(true);
    }
  }, []);

  useEffect(() => {
    if (screen === "playing") {
      boardRef.current?.focus();
    }
  }, [screen]);

  const onLaneDown = useCallback(
    (lane) => {
      if (!playingRef.current) return;
      if (heldLaneRef.current === lane) return;

      if (activeHoldRef.current !== null) {
        if (chart.notes[activeHoldRef.current].lane !== lane) {
          resolveHold(false);
        } else {
          return;
        }
      }
      heldLaneRef.current = lane;

      const now = audioRef.current ? audioRef.current.currentTime : currentTimeRef.current;
      const index = nextNoteRef.current;
      const note = chart.notes[index];
      if (note && Math.abs(note.at - now) <= HIT_WINDOW && note.lane === lane) {
        nextNoteRef.current = index + 1;
        setNextNote(index + 1);
        if (note.duration >= HOLD_NOTE_THRESHOLD) {
          activeHoldRef.current = index;
          setActiveHold(index);
        } else {
          setHits((v) => v + 1);
          const updated = scoreRef.current + 100;
          scoreRef.current = updated;
          setScore(updated);
          updateBestScore(updated);
        }
      } else {
        setWrongTaps((v) => v + 1);
        const updated = Math.max(0, scoreRef.current - 25);
        scoreRef.current = updated;
        setScore(updated);
      }
    },
    [resolveHold, updateBestScore],
  );

  const onLaneUp = useCallback(
    (lane) => {
      if (heldLaneRef.current === lane) {
        heldLaneRef.current = null;
      }

      if (activeHoldRef.current !== null) {
        const note = chart.notes[activeHoldRef.current];
        if (note.lane === lane) {
          const now = audioRef.current ? audioRef.current.currentTime : currentTimeRef.current;
          resolveHold(now >= note.at + note.duration);
        }
      }
    },
    [resolveHold],
  );

  const startGame = () => {
    const audio = audioRef.current;
    if (!audio) {
      setAudioError("Pemutar lagu belum siap. Muat ulang halaman untuk mencoba lagi.");
      return;
    }

    audio.currentTime = 0;
    currentTimeRef.current = 0;
    nextNoteRef.current = 0;
    activeHoldRef.current = null;
    heldLaneRef.current = null;
    scoreRef.current = 0;

    setCurrentTime(0);
    setNextNote(0);
    setActiveHold(null);
    setScore(0);
    setHits(0);
    setMisses(0);
    setWrongTaps(0);
    setAudioError(null);

    try {
      const playback = audio.play();
      playingRef.current = true;
      setScreen("playing");
      if (playback && typeof playback.catch === "function") {
        playback.catch(() => {
          playingRef.current = false;
          setScreen("library");
          setAudioError("Browser tidak dapat memutar file MP3 ini. Coba buka dengan browser terbaru.");
        });
      }
    } catch {
      playingRef.current = false;
      setAudioError("Browser tidak dapat memutar file MP3 ini. Coba buka dengan browser terbaru.");
    }
  };

  const returnToLibrary = () => {
    if (audioRef.current) {
      audioRef.current.pause();
      audioRef.current.currentTime = 0;
    }
    playingRef.current = false;
    currentTimeRef.current = 0;
    setScreen("library");
    setCurrentTime(0);
  };

  const playAgain = () => {
    if (audioRef.current) {
      audioRef.current.pause();
    }
    setScreen("library");
    setAudioError(null);
  };

  const onAudioEnded = () => {
    playingRef.current = false;
    setScreen("results");
    updateBestScore(scoreRef.current);
  };

  const onAudioError = () => {
    playingRef.current = false;
    setAudioReady(false);
    setScreen("library");
    setAudioError("Lagu gagal dimuat. Pastikan file MP3 ada di folder music, lalu muat ulang halaman.");
  };

  const onKeyboardDown = (event) => {
    const lane = KEY_TO_LANE[event.key.toLowerCase()];
    if (lane !== undefined) {
      event.preventDefault();
      onLaneDown(lane);
    }
  };

  const onKeyboardUp = (event) => {
    const lane = KEY_TO_LANE[event.key.toLowerCase()];
    if (lane !== undefined) {
      event.preventDefault();
      onLaneUp(lane);
    }
  };

  const durationLabel = formatClock(chart.duration);
  const progress = Math.min(100, Math.max(0, (currentTime / chart.duration) * 100));
  const totalAttempts = hits + misses + wrongTaps;
  const accuracy = totalAttempts === 0 ? 0 : (hits / totalAttempts) * 100;

  const firstTile = activeHold !== null ? Math.max(0, nextNote - 1) : nextNote;
  const lastTile = Math.min(firstTile + 10, chart.notes.length);
  const visibleIndices = [];
  for (let i = firstTile; i < lastTile; i += 1) {
    visibleIndices.push(i);
  }

  const audioSrc = chart.source.startsWith("/") ? chart.source : `/${chart.source}`;

  return (
    <>
      <style>{APP_CSS}</style>
      <div className="app-shell">
        <header className="topbar">
          <a
            className="brand"
            href="#home"
            aria-label="Ritma — beranda"
            onClick={(event) => {
              event.preventDefault();
              returnToLibrary();
            }}
          >
            <span className="brand-mark" aria-hidden="true">
              <i></i>
              <i></i>
              <i></i>
            </span>
            <span className="brand-name">Ritma</span>
          </a>
          <nav className="mode-nav" aria-label="Mode permainan">
            <button className="mode-tab" aria-current="page" onClick={returnToLibrary}>
              Piano Tiles
            </button>
            <button className="mode-tab" disabled aria-label="Guitar Hero, segera hadir">
              Guitar Hero <span className="soon-label">Segera</span>
            </button>
          </nav>
        </header>

        <audio
          ref={audioRef}
          src={audioSrc}
          preload="metadata"
          onCanPlay={() => setAudioReady(true)}
          onTimeUpdate={tick}
          onEnded={onAudioEnded}
          onError={onAudioError}
        />

        <main id="home">
          <section className={`page${screen !== "library" ? " hidden" : ""}`}>
            <div className="intro">
              <div>
                <h1>Piano Tiles</h1>
                <p>Ikuti irama. Tekan tile saat tiba di garis.</p>
              </div>
            </div>

            <div className="track-heading">
              <h2>Pilih lagu</h2>
              <span>1 lagu tersedia</span>
            </div>
            <article className="track-row">
              <div className="cover-art" aria-hidden="true">
                <svg viewBox="0 0 32 32" fill="none">
                  <path
                    d="M8 23V9l16-3v14"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                  <circle cx="5.5" cy="23.5" r="3.5" fill="currentColor" />
                  <circle cx="21.5" cy="20.5" r="3.5" fill="currentColor" />
                </svg>
              </div>
              <div className="track-info">
                <h3>{chart.title}</h3>
                <p>{chart.artist}</p>
                <div className="track-duration">{durationLabel} · Piano Tiles</div>
              </div>
              <button className="play-button" disabled={!audioReady} onClick={startGame}>
                {audioReady ? "Mulai bermain" : "Memuat lagu…"}
              </button>
            </article>
            <p className={`loading-note${audioReady || audioError ? " hidden" : ""}`}>
              Audio sedang disiapkan dari folder music.
            </p>
            <p className={`error-note${!audioError ? " hidden" : ""}`}>{audioError ?? ""}</p>

            <div className="support-row">
              <div className="support-item">
                <strong>Laptop</strong>
                <span className="key-pair">
                  <kbd>A</kbd>
                  <kbd>S</kbd>
                  <kbd>D</kbd>
                  <kbd>F</kbd>
                </span>
              </div>
              <div className="support-item">
                <strong>HP</strong>
                <span>Sentuh salah satu dari empat jalur</span>
              </div>
            </div>
          </section>

          <section className={`page game-page${screen !== "playing" ? " hidden" : ""}`}>
            <div className="game-topline">
              <button className="text-button" onClick={returnToLibrary}>
                ← Kembali
              </button>
              <div className="playing-track">
                Sedang diputar
                <strong>{chart.title}</strong>
              </div>
            </div>
            <div className="score-strip">
              <div className="score-cell">
                <span className="score-label">Skor</span>
                <span className="score-value">{score}</span>
              </div>
              <div className="score-cell">
                <span className="score-label">Terbaik</span>
                <span className="score-value">{bestScore}</span>
              </div>
              <div className="score-cell">
                <span className="score-label">Waktu</span>
                <span className="score-value">{formatClock(currentTime)}</span>
              </div>
            </div>
            <div
              className="game-board"
              ref={boardRef}
              tabIndex={0}
              aria-label="Papan Piano Tiles. Tekan tombol A, S, D, F atau sentuh jalurnya."
              onKeyDown={onKeyboardDown}
              onKeyUp={onKeyboardUp}
            >
              <div className="lane-grid">
                {LANES.map((laneInfo, laneIndex) => (
                  <button
                    key={laneInfo.key}
                    className="lane"
                    type="button"
                    aria-label={laneInfo.label}
                    onPointerDown={() => onLaneDown(laneIndex)}
                    onPointerUp={() => onLaneUp(laneIndex)}
                    onPointerCancel={() => onLaneUp(laneIndex)}
                    onPointerLeave={() => onLaneUp(laneIndex)}
                  >
                    <span className="hit-zone"></span>
                    <span className="keycap">{laneInfo.key}</span>
                  </button>
                ))}
              </div>
              <div className="tile-layer" aria-hidden="true">
                {visibleIndices.map((index) => {
                  const note = chart.notes[index];
                  const end = note.at + Math.max(note.duration, HIT_WINDOW);
                  const isHidden = currentTime < note.at - FALL_TIME || currentTime > end + HIT_WINDOW;
                  const elapsed = currentTime - (note.at - FALL_TIME);
                  const head = -20 + (elapsed / FALL_TIME) * 85;
                  const isHold = note.duration >= HOLD_NOTE_THRESHOLD;
                  const height = isHold ? Math.max((note.duration / FALL_TIME) * 85, 19) : 19;
                  const top = isHold ? head - height : head;
                  const left = note.lane * 25;

                  const className = [
                    "tile",
                    note.emphasis > 0 ? "tile-accent" : "",
                    isHold ? "tile-hold" : "",
                    activeHold === index ? "tile-holding" : "",
                    isHidden ? "hidden" : "",
                  ]
                    .filter(Boolean)
                    .join(" ");

                  return (
                    <div
                      key={index}
                      className={className}
                      style={{
                        left: `calc(${left}% + 5px)`,
                        top: `${top}%`,
                        height: `${height}%`,
                      }}
                    ></div>
                  );
                })}
              </div>
            </div>
            <div className="board-caption">
              <span className="tile-legend">
                <i className="accent-dot" aria-hidden="true"></i>Aksen musik · tahan tile panjang
              </span>
              <span>Terlewat −50 · salah −25</span>
            </div>
            <div
              className="progress-track"
              role="progressbar"
              aria-label="Progres lagu"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={Math.round(progress)}
            >
              <div className="progress-fill" style={{ width: `${progress}%` }}></div>
            </div>
            <p className="game-hint">
              {activeHold !== null
                ? "Tahan tombol atau sentuhan sampai tile panjang selesai."
                : "Tekan saat tile menyentuh bidang terang. Gunakan A · S · D · F atau sentuh jalurnya."}
            </p>
            <p className={`game-error${!audioError ? " hidden" : ""}`}>{audioError ?? ""}</p>
          </section>

          <section className={`page${screen !== "results" ? " hidden" : ""}`}>
            <div className="result-panel">
              <h1>Lagu selesai</h1>
              <p>
                {chart.title} · {chart.artist}
              </p>
              <div className="result-score">{score}</div>
              <div className="result-stats">
                <div className="result-stat">
                  <strong>{hits}</strong>
                  <span>Tile kena</span>
                </div>
                <div className="result-stat">
                  <strong>{misses}</strong>
                  <span>Terlewat</span>
                </div>
                <div className="result-stat">
                  <strong>{accuracy.toFixed(0)}%</strong>
                  <span>Akurasi</span>
                </div>
              </div>
              <div className="result-actions">
                <button className="dark-button" onClick={playAgain}>
                  Main lagi
                </button>
                <button className="secondary-button" onClick={returnToLibrary}>
                  Pilih lagu
                </button>
              </div>
            </div>
          </section>
        </main>
      </div>
    </>
  );
}
