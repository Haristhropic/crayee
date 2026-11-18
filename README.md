# Ritma

Website game musik berbasis Rust dan Leptos WebAssembly. Piano Tiles adalah mode pertama; Guitar Hero menyusul.

## Menjalankan

Pasang Rust dengan target `wasm32-unknown-unknown`, linker MSVC/Windows SDK di Windows, dan [Trunk](https://trunkrs.dev/), lalu jalankan:

```sh
trunk serve --open
```

Trunk menyalin isi `music/` ke hasil build sehingga audio tetap menjadi aset lokal proyek.

## Menambahkan lagu

Taruh berkas audio di `music/`, lalu tambahkan chart bertanda waktu di `charts/` dan daftarkan metadata lagunya di katalog Rust dalam `src/main.rs`. `charts/mariners-apartment-complex.json` adalah chart awal untuk lagu yang sudah ada.

## Struktur chart

Setiap chart memiliki metadata lagu dan daftar `notes`. Tiap note menyimpan waktu mulai dalam detik (`at`), jalur (`lane`, 0–3), durasi tahan (`duration`, detik), dan aksen (`emphasis`, 0 atau 1). Chart awal menandai nada dengan serangan audio yang kuat sebagai aksen dan frasa panjang sebagai hold; timing serta jalurnya tetap dapat disunting langsung di JSON. Saat tile hold mulai, tahan tombol atau sentuhan sampai tile melewati garis. Audio dan chart sengaja terpisah supaya data waktu dan aksen dapat dikembangkan untuk mode lain.
