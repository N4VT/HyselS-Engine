use macroquad::prelude::*;

const DATA: &str = "/data/data/rust.hysels/files";
const IMPOR: &str = "/storage/emulated/0/Pictures/HyselS";
const MODE: [&str; 3] = ["Diam", "Jalan", "Pantul"];
const WARNA: [Color; 5] = [WHITE, YELLOW, RED, GREEN, SKYBLUE];
const JUDUL: [&str; 4] = ["Hierarki", "Inspektor", "Setelan", "Gambar"];

#[derive(Clone, Copy)]
struct Objek { x: f32, y: f32, ukuran: f32, vx: f32, vy: f32, mode: usize, warna: usize, gbr: u64 }

// Satu tekstur per isi piksel. id = sidik jari piksel, bukan nama file
struct Gambar { id: u64, tex: Texture2D }

// Posisi dan ukuran panel disimpan sebagai pecahan layar
struct Jendela { r: [f32; 4], buka: bool, kecil: bool, gulir: usize }

struct Setelan { skala: f32, grid: bool, snap: bool, fps: bool, tepi_x: f32, tepi_y: f32 }

#[derive(Clone, Copy)]
enum Seret { Pindah(usize), Ukur(usize), Objek(usize), Kamera }

fn baru(x: f32, y: f32) -> Objek {
    Objek { x, y, ukuran: 80.0, vx: 150.0, vy: 100.0, mode: 0, warna: 1, gbr: 0 }
}

fn sidik(img: &Image) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    let ukuran = [img.width.to_le_bytes(), img.height.to_le_bytes()].concat();
    for b in ukuran.iter().chain(img.bytes.iter()) { h = (h ^ *b as u64).wrapping_mul(0x100000001b3); }
    h.max(1)
}

// Gambar besar diperkecil agar hemat memori (maksimal 256 px)
fn kecilkan(img: Image) -> Image {
    let (w, h) = (img.width as usize, img.height as usize);
    let k = (w.max(h) as f32 / 256.0).max(1.0);
    if k <= 1.0 { return img; }
    let (nw, nh) = (((w as f32 / k) as usize).max(1), ((h as f32 / k) as usize).max(1));
    let mut bytes = Vec::with_capacity(nw * nh * 4);
    for y in 0..nh {
        for x in 0..nw {
            let i = ((y * h / nh) * w + x * w / nw) * 4;
            bytes.extend_from_slice(&img.bytes[i..i + 4]);
        }
    }
    Image { bytes, width: nw as u16, height: nh as u16 }
}

fn daftarkan(bank: &mut Vec<Gambar>, data: &[u8]) -> Option<(u64, bool)> {
    let img = kecilkan(Image::from_file_with_format(data, None).ok()?);
    let id = sidik(&img);
    if bank.iter().any(|g| g.id == id) { return Some((id, false)); }
    if bank.len() >= 16 { return None; }
    bank.push(Gambar { id, tex: Texture2D::from_image(&img) });
    build_textures_atlas();
    Some((id, true))
}

fn file_png(folder: &str) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |x| x.eq_ignore_ascii_case("png"))).collect();
    v.sort();
    v
}

fn simpan(s: &Setelan, j: &[Jendela], daftar: &[Objek]) -> bool {
    let mut t = format!("S {} {} {} {} {} {}\n", s.skala, s.grid as u8, s.snap as u8, s.fps as u8, s.tepi_x, s.tepi_y);
    for (i, w) in j.iter().enumerate() {
        t += &format!("J {} {} {} {} {} {} {}\n", i, w.r[0], w.r[1], w.r[2], w.r[3], w.buka as u8, w.kecil as u8);
    }
    for o in daftar {
        t += &format!("O {} {} {} {} {} {} {} {}\n", o.x, o.y, o.ukuran, o.vx, o.vy, o.mode, o.warna, o.gbr);
    }
    let _ = std::fs::create_dir_all(DATA);
    std::fs::write(format!("{}/proyek2.txt", DATA), t).is_ok()
}

fn muat(s: &mut Setelan, j: &mut [Jendela], daftar: &mut Vec<Objek>) {
    let t = std::fs::read_to_string(format!("{}/proyek2.txt", DATA)).unwrap_or_default();
    for baris in t.lines() {
        let k: Vec<&str> = baris.split_whitespace().collect();
        let a: Vec<f32> = k.iter().skip(1).filter_map(|v| v.parse().ok()).collect();
        match k.first() {
            Some(&"S") if a.len() == 6 => *s = Setelan { skala: a[0], grid: a[1] > 0.0, snap: a[2] > 0.0, fps: a[3] > 0.0, tepi_x: a[4], tepi_y: a[5] },
            Some(&"J") if a.len() == 7 && a[0] < 4.0 => {
                let w = &mut j[a[0] as usize];
                w.r = [a[1], a[2], a[3], a[4]]; w.buka = a[5] > 0.0; w.kecil = a[6] > 0.0;
            }
            Some(&"O") if k.len() == 9 => daftar.push(Objek { x: a[0], y: a[1], ukuran: a[2], vx: a[3], vy: a[4],
                mode: a[5] as usize % 3, warna: a[6] as usize % 5, gbr: k[8].parse().unwrap_or(0) }),
            _ => {}
        }
    }
}

thread_local!(static TEKS: std::cell::RefCell<Vec<(String, f32, f32, f32)>> = Default::default());

// Menggambar semua teks yang tertunda, supaya kotak dan teks tidak selang-seling
fn tulis() {
    TEKS.with(|t| for (teks, x, y, f) in t.borrow_mut().drain(..) {
        draw_text(&teks, x, y, f, Color::new(0.88, 0.88, 0.88, 1.0));
    });
}

// Tombol sentuh. klik = None berarti sentuhan bukan untuk tombol ini
fn tombol(r: Rect, teks: &str, aktif: bool, klik: Option<Vec2>) -> bool {
    let latar = if aktif { Color::new(0.24, 0.45, 0.71, 1.0) } else { Color::new(0.25, 0.25, 0.26, 1.0) };
    draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, latar);
    let mut f = r.h * 0.5;
    let lebar = measure_text(teks, None, f as u16, 1.0).width;
    if lebar > r.w - 6.0 { f *= ((r.w - 6.0) / lebar).max(0.1); }
    let m = measure_text(teks, None, f as u16, 1.0);
    TEKS.with(|t| t.borrow_mut().push((teks.to_string(), r.x + (r.w - m.width) / 2.0, r.y + r.h / 2.0 + f * 0.3, f)));
    klik.map_or(false, |p| r.contains(p))
}

fn gambar(o: &Objek, p: Vec2, zoom: f32, bank: &[Gambar]) {
    let d = o.ukuran * zoom;
    let (x, y) = (p.x - d / 2.0, p.y - d / 2.0);
    match bank.iter().find(|g| g.id == o.gbr) {
        Some(g) => draw_texture_ex(&g.tex, x, y, WARNA[o.warna], DrawTextureParams { dest_size: Some(vec2(d, d)), ..Default::default() }),
        None => draw_rectangle(x, y, d, d, WARNA[o.warna]),
    }
}

// FPS Layar = frame yang tampil (dibatasi Hz HP).
// FPS Engine = 1 / waktu kerja CPU + GPU per frame, tanpa waktu menunggu layar.
fn ukur_fps(mulai: f64, rata: &mut f64, x: f32, y: f32, f: f32) {
    unsafe {
        get_internal_gl().flush();
        macroquad::miniquad::gl::glFinish(); // tunggu GPU selesai
    }
    let kerja = (get_time() - mulai).max(0.000001);
    *rata = if *rata == 0.0 { kerja } else { *rata * 0.95 + kerja * 0.05 };
    let t = format!("FPS Layar: {}   FPS Engine: {:.0}", get_fps(), 1.0 / *rata);
    draw_text(&t, x, y, f, WHITE);
}

#[macroquad::main("HyselS")]
async fn main() {
    let logo = Texture2D::from_file_with_format(include_bytes!("../assets/logo.png"), None);
    let mulai = get_time();
    while get_time() - mulai < 1.5 {
        clear_background(WHITE);
        let w = screen_width() * 0.6;
        let h = w * logo.height() / logo.width();
        draw_texture_ex(&logo, (screen_width() - w) / 2.0, (screen_height() - h) / 2.0, WHITE,
            DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        next_frame().await;
    }

    let mut bank: Vec<Gambar> = Vec::new();
    let ikon = daftarkan(&mut bank, include_bytes!("../res/mipmap/ic_launcher.png")).map_or(0, |v| v.0);
    let folder_aset = format!("{}/aset", DATA);
    let _ = std::fs::create_dir_all(&folder_aset);
    let _ = std::fs::create_dir_all(IMPOR);
    for p in file_png(&folder_aset) {
        if let Ok(d) = std::fs::read(p) { daftarkan(&mut bank, &d); }
    }

    let j = |x, y, w, h, buka| Jendela { r: [x, y, w, h], buka, kecil: false, gulir: 0 };
    let mut jendela = vec![j(0.0, 0.12, 0.22, 0.85, true), j(0.74, 0.12, 0.26, 0.85, true),
        j(0.3, 0.15, 0.4, 0.75, false), j(0.25, 0.2, 0.4, 0.65, false)];
    let mut urut: Vec<usize> = vec![0, 1, 2, 3];
    let mut s = Setelan { skala: 1.0, grid: true, snap: false, fps: true, tepi_x: 0.0, tepi_y: 0.0 };
    let mut daftar: Vec<Objek> = Vec::new();
    muat(&mut s, &mut jendela, &mut daftar);

    let mut pilih: Option<usize> = None;
    let mut main_game: Option<Vec<Objek>> = None;
    let (mut geser, mut zoom) = (vec2(0.0, 0.0), 1.0f32);
    let mut seret: Option<Seret> = None;
    let (mut lama, mut bebas) = (vec2(0.0, 0.0), vec2(0.0, 0.0));
    let (mut antre, mut sumber, mut peluru) = (0usize, vec2(0.0, 0.0), 0u64);
    let mut png = file_png(IMPOR);
    let (mut pesan, mut pesan_sampai) = (String::new(), 0.0);
    let mut rata = 0.0f64;

    loop {
        let awal = get_time();
        let (w, h) = (screen_width(), screen_height());
        // area aman: semua tombol dan panel berada di dalamnya
        let a = Rect::new(w * s.tepi_x, h * s.tepi_y, w * (1.0 - 2.0 * s.tepi_x), h * (1.0 - 2.0 * s.tepi_y));
        let u = (a.h / 11.0 * s.skala).min(a.h / 6.0);
        let sentuh: Vec2 = mouse_position().into();
        let mut klik = if is_mouse_button_pressed(MouseButton::Left) { Some(sentuh) } else { None };
        let dt = get_frame_time().min(0.05);
        clear_background(Color::new(0.15, 0.16, 0.18, 1.0));

        if let Some(game) = main_game.as_mut() {
            if klik.map_or(false, |p| p.y > a.y + u) {
                antre = (antre + 500).min(20_000usize.saturating_sub(game.len()));
                sumber = (sentuh - geser) / zoom;
            }
            // muncul bertahap (50 per frame) dan tersebar
            let porsi = antre.min(50);
            antre -= porsi;
            for _ in 0..porsi {
                let sebar = vec2(rand::gen_range(-150.0, 150.0), rand::gen_range(-150.0, 150.0));
                let mut o = baru(sumber.x + sebar.x, sumber.y + sebar.y);
                o.ukuran = 32.0; o.mode = 2; o.gbr = peluru; o.warna = 0;
                o.vx = rand::gen_range(-300.0, 300.0); o.vy = rand::gen_range(-300.0, 300.0);
                game.push(o);
            }
            for o in game.iter_mut() {
                if o.mode > 0 { o.x += o.vx * dt; o.y += o.vy * dt; }
                let p = vec2(o.x, o.y) * zoom + geser;
                if o.mode == 2 {
                    if (p.x < 0.0 && o.vx < 0.0) || (p.x > w && o.vx > 0.0) { o.vx = -o.vx; }
                    if (p.y < 0.0 && o.vy < 0.0) || (p.y > h && o.vy > 0.0) { o.vy = -o.vy; }
                }
                gambar(o, p, zoom, &bank);
            }
            draw_text(&format!("Objek: {}", game.len()), a.x + u * 0.2, a.y + u * 0.7, u * 0.5, WHITE);
            if s.fps { ukur_fps(awal, &mut rata, a.x + u * 0.2, a.y + a.h - 10.0, u * 0.45); }
            if tombol(Rect::new(a.x + a.w - u * 2.0, a.y, u * 2.0, u), "Stop", true, klik) { main_game = None; antre = 0; }
            tulis();
            next_frame().await;
            continue;
        }

        if s.grid {
            let k = 80.0 * zoom;
            let garis = Color::new(1.0, 1.0, 1.0, 0.08);
            let mut x = geser.x.rem_euclid(k);
            while x < w { draw_line(x, 0.0, x, h, 1.0, garis); x += k; }
            let mut y = geser.y.rem_euclid(k);
            while y < h { draw_line(0.0, y, w, y, 1.0, garis); y += k; }
        }
        draw_line(0.0, geser.y, w, geser.y, 2.0, Color::new(0.8, 0.3, 0.3, 0.6));
        draw_line(geser.x, 0.0, geser.x, h, 2.0, Color::new(0.4, 0.75, 0.3, 0.6));
        for (i, o) in daftar.iter().enumerate() {
            let p = vec2(o.x, o.y) * zoom + geser;
            gambar(o, p, zoom, &bank);
            if pilih == Some(i) {
                let d = o.ukuran * zoom + 8.0;
                draw_rectangle_lines(p.x - d / 2.0, p.y - d / 2.0, d, d, 4.0, ORANGE);
            }
        }

        let kotak = |v: &Jendela| {
            let lebar = (v.r[2] * a.w).max(u * 3.0).min(a.w);
            let tinggi = if v.kecil { u } else { (v.r[3] * a.h).max(u * 2.0).min(a.h - u) };
            Rect::new(a.x + (v.r[0] * a.w).max(0.0).min(a.w - lebar), a.y + (v.r[1] * a.h).max(u).min(a.h - tinggi), lebar, tinggi)
        };

        // Sentuhan hanya untuk panel paling atas yang kena
        let mut fokus = None;
        if let Some(p) = klik {
            if p.y > a.y + u {
                fokus = urut.iter().rev().cloned().find(|&i| jendela[i].buka && kotak(&jendela[i]).contains(p));
                if let Some(i) = fokus {
                    urut.retain(|&v| v != i);
                    urut.push(i);
                } else {
                    let dunia = (p - geser) / zoom;
                    pilih = daftar.iter().rposition(|o| (o.x - dunia.x).abs() < o.ukuran / 2.0 && (o.y - dunia.y).abs() < o.ukuran / 2.0);
                    seret = Some(match pilih {
                        Some(i) => { bebas = vec2(daftar[i].x, daftar[i].y); Seret::Objek(i) }
                        None => Seret::Kamera,
                    });
                    lama = p;
                }
            }
        }

        for &i in urut.clone().iter() {
            if !jendela[i].buka { continue; }
            let r = kotak(&jendela[i]);
            let k = if fokus == Some(i) { klik } else { None };
            // baris isi panel: (teks, aktif, kode, punya tombol -/+)
            let mut isi: Vec<(String, bool, usize, bool)> = Vec::new();
            match i {
                0 => for (n, o) in daftar.iter().enumerate() {
                    isi.push((format!("{} {}", if o.gbr == 0 { "Kotak" } else { "Sprite" }, n + 1), pilih == Some(n), n, false));
                },
                1 => if let Some(o) = pilih.and_then(|n| daftar.get(n)) {
                    for (c, (nama, v)) in [("X", o.x), ("Y", o.y), ("Besar", o.ukuran), ("Laju X", o.vx), ("Laju Y", o.vy)].iter().enumerate() {
                        isi.push((format!("{} {:.0}", nama, v), false, c, true));
                    }
                    isi.push((MODE[o.mode].into(), false, 5, false));
                    isi.push(("Ganti warna".into(), false, 6, false));
                    let n = bank.iter().position(|g| g.id == o.gbr).map_or("tidak ada".into(), |n| format!("{}", n + 1));
                    isi.push((format!("Gambar: {}", n), o.gbr != 0, 7, false));
                },
                2 => {
                    isi.push((format!("Besar UI {:.0}%", s.skala * 100.0), false, 0, true));
                    isi.push((format!("Tepi kiri-kanan {:.0}%", s.tepi_x * 100.0), false, 1, true));
                    isi.push((format!("Tepi atas-bawah {:.0}%", s.tepi_y * 100.0), false, 2, true));
                    isi.push(("Tampilkan grid".into(), s.grid, 3, false));
                    isi.push(("Tempel ke grid".into(), s.snap, 4, false));
                    isi.push(("Tampilkan FPS".into(), s.fps, 5, false));
                    isi.push(("Pusatkan kamera".into(), false, 6, false));
                    isi.push(("Reset panel".into(), false, 7, false));
                }
                _ => {
                    isi.push(("Muat ulang folder".into(), false, 0, false));
                    for (n, p) in png.iter().enumerate() {
                        isi.push((p.file_name().unwrap_or_default().to_string_lossy().into_owned(), false, n + 1, false));
                    }
                }
            }
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.18, 0.18, 0.19, 0.97));
            let b = u * 0.9;
            let judul = Rect::new(r.x, r.y, r.w - b * 2.0, u);
            tombol(judul, JUDUL[i], true, None);
            if k.map_or(false, |p| judul.contains(p)) { seret = Some(Seret::Pindah(i)); lama = sentuh; }
            if tombol(Rect::new(r.x + r.w - b * 2.0, r.y, b, u), "_", false, k) { jendela[i].kecil = !jendela[i].kecil; }
            if tombol(Rect::new(r.x + r.w - b, r.y, b, u), "X", false, k) { jendela[i].buka = false; }
            if jendela[i].kecil { tulis(); continue; }

            let muat_baris = (((r.h - u) / u) as usize).max(1);
            let perlu_gulir = isi.len() > muat_baris;
            let tampil = if perlu_gulir { muat_baris.saturating_sub(1).max(1) } else { muat_baris };
            let gulir = jendela[i].gulir.min(isi.len().saturating_sub(tampil));
            jendela[i].gulir = gulir;
            let mut aksi: Option<(usize, f32)> = None;
            for (n, (teks, aktif, kode, angka)) in isi.iter().skip(gulir).take(tampil).enumerate() {
                let y = r.y + u * (n + 1) as f32;
                if *angka {
                    if tombol(Rect::new(r.x, y, b, u), "-", false, k) { aksi = Some((*kode, -1.0)); }
                    tombol(Rect::new(r.x + b, y, r.w - b * 2.0, u), teks, *aktif, None);
                    if tombol(Rect::new(r.x + r.w - b, y, b, u), "+", false, k) { aksi = Some((*kode, 1.0)); }
                } else if tombol(Rect::new(r.x, y, r.w, u), teks, *aktif, k) { aksi = Some((*kode, 0.0)); }
            }
            if perlu_gulir {
                let y = r.y + u * (tampil + 1) as f32;
                if tombol(Rect::new(r.x, y, r.w / 2.0, u), "Naik", false, k) { jendela[i].gulir = gulir.saturating_sub(1); }
                if tombol(Rect::new(r.x + r.w / 2.0, y, r.w / 2.0, u), "Turun", false, k) { jendela[i].gulir = gulir + 1; }
            }
            // sudut kanan bawah untuk mengubah ukuran
            let sudut = Rect::new(r.x + r.w - u * 0.6, r.y + r.h - u * 0.6, u * 0.6, u * 0.6);
            draw_triangle(vec2(sudut.x, r.y + r.h), vec2(r.x + r.w, r.y + r.h), vec2(r.x + r.w, sudut.y), GRAY);
            if aksi.is_none() && k.map_or(false, |p| sudut.contains(p)) { seret = Some(Seret::Ukur(i)); lama = sentuh; }

            tulis();

            if let Some((c, arah)) = aksi {
                match i {
                    0 => pilih = Some(c),
                    1 => if let Some(o) = pilih.and_then(|n| daftar.get_mut(n)) {
                        match c {
                            0 => o.x += 10.0 * arah,
                            1 => o.y += 10.0 * arah,
                            2 => o.ukuran = (o.ukuran + 8.0 * arah).max(8.0),
                            3 => o.vx += 25.0 * arah,
                            4 => o.vy += 25.0 * arah,
                            5 => o.mode = (o.mode + 1) % 3,
                            6 => o.warna = (o.warna + 1) % 5,
                            _ => {
                                let n = bank.iter().position(|g| g.id == o.gbr).map_or(0, |n| n + 1);
                                o.gbr = bank.get(n).map_or(0, |g| g.id);
                                o.warna = 0;
                            }
                        }
                    },
                    2 => match c {
                        0 => s.skala = (s.skala + 0.1 * arah).max(0.5).min(2.0),
                        1 => s.tepi_x = (s.tepi_x + 0.01 * arah).max(0.0).min(0.1),
                        2 => s.tepi_y = (s.tepi_y + 0.01 * arah).max(0.0).min(0.1),
                        3 => s.grid = !s.grid,
                        4 => s.snap = !s.snap,
                        5 => s.fps = !s.fps,
                        6 => { geser = vec2(0.0, 0.0); zoom = 1.0; }
                        _ => for (n, v) in jendela.iter_mut().enumerate() { v.r = [0.2 + 0.05 * n as f32, 0.15, 0.3, 0.7]; v.kecil = false; },
                    },
                    _ => if c == 0 {
                        png = file_png(IMPOR);
                        pesan = format!("{} file PNG ditemukan", png.len());
                        pesan_sampai = get_time() + 3.0;
                    } else if let Some(p) = png.get(c - 1) {
                        pesan = match std::fs::read(p) {
                            Ok(d) => match daftarkan(&mut bank, &d) {
                                Some((id, gres)) => {
                                    if gres { let _ = std::fs::write(format!("{}/{}.png", folder_aset, id), &d); }
                                    let t = (vec2(w, h) / 2.0 - geser) / zoom;
                                    let mut o = baru(t.x, t.y);
                                    o.gbr = id; o.warna = 0;
                                    daftar.push(o);
                                    pilih = Some(daftar.len() - 1);
                                    if gres { "Gambar diimpor".into() } else { "Gambar sama, tekstur dipakai ulang".into() }
                                }
                                None => "PNG rusak atau sudah 16 gambar".into(),
                            },
                            Err(_) => "Tidak bisa dibaca. Beri izin penyimpanan".into(),
                        };
                        pesan_sampai = get_time() + 3.0;
                    },
                }
                klik = None;
            }
        }

        // Geser panel, ubah ukuran, geser objek atau kamera
        if !is_mouse_button_down(MouseButton::Left) { seret = None; }
        if let Some(jenis) = seret {
            let beda = sentuh - lama;
            lama = sentuh;
            match jenis {
                Seret::Pindah(i) => {
                    let r = kotak(&jendela[i]);
                    jendela[i].r[0] = (r.x - a.x + beda.x) / a.w;
                    jendela[i].r[1] = (r.y - a.y + beda.y) / a.h;
                }
                Seret::Ukur(i) => {
                    let r = kotak(&jendela[i]);
                    jendela[i].r[2] = (r.w + beda.x) / a.w;
                    jendela[i].r[3] = (r.h + beda.y) / a.h;
                }
                Seret::Objek(i) => if let Some(o) = daftar.get_mut(i) {
                    bebas += beda / zoom;
                    let p = if s.snap { (bebas / 40.0).round() * 40.0 } else { bebas };
                    o.x = p.x; o.y = p.y;
                },
                Seret::Kamera => geser += beda,
            }
        }

        // Toolbar, urutan dari kanan
        let nama = ["Play", "+ Objek", "Salin", "Hapus", "Simpan", "Zoom +", "Zoom -", "Gambar", "Hierarki", "Inspektor", "Setelan"];
        let lebar = (u * 2.2).min(a.w / nama.len() as f32);
        draw_rectangle(0.0, 0.0, w, a.y + u, Color::new(0.12, 0.12, 0.13, 1.0));
        for (n, t) in nama.iter().enumerate() {
            let r = Rect::new(a.x + a.w - lebar * (n + 1) as f32, a.y, lebar, u);
            let ditekan = tombol(r, t, false, klik);
            if n == 0 { draw_rectangle(r.x + 4.0, r.y + r.h - 6.0, r.w - 8.0, 4.0, GREEN); }
            if !ditekan { continue; }
            match n {
                0 => {
                    peluru = pilih.and_then(|p| daftar.get(p)).map_or(0, |o| o.gbr);
                    if peluru == 0 { peluru = ikon; }
                    main_game = Some(daftar.clone());
                }
                1 => {
                    let p = (vec2(w, h) / 2.0 - geser) / zoom;
                    daftar.push(baru(p.x, p.y));
                    pilih = Some(daftar.len() - 1);
                }
                2 => if let Some(mut o) = pilih.and_then(|p| daftar.get(p).cloned()) {
                    o.x += 40.0; o.y += 40.0;
                    daftar.push(o);
                    pilih = Some(daftar.len() - 1);
                },
                3 => if let Some(p) = pilih.take() { if p < daftar.len() { daftar.remove(p); } },
                4 => {
                    pesan = if simpan(&s, &jendela, &daftar) { "Tersimpan".into() } else { "Gagal menyimpan".into() };
                    pesan_sampai = get_time() + 2.0;
                }
                5 => zoom = (zoom * 1.25).min(4.0),
                6 => zoom = (zoom / 1.25).max(0.25),
                _ => {
                    let i = [3, 0, 1, 2][n - 7];
                    jendela[i].buka = !jendela[i].buka;
                    urut.retain(|&v| v != i);
                    urut.push(i);
                    if i == 3 { png = file_png(IMPOR); }
                }
            }
        }

        tulis();

        if get_time() < pesan_sampai { draw_text(&pesan, a.x + 10.0, a.y + u * 1.6, u * 0.5, GREEN); }
        if s.fps { ukur_fps(awal, &mut rata, a.x + 10.0, a.y + a.h - 10.0, u * 0.4); }
        let versi = concat!("HyselS ", env!("CARGO_PKG_VERSION"));
        let lv = measure_text(versi, None, (u * 0.35) as u16, 1.0).width;
        draw_text(versi, a.x + a.w - lv - 10.0, a.y + a.h - 10.0, u * 0.35, GRAY);
        next_frame().await;
    }
}
