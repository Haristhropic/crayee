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
    let chart =
        Arc::new(serde_json::from_str::<Chart>(CHART_JSON).expect("chart lagu harus valid"));
    let notes = Arc::clone(&chart);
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

    let focus_board_ref = board_ref;
    Effect::new(move |_| {
        if screen.get() == Screen::Playing {
            if let Some(board) = focus_board_ref.get() {
                let _ = board.focus();
            }
        }
    });

    let resolve_hold = Rc::new({
        let chart = Arc::clone(&chart);
        move |completed: bool| {
            let Some(index) = active_hold.get_untracked() else {
                return;
            };
            let note = chart.notes[index];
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
        }
    });

    let tick = Rc::new({
        let chart = Arc::clone(&chart);
        let resolve_hold = Rc::clone(&resolve_hold);
        move || {
            let Some(audio) = audio_ref.get() else { return };
            let now = audio.current_time();
            set_current_time.set(now);

            if !playing.get_untracked() {
                return;
            }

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
        let chart = Arc::clone(&chart);
        let resolve_hold = Rc::clone(&resolve_hold);
        move |lane: usize| {
            if !playing.get_untracked() {
                return;
            }

            if held_lane.get_untracked() == Some(lane) {
                return;
            }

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
        let chart = Arc::clone(&chart);
        let resolve_hold = Rc::clone(&resolve_hold);
        move |lane: usize| {
            if held_lane.get_untracked() == Some(lane) {
                set_held_lane.set(None);
            }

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

    let note_is_hidden = {
        let chart = Arc::clone(&notes);
        move |index: usize| {
            let chart = Arc::clone(&chart);
            move || {
                let note = chart.notes[index];
                let now = current_time.get();
                let end = note.at + note.duration.max(HIT_WINDOW);
                now < note.at - FALL_TIME || now > end + HIT_WINDOW
            }
        }
    };
    let note_position = {
        let chart = Arc::clone(&notes);
        move |index: usize| {
            let chart = Arc::clone(&chart);
            move || {
                let note = chart.notes[index];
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
        }
    };

    let play_again = move |_| {
        if let Some(audio) = audio_ref.get() {
            let _ = audio.pause();
        }
        set_screen.set(Screen::Library);
        set_audio_error.set(None);
    };

    let duration_label = format_clock(chart.duration);
    let duration = chart.duration;
    let tile_notes = Arc::clone(&notes);
    let progress = move || {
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
                src=chart.source.clone()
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
                            <h3>{chart.title.clone()}</h3>
                            <p>{chart.artist.clone()}</p>
                            <div class="track-duration">{duration_label.clone()} " · Piano Tiles"</div>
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
                            <strong>{chart.title.clone()}</strong>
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
                                    (first..(first + 10).min(notes.notes.len()))
                                        .collect::<Vec<_>>()
                                }
                                key=|index| *index
                                let:index
                            >
                                <div
                                    class="tile"
                                    class:tile-accent=(tile_notes.notes[index].emphasis > 0)
                                    class:tile-hold=(tile_notes.notes[index].duration >= HOLD_NOTE_THRESHOLD)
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
                        <p>{chart.title.clone()} " · " {chart.artist.clone()}</p>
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
}

fn format_clock(seconds: f64) -> String {
    let value = seconds.max(0.0) as u64;
    format!("{}:{:02}", value / 60, value % 60)
}

fn main() {
    mount_to_body(App);
}
