use std::{rc::Rc, sync::Arc};

use leptos::{html, prelude::*};
use serde::Deserialize;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::KeyboardEvent;

const CHART_JSON: &str = include_str!("../charts/mariners-apartment-complex.json");
const HIT_WINDOW: f64 = 0.20;
const FALL_TIME: f64 = 2.25;
const HOLD_NOTE_THRESHOLD: f64 = 0.35;
const BEST_KEY: &str = "ritma:piano-tiles:mariners-apartment-complex";

const APP_CSS: &str = r#"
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
"#;

#[derive(Deserialize)]
struct BestResponse {
    best: u32,
}

#[derive(Clone, Debug, Deserialize)]
struct Chart {
    title: String,
    artist: String,
    source: String,
    duration: f64,
    notes: Vec<Note>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
struct Note {
    at: f64,
    lane: usize,
    duration: f64,
    emphasis: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Library,
    Playing,
    Results,
}

struct IntervalTask {
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Drop for IntervalTask {
    fn drop(&mut self) {
        if let Some(window) = web_sys::window() {
            window.clear_interval_with_handle(self.handle);
        }
    }
}

#[component]
fn App() -> impl IntoView {
    let chart_data = RwSignal::new(Arc::new(
        serde_json::from_str::<Chart>(CHART_JSON).expect("chart lagu harus valid"),
    ));
    let audio_ref = NodeRef::<html::Audio>::new();
    let board_ref = NodeRef::<html::Div>::new();

    let (screen, set_screen) = signal(Screen::Library);
    let (audio_ready, set_audio_ready) = signal(false);
    let (audio_error, set_audio_error) = signal(None::<String>);
    let (playing, set_playing) = signal(false);
    let (current_time, set_current_time) = signal(0.0_f64);
    let (next_note, set_next_note) = signal(0_usize);
    let (active_hold, set_active_hold) = signal(None::<usize>);
    let (held_lane, set_held_lane) = signal(None::<usize>);
    let (score, set_score) = signal(0_u32);
    let (best_score, set_best_score) = signal(load_best_score());
    let (hits, set_hits) = signal(0_u32);
    let (misses, set_misses) = signal(0_u32);
    let (wrong_taps, set_wrong_taps) = signal(0_u32);

    wasm_bindgen_futures::spawn_local(async move {
        if let Some(body) = fetch_text("/api/chart").await {
            if let Ok(remote_chart) = serde_json::from_str::<Chart>(&body) {
                if !playing.get_untracked() {
                    chart_data.set(Arc::new(remote_chart));
                }
            }
        }
        if let Some(body) = fetch_text("/api/best").await {
            if let Ok(remote_best) = serde_json::from_str::<BestResponse>(&body) {
                if remote_best.best > best_score.get_untracked() {
                    set_best_score.set(remote_best.best);
                }
            }
        }
    });

    let focus_board_ref = board_ref;
    Effect::new(move |_| {
        if screen.get() == Screen::Playing {
            if let Some(board) = focus_board_ref.get() {
                let _ = board.focus();
            }
        }
    });

    let resolve_hold = Rc::new(move |completed: bool| {
        let Some(index) = active_hold.get_untracked() else {
            return;
        };
        let note = chart_data.get_untracked().notes[index];
        set_active_hold.set(None);

        if completed {
            set_hits.update(|value| *value += 1);
            let points = 100_u32.saturating_add((note.duration * 50.0).round() as u32);
            set_score.update(|value| *value = value.saturating_add(points));
            let updated = score.get_untracked().saturating_add(points);
            update_best_score(updated, best_score, set_best_score);
        } else {
            set_misses.update(|value| *value += 1);
            set_score.update(|value| *value = value.saturating_sub(50));
        }
    });

    let tick = Rc::new({
        let resolve_hold = Rc::clone(&resolve_hold);
        move || {
            let Some(audio) = audio_ref.get() else { return };
            let now = audio.current_time();
            set_current_time.set(now);

            if !playing.get_untracked() {
                return;
            }

            let chart = chart_data.get_untracked();
            if let Some(index) = active_hold.get_untracked() {
                let note = chart.notes[index];
                if now >= note.at + note.duration {
                    resolve_hold(held_lane.get_untracked() == Some(note.lane));
                }
            }

            let mut index = next_note.get_untracked();
            let mut missed = 0_u32;
            while let Some(note) = chart.notes.get(index) {
                if now <= note.at + HIT_WINDOW {
                    break;
                }
                missed += 1;
                index += 1;
            }
            if missed > 0 {
                set_misses.update(|value| *value += missed);
                set_score.update(|value| {
                    *value = value.saturating_sub(50_u32.saturating_mul(missed));
                });
                set_next_note.set(index);
            }
        }
    });

    let interval_tick = Rc::clone(&tick);
    let callback = Closure::<dyn FnMut()>::new(move || interval_tick());
    if let Some(window) = web_sys::window() {
        if let Ok(handle) = window.set_interval_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            50,
        ) {
            let _interval = StoredValue::new_local(IntervalTask {
                handle,
                _callback: callback,
            });
        }
    }

    let on_lane_down = Rc::new({
        let resolve_hold = Rc::clone(&resolve_hold);
        move |lane: usize| {
            if !playing.get_untracked() {
                return;
            }

            if held_lane.get_untracked() == Some(lane) {
                return;
            }

            let chart = chart_data.get_untracked();
            if let Some(index) = active_hold.get_untracked() {
                if chart.notes[index].lane != lane {
                    resolve_hold(false);
                } else {
                    return;
                }
            }
            set_held_lane.set(Some(lane));

            let now = audio_ref
                .get()
                .map(|audio| audio.current_time())
                .unwrap_or_else(|| current_time.get_untracked());
            let index = next_note.get_untracked();
            if let Some(note) = chart.notes.get(index) {
                if (note.at - now).abs() <= HIT_WINDOW && note.lane == lane {
                    set_next_note.set(index + 1);
                    if note.duration >= HOLD_NOTE_THRESHOLD {
                        set_active_hold.set(Some(index));
                    } else {
                        set_hits.update(|value| *value += 1);
                        set_score.update(|value| *value = value.saturating_add(100));
                        let updated = score.get_untracked().saturating_add(100);
                        update_best_score(updated, best_score, set_best_score);
                    }
                } else {
                    set_wrong_taps.update(|value| *value += 1);
                    set_score.update(|value| *value = value.saturating_sub(25));
                }
            } else {
                set_wrong_taps.update(|value| *value += 1);
                set_score.update(|value| *value = value.saturating_sub(25));
            }
        }
    });

    let on_lane_up = Rc::new({
        let resolve_hold = Rc::clone(&resolve_hold);
        move |lane: usize| {
            if held_lane.get_untracked() == Some(lane) {
                set_held_lane.set(None);
            }

            let chart = chart_data.get_untracked();
            if let Some(index) = active_hold.get_untracked() {
                if chart.notes[index].lane == lane {
                    let now = audio_ref
                        .get()
                        .map(|audio| audio.current_time())
                        .unwrap_or_else(|| current_time.get_untracked());
                    resolve_hold(now >= chart.notes[index].at + chart.notes[index].duration);
                }
            }
        }
    });

    let down_for_keyboard = Rc::clone(&on_lane_down);
    let up_for_keyboard = Rc::clone(&on_lane_up);
    let down_0 = Rc::clone(&on_lane_down);
    let down_1 = Rc::clone(&on_lane_down);
    let down_2 = Rc::clone(&on_lane_down);
    let down_3 = Rc::clone(&on_lane_down);
    let up_0 = Rc::clone(&on_lane_up);
    let up_1 = Rc::clone(&on_lane_up);
    let up_2 = Rc::clone(&on_lane_up);
    let up_3 = Rc::clone(&on_lane_up);
    let cancel_0 = Rc::clone(&on_lane_up);
    let cancel_1 = Rc::clone(&on_lane_up);
    let cancel_2 = Rc::clone(&on_lane_up);
    let cancel_3 = Rc::clone(&on_lane_up);
    let leave_0 = Rc::clone(&on_lane_up);
    let leave_1 = Rc::clone(&on_lane_up);
    let leave_2 = Rc::clone(&on_lane_up);
    let leave_3 = Rc::clone(&on_lane_up);

    let start_game = move |_| {
        let Some(audio) = audio_ref.get() else {
            set_audio_error.set(Some(
                "Pemutar lagu belum siap. Muat ulang halaman untuk mencoba lagi.".into(),
            ));
            return;
        };

        audio.set_current_time(0.0);
        set_current_time.set(0.0);
        set_next_note.set(0);
        set_active_hold.set(None);
        set_held_lane.set(None);
        set_score.set(0);
        set_hits.set(0);
        set_misses.set(0);
        set_wrong_taps.set(0);
        set_audio_error.set(None);

        match audio.play() {
            Ok(playback) => {
                set_playing.set(true);
                set_screen.set(Screen::Playing);
                wasm_bindgen_futures::spawn_local(async move {
                    if wasm_bindgen_futures::JsFuture::from(playback)
                        .await
                        .is_err()
                    {
                        set_playing.set(false);
                        set_screen.set(Screen::Library);
                        set_audio_error.set(Some(
                            "Browser tidak dapat memutar file MP3 ini. Coba buka dengan browser terbaru."
                                .into(),
                        ));
                    }
                });
            }
            Err(_) => {
                set_audio_error.set(Some(
                    "Browser tidak dapat memutar file MP3 ini. Coba buka dengan browser terbaru."
                        .into(),
                ));
            }
        }
    };

    let tick_for_audio_event = Rc::clone(&tick);

    let on_audio_ended = move |_| {
        set_playing.set(false);
        set_screen.set(Screen::Results);
        update_best_score(score.get_untracked(), best_score, set_best_score);
    };

    let on_audio_error = move |_| {
        set_playing.set(false);
        set_audio_ready.set(false);
        set_screen.set(Screen::Library);
        set_audio_error.set(Some(
            "Lagu gagal dimuat. Pastikan file MP3 ada di folder music, lalu muat ulang halaman."
                .into(),
        ));
    };

    let on_keyboard_down = move |event: KeyboardEvent| {
        let key = event.key().to_ascii_lowercase();
        let lane = match key.as_str() {
            "a" => Some(0),
            "s" => Some(1),
            "d" => Some(2),
            "f" => Some(3),
            _ => None,
        };
        if let Some(lane) = lane {
            event.prevent_default();
            down_for_keyboard(lane);
        }
    };

    let on_keyboard_up = move |event: KeyboardEvent| {
        let key = event.key().to_ascii_lowercase();
        let lane = match key.as_str() {
            "a" => Some(0),
            "s" => Some(1),
            "d" => Some(2),
            "f" => Some(3),
            _ => None,
        };
        if let Some(lane) = lane {
            event.prevent_default();
            up_for_keyboard(lane);
        }
    };

    let return_to_library = Rc::new(move || {
        if let Some(audio) = audio_ref.get() {
            let _ = audio.pause();
            audio.set_current_time(0.0);
        }
        set_playing.set(false);
        set_screen.set(Screen::Library);
        set_current_time.set(0.0);
    });
    let return_from_header = Rc::clone(&return_to_library);
    let return_from_brand = Rc::clone(&return_to_library);
    let return_from_game = Rc::clone(&return_to_library);
    let return_from_results = Rc::clone(&return_to_library);

    let note_is_hidden = move |index: usize| {
        move || {
            let note = chart_data.with(|chart| chart.notes[index]);
            let now = current_time.get();
            let end = note.at + note.duration.max(HIT_WINDOW);
            now < note.at - FALL_TIME || now > end + HIT_WINDOW
        }
    };
    let note_position = move |index: usize| {
        move || {
            let note = chart_data.with(|chart| chart.notes[index]);
            let elapsed = current_time.get() - (note.at - FALL_TIME);
            let head = -20.0 + (elapsed / FALL_TIME * 85.0);
            let height = if note.duration >= HOLD_NOTE_THRESHOLD {
                (note.duration / FALL_TIME * 85.0).max(19.0)
            } else {
                19.0
            };
            let top = if note.duration >= HOLD_NOTE_THRESHOLD {
                head - height
            } else {
                head
            };
            let left = note.lane * 25;
            format!("left: calc({left}% + 5px); top: {top}%; height: {height}%;")
        }
    };

    let play_again = move |_| {
        if let Some(audio) = audio_ref.get() {
            let _ = audio.pause();
        }
        set_screen.set(Screen::Library);
        set_audio_error.set(None);
    };

    let progress = move || {
        let duration = chart_data.with(|chart| chart.duration);
        let percent = current_time.get() / duration * 100.0;
        percent.clamp(0.0, 100.0)
    };
    let accuracy = move || {
        let total = hits.get() + misses.get() + wrong_taps.get();
        if total == 0 {
            0.0
        } else {
            hits.get() as f64 / total as f64 * 100.0
        }
    };

    view! {
        <style>{APP_CSS}</style>
        <div class="app-shell">
            <header class="topbar">
                <a
                    class="brand"
                    href="#home"
                    aria-label="Ritma — beranda"
                    on:click=move |event| {
                        event.prevent_default();
                        return_from_brand();
                    }
                >
                    <span class="brand-mark" aria-hidden="true"><i></i><i></i><i></i></span>
                    <span class="brand-name">"Ritma"</span>
                </a>
                <nav class="mode-nav" aria-label="Mode permainan">
                    <button class="mode-tab" aria-current="page" on:click=move |_| return_from_header()>
                        "Piano Tiles"
                    </button>
                    <button class="mode-tab" disabled aria-label="Guitar Hero, segera hadir">
                        "Guitar Hero" <span class="soon-label">"Segera"</span>
                    </button>
                </nav>
            </header>

            <audio
                node_ref=audio_ref
                src=move || chart_data.with(|chart| chart.source.clone())
                preload="metadata"
                on:canplay=move |_| set_audio_ready.set(true)
                on:timeupdate=move |_| tick_for_audio_event()
                on:ended=on_audio_ended
                on:error=on_audio_error
            />

            <main id="home">
                <section class="page" class:hidden=move || screen.get() != Screen::Library>
                    <div class="intro">
                        <div>
                            <h1>"Piano Tiles"</h1>
                            <p>"Ikuti irama. Tekan tile saat tiba di garis."</p>
                        </div>
                    </div>

                    <div class="track-heading">
                        <h2>"Pilih lagu"</h2>
                        <span>"1 lagu tersedia"</span>
                    </div>
                    <article class="track-row">
                        <div class="cover-art" aria-hidden="true">
                            <svg viewBox="0 0 32 32" fill="none">
                                <path d="M8 23V9l16-3v14" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
                                <circle cx="5.5" cy="23.5" r="3.5" fill="currentColor" />
                                <circle cx="21.5" cy="20.5" r="3.5" fill="currentColor" />
                            </svg>
                        </div>
                        <div class="track-info">
                            <h3>{move || chart_data.with(|chart| chart.title.clone())}</h3>
                            <p>{move || chart_data.with(|chart| chart.artist.clone())}</p>
                            <div class="track-duration">{move || format_clock(chart_data.with(|chart| chart.duration))} " · Piano Tiles"</div>
                        </div>
                        <button class="play-button" disabled=move || !audio_ready.get() on:click=start_game>
                            {move || if audio_ready.get() { "Mulai bermain" } else { "Memuat lagu…" }}
                        </button>
                    </article>
                    <p class="loading-note" class:hidden=move || audio_ready.get() || audio_error.get().is_some()>
                        "Audio sedang disiapkan dari folder music."
                    </p>
                    <p class="error-note" class:hidden=move || audio_error.get().is_none()>
                        {move || audio_error.get().unwrap_or_default()}
                    </p>

                    <div class="support-row">
                        <div class="support-item">
                            <strong>"Laptop"</strong>
                            <span class="key-pair"><kbd>"A"</kbd><kbd>"S"</kbd><kbd>"D"</kbd><kbd>"F"</kbd></span>
                        </div>
                        <div class="support-item"><strong>"HP"</strong><span>"Sentuh salah satu dari empat jalur"</span></div>
                    </div>
                </section>

                <section class="page game-page" class:hidden=move || screen.get() != Screen::Playing>
                    <div class="game-topline">
                        <button class="text-button" on:click=move |_| return_from_game()>"← Kembali"</button>
                        <div class="playing-track">
                            "Sedang diputar"
                            <strong>{move || chart_data.with(|chart| chart.title.clone())}</strong>
                        </div>
                    </div>
                    <div class="score-strip">
                        <div class="score-cell"><span class="score-label">"Skor"</span><span class="score-value">{score}</span></div>
                        <div class="score-cell"><span class="score-label">"Terbaik"</span><span class="score-value">{best_score}</span></div>
                        <div class="score-cell"><span class="score-label">"Waktu"</span><span class="score-value">{move || format_clock(current_time.get())}</span></div>
                    </div>
                    <div
                        class="game-board"
                        node_ref=board_ref
                        tabindex="0"
                        aria-label="Papan Piano Tiles. Tekan tombol A, S, D, F atau sentuh jalurnya."
                        on:keydown=on_keyboard_down
                        on:keyup=on_keyboard_up
                    >
                        <div class="lane-grid">
                            <button class="lane" type="button" aria-label="Jalur 1, tombol A" on:pointerdown=move |_| down_0(0) on:pointerup=move |_| up_0(0) on:pointercancel=move |_| cancel_0(0) on:pointerleave=move |_| leave_0(0)>
                                <span class="hit-zone"></span><span class="keycap">"A"</span>
                            </button>
                            <button class="lane" type="button" aria-label="Jalur 2, tombol S" on:pointerdown=move |_| down_1(1) on:pointerup=move |_| up_1(1) on:pointercancel=move |_| cancel_1(1) on:pointerleave=move |_| leave_1(1)>
                                <span class="hit-zone"></span><span class="keycap">"S"</span>
                            </button>
                            <button class="lane" type="button" aria-label="Jalur 3, tombol D" on:pointerdown=move |_| down_2(2) on:pointerup=move |_| up_2(2) on:pointercancel=move |_| cancel_2(2) on:pointerleave=move |_| leave_2(2)>
                                <span class="hit-zone"></span><span class="keycap">"D"</span>
                            </button>
                            <button class="lane" type="button" aria-label="Jalur 4, tombol F" on:pointerdown=move |_| down_3(3) on:pointerup=move |_| up_3(3) on:pointercancel=move |_| cancel_3(3) on:pointerleave=move |_| leave_3(3)>
                                <span class="hit-zone"></span><span class="keycap">"F"</span>
                            </button>
                        </div>
                        <div class="tile-layer" aria-hidden="true">
                            <For
                                each=move || {
                                    let first = next_note.get();
                                    let first = if active_hold.get().is_some() {
                                        first.saturating_sub(1)
                                    } else {
                                        first
                                    };
                                    let len = chart_data.with(|chart| chart.notes.len());
                                    (first..(first + 10).min(len))
                                        .collect::<Vec<_>>()
                                }
                                key=|index| *index
                                let:index
                            >
                                <div
                                    class="tile"
                                    class:tile-accent=move || chart_data.with(|chart| chart.notes[index].emphasis > 0)
                                    class:tile-hold=move || chart_data.with(|chart| chart.notes[index].duration >= HOLD_NOTE_THRESHOLD)
                                    class:tile-holding=move || active_hold.get() == Some(index)
                                    class:hidden=note_is_hidden(index)
                                    style=note_position(index)
                                ></div>
                            </For>
                        </div>
                    </div>
                    <div class="board-caption">
                        <span class="tile-legend"><i class="accent-dot" aria-hidden="true"></i>"Aksen musik · tahan tile panjang"</span>
                        <span>"Terlewat −50 · salah −25"</span>
                    </div>
                    <div
                        class="progress-track"
                        role="progressbar"
                        aria-label="Progres lagu"
                        aria-valuemin="0"
                        aria-valuemax="100"
                        aria-valuenow=move || progress().round() as u32
                    >
                        <div class="progress-fill" style:width=move || format!("{}%", progress())></div>
                    </div>
                    <p class="game-hint">{move || if active_hold.get().is_some() { "Tahan tombol atau sentuhan sampai tile panjang selesai." } else { "Tekan saat tile menyentuh bidang terang. Gunakan A · S · D · F atau sentuh jalurnya." }}</p>
                    <p class="game-error" class:hidden=move || audio_error.get().is_none()>
                        {move || audio_error.get().unwrap_or_default()}
                    </p>
                </section>

                <section class="page" class:hidden=move || screen.get() != Screen::Results>
                    <div class="result-panel">
                        <h1>"Lagu selesai"</h1>
                        <p>{move || chart_data.with(|chart| format!("{} · {}", chart.title, chart.artist))}</p>
                        <div class="result-score">{score}</div>
                        <div class="result-stats">
                            <div class="result-stat"><strong>{hits}</strong><span>"Tile kena"</span></div>
                            <div class="result-stat"><strong>{misses}</strong><span>"Terlewat"</span></div>
                            <div class="result-stat"><strong>{move || format!("{:.0}%", accuracy())}</strong><span>"Akurasi"</span></div>
                        </div>
                        <div class="result-actions">
                            <button class="dark-button" on:click=play_again>"Main lagi"</button>
                            <button class="secondary-button" on:click=move |_| return_from_results()>"Pilih lagu"</button>
                        </div>
                    </div>
                </section>
            </main>
        </div>
    }
}

fn load_best_score() -> u32 {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(BEST_KEY).ok().flatten())
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(0)
}

fn update_best_score(score: u32, best: ReadSignal<u32>, set_best: WriteSignal<u32>) {
    if score <= best.get_untracked() {
        return;
    }
    set_best.set(score);
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(BEST_KEY, &score.to_string());
    }
    wasm_bindgen_futures::spawn_local(async move {
        let _ = post_best_score(score).await;
    });
}

async fn fetch_text(url: &str) -> Option<String> {
    let window = web_sys::window()?;
    let resp_val = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(url))
        .await
        .ok()?;
    let resp: web_sys::Response = resp_val.dyn_into().ok()?;
    if !resp.ok() {
        return None;
    }
    let text_promise = resp.text().ok()?;
    let text_val = wasm_bindgen_futures::JsFuture::from(text_promise)
        .await
        .ok()?;
    text_val.as_string()
}

async fn post_best_score(score: u32) -> Option<u32> {
    let window = web_sys::window()?;
    let opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    let body = serde_json::json!({ "best": score }).to_string();
    opts.set_body(&wasm_bindgen::JsValue::from_str(&body));
    let headers = web_sys::Headers::new().ok()?;
    headers.set("Content-Type", "application/json").ok()?;
    opts.set_headers(&headers);
    let request = web_sys::Request::new_with_str_and_init("/api/best", &opts).ok()?;
    let resp_val = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
        .await
        .ok()?;
    let resp: web_sys::Response = resp_val.dyn_into().ok()?;
    if !resp.ok() {
        return None;
    }
    let text_promise = resp.text().ok()?;
    let text_val = wasm_bindgen_futures::JsFuture::from(text_promise)
        .await
        .ok()?;
    let parsed: BestResponse = serde_json::from_str(&text_val.as_string()?).ok()?;
    Some(parsed.best)
}

fn format_clock(seconds: f64) -> String {
    let value = seconds.max(0.0) as u64;
    format!("{}:{:02}", value / 60, value % 60)
}

fn main() {
    mount_to_body(App);
}
