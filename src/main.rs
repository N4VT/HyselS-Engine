use macroquad::prelude::*;

const FILE_PROYEK: &str = "/data/data/rust.hysels/files/proyek.txt";
const MODE: [&str; 3] = ["Diam", "Jalan", "Pantul"];
const WARNA: [Color; 5] = [WHITE, YELLOW, RED, GREEN, SKYBLUE];

#[derive(Clone, Copy)]
struct Objek { x: f32, y: f32, ukuran: f32, vx: f32, vy: f32, mode: usize, warna: usize, logo: bool }

struct Setelan { skala: f32, grid: bool, snap: bool, fps: bool }

fn baru(x: f32, y: f32) -> Objek {
    Objek { x, y, ukuran: 80.0, vx: 150.0, vy: 100.0, mode: 0, warna: 1, logo: false }
}

fn simpan(s: &Setelan, daftar: &[Objek]) -> bool {
    let mut t = format!("{} {} {} {}\n", s.skala, s.grid as u8, s.snap as u8, s.fps as u8);
    for o in daftar {
        t += &format!("{} {} {} {} {} {} {} {}\n", o.x, o.y, o.ukuran, o.vx, o.vy, o.mode, o.warna, o.logo as u8);
    }
    let _ = std::fs::create_dir_all("/data/data/rust.hysels/files");
    std::fs::write(FILE_PROYEK, t).is_ok()
}

fn muat(s: &mut Setelan, daftar: &mut Vec<Objek>) {
    let t = match std::fs::read_to_string(FILE_PROYEK) { Ok(t) => t, Err(_) => return };
    for (i, baris) in t.lines().enumerate() {
        let a: Vec<f32> = baris.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        if i == 0 && a.len() == 4 {
            *s = Setelan { skala: a[0].max(0.5).min(2.0), grid: a[1] > 0.0, snap: a[2] > 0.0, fps: a[3] > 0.0 };
        } else if a.len() == 8 {
            daftar.push(Objek { x: a[0], y: a[1], ukuran: a[2], vx: a[3], vy: a[4],
                mode: a[5] as usize % 3, warna: a[6] as usize % 5, logo: a[7] > 0.0 });
        }
    }
}

// Tombol sentuh: mengembalikan true saat diketuk
fn tombol(r: Rect, teks: &str, aktif: bool) -> bool {
    let tekan = is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse_position().into());
    let latar = if aktif { Color::new(0.95, 0.55, 0.15, 1.0) } else { Color::new(0.22, 0.23, 0.27, 1.0) };
    draw_rectangle(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, latar);
    let mut f = r.h * 0.5;
    let lebar = measure_text(teks, None, f as u16, 1.0).width;
    if lebar > r.w - 10.0 { f *= (r.w - 10.0) / lebar; }
    let m = measure_text(teks, None, f as u16, 1.0);
    draw_text(teks, r.x + (r.w - m.width) / 2.0, r.y + r.h / 2.0 + f * 0.3, f, WHITE);
    tekan
}

fn gambar(o: &Objek, posisi: Vec2, zoom: f32, logo: &Texture2D) {
    let d = o.ukuran * zoom;
    let p = posisi - vec2(d, d) / 2.0;
    if o.logo {
        draw_rectangle(p.x, p.y, d, d, WARNA[o.warna]);
        // hanya bagian ikon HY di sisi kiri logo
        draw_texture_ex(logo, p.x, p.y, WHITE, DrawTextureParams {
            dest_size: Some(vec2(d, d)),
            source: Some(Rect::new(0.0, 0.0, logo.width() * 0.27, logo.height())),
            ..Default::default()
        });
    } else {
        draw_rectangle(p.x, p.y, d, d, WARNA[o.warna]);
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
    while get_time() - mulai < 2.0 {
        clear_background(WHITE);
        let w = screen_width() * 0.6;
        let h = w * logo.height() / logo.width();
        draw_texture_ex(&logo, (screen_width() - w) / 2.0, (screen_height() - h) / 2.0, WHITE,
            DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        next_frame().await;
    }

    let mut s = Setelan { skala: 1.0, grid: true, snap: false, fps: true };
    let mut daftar: Vec<Objek> = Vec::new();
    muat(&mut s, &mut daftar);

    let (mut pilih, mut halaman): (Option<usize>, usize) = (None, 0);
    let (mut main_game, mut buka_setelan): (Option<Vec<Objek>>, bool) = (None, false);
    let (mut geser, mut zoom) = (vec2(0.0, 0.0), 1.0f32);
    let mut seret: Option<(Vec2, bool)> = None; // (posisi terakhir, menyeret objek?)
    let mut bebas = vec2(0.0, 0.0);
    let (mut pesan, mut pesan_sampai) = ("", 0.0);

    let mut rata = 0.0f64;

    loop {
        let awal = get_time();
        let (w, h) = (screen_width(), screen_height());
        let u = h / 11.0 * s.skala;
        let atas = u.min(h / 6.0);
        let sisi = (u * 3.5).min(w * 0.24);
        let sentuh: Vec2 = mouse_position().into();
        let ketuk = is_mouse_button_pressed(MouseButton::Left);
        let dt = get_frame_time().min(0.05);
        clear_background(Color::new(0.12, 0.13, 0.16, 1.0));

        if let Some(game) = main_game.as_mut() {
            // Mode Play: ketuk layar untuk tes 500 sprite
            if ketuk && sentuh.y > atas {
                for _ in 0..500 {
                    let mut o = baru((sentuh.x - geser.x) / zoom, (sentuh.y - geser.y) / zoom);
                    o.ukuran = 32.0; o.mode = 2; o.logo = true; o.warna = 0;
                    o.vx = rand::gen_range(-300.0, 300.0); o.vy = rand::gen_range(-300.0, 300.0);
                    game.push(o);
                }
            }
            for o in game.iter_mut() {
                if o.mode > 0 { o.x += o.vx * dt; o.y += o.vy * dt; }
                if o.mode == 2 {
                    let p = vec2(o.x, o.y) * zoom + geser;
                    if (p.x < 0.0 && o.vx < 0.0) || (p.x > w && o.vx > 0.0) { o.vx = -o.vx; }
                    if (p.y < atas && o.vy < 0.0) || (p.y > h && o.vy > 0.0) { o.vy = -o.vy; }
                }
                gambar(o, vec2(o.x, o.y) * zoom + geser, zoom, &logo);
            }
            let info = format!("Objek: {}", game.len());
            draw_text(&info, atas * 2.5, atas * 0.65, atas * 0.5, WHITE);
            if s.fps { ukur_fps(awal, &mut rata, atas * 2.5, atas * 1.3, atas * 0.5); }
            if tombol(Rect::new(0.0, 0.0, atas * 2.0, atas), "Stop", true) { main_game = None; }
            next_frame().await;
            continue;
        }

        // Kanvas
        if s.grid {
            let j = 80.0 * zoom;
            let garis = Color::new(1.0, 1.0, 1.0, 0.08);
            let mut x = geser.x.rem_euclid(j);
            while x < w { draw_line(x, 0.0, x, h, 1.0, garis); x += j; }
            let mut y = geser.y.rem_euclid(j);
            while y < h { draw_line(0.0, y, w, y, 1.0, garis); y += j; }
        }
        for (i, o) in daftar.iter().enumerate() {
            let p = vec2(o.x, o.y) * zoom + geser;
            gambar(o, p, zoom, &logo);
            if pilih == Some(i) {
                let d = o.ukuran * zoom;
                draw_rectangle_lines(p.x - d / 2.0 - 4.0, p.y - d / 2.0 - 4.0, d + 8.0, d + 8.0, 4.0, ORANGE);
            }
        }

        let di_kanvas = !buka_setelan && sentuh.y > atas && sentuh.x > sisi && sentuh.x < w - sisi;
        if ketuk && di_kanvas {
            let dunia = (sentuh - geser) / zoom;
            let kena = daftar.iter().rposition(|o| (o.x - dunia.x).abs() < o.ukuran / 2.0 && (o.y - dunia.y).abs() < o.ukuran / 2.0);
            pilih = kena;
            if let Some(i) = kena { bebas = vec2(daftar[i].x, daftar[i].y); }
            seret = Some((sentuh, kena.is_some()));
        }
        if !is_mouse_button_down(MouseButton::Left) { seret = None; }
        if let Some((lama, objek)) = seret {
            let beda = sentuh - lama;
            match (objek, pilih) {
                (true, Some(i)) => {
                    bebas += beda / zoom;
                    let p = if s.snap { (bebas / 40.0).round() * 40.0 } else { bebas };
                    daftar[i].x = p.x; daftar[i].y = p.y;
                }
                _ => geser += beda,
            }
            seret = Some((sentuh, objek));
        }

        // Panel kiri: daftar objek
        let panel = Color::new(0.16, 0.17, 0.2, 1.0);
        draw_rectangle(0.0, atas, sisi, h, panel);
        draw_rectangle(w - sisi, atas, sisi, h, panel);
        let baris = u.min((h - atas) / 9.0);
        let r = |x: f32, i: usize, lebar: f32| Rect::new(x, atas + baris * i as f32, lebar, baris);
        let n = daftar.len();
        if halaman * 7 >= n { halaman = 0; }
        tombol(r(0.0, 0, sisi), "OBJEK", false);
        for (k, i) in (halaman * 7..n.min(halaman * 7 + 7)).enumerate() {
            let nama = format!("{} {}", if daftar[i].logo { "Sprite" } else { "Kotak" }, i + 1);
            if tombol(r(0.0, k + 1, sisi), &nama, pilih == Some(i)) && !buka_setelan { pilih = Some(i); }
        }
        if n > 7 && tombol(r(0.0, 8, sisi), "Lainnya >", false) { halaman += 1; }

        // Panel kanan: properti
        let kx = w - sisi;
        tombol(r(kx, 0, sisi), "PROPERTI", false);
        if let (Some(i), false) = (pilih, buka_setelan) {
            let o = &mut daftar[i];
            let angka = [("X", &mut o.x, 10.0), ("Y", &mut o.y, 10.0), ("Besar", &mut o.ukuran, 8.0),
                ("Laju X", &mut o.vx, 25.0), ("Laju Y", &mut o.vy, 25.0)];
            for (k, (nama, nilai, langkah)) in IntoIterator::into_iter(angka).enumerate() {
                if tombol(r(kx, k + 1, sisi * 0.22), "-", false) { *nilai -= langkah; }
                tombol(r(kx + sisi * 0.22, k + 1, sisi * 0.56), &format!("{} {:.0}", nama, *nilai), false);
                if tombol(r(kx + sisi * 0.78, k + 1, sisi * 0.22), "+", false) { *nilai += langkah; }
            }
            o.ukuran = o.ukuran.max(8.0);
            if tombol(r(kx, 6, sisi), MODE[o.mode], false) { o.mode = (o.mode + 1) % 3; }
            if tombol(r(kx, 7, sisi), "Ganti warna", false) { o.warna = (o.warna + 1) % 5; }
            if tombol(r(kx, 8, sisi), if o.logo { "Sprite: Logo" } else { "Sprite: -" }, o.logo) { o.logo = !o.logo; }
        }

        // Toolbar
        draw_rectangle(0.0, 0.0, w, atas, panel);
        let nama = ["Play", "+ Objek", "Salin", "Hapus", "Simpan", "Zoom -", "Zoom +", "Setelan"];
        let lebar = (atas * 2.4).min(w / nama.len() as f32);
        for (k, t) in nama.iter().enumerate() {
            if !tombol(Rect::new(lebar * k as f32, 0.0, lebar, atas), t, k == 0) { continue; }
            if k == 7 { buka_setelan = !buka_setelan; continue; }
            if buka_setelan { continue; }
            match k {
                0 => main_game = Some(daftar.clone()),
                1 => {
                    let p = (vec2(w, h) / 2.0 - geser) / zoom;
                    daftar.push(baru(p.x, p.y));
                    pilih = Some(daftar.len() - 1);
                }
                2 => if let Some(i) = pilih {
                    let mut o = daftar[i];
                    o.x += 40.0; o.y += 40.0;
                    daftar.push(o);
                    pilih = Some(daftar.len() - 1);
                },
                3 => if let Some(i) = pilih.take() { daftar.remove(i); },
                4 => { pesan = if simpan(&s, &daftar) { "Tersimpan" } else { "Gagal menyimpan" }; pesan_sampai = get_time() + 2.0; }
                5 => zoom = (zoom / 1.25).max(0.25),
                _ => zoom = (zoom * 1.25).min(4.0),
            }
        }

        if buka_setelan {
            let b = u.min(h / 8.0);
            let lb = (b * 8.0).min(w * 0.8);
            let (x, y) = ((w - lb) / 2.0, atas + b * 0.3);
            draw_rectangle(x - 10.0, y - 10.0, lb + 20.0, b * 6.0 + 20.0, BLACK);
            let br = |i: f32| Rect::new(x, y + b * i, lb, b);
            if tombol(Rect::new(x, y, lb * 0.2, b), "-", false) { s.skala = (s.skala - 0.1).max(0.5); }
            tombol(Rect::new(x + lb * 0.2, y, lb * 0.6, b), &format!("Besar UI {:.0}%", s.skala * 100.0), false);
            if tombol(Rect::new(x + lb * 0.8, y, lb * 0.2, b), "+", false) { s.skala = (s.skala + 0.1).min(2.0); }
            if tombol(br(1.0), "Tampilkan grid", s.grid) { s.grid = !s.grid; }
            if tombol(br(2.0), "Tempel ke grid", s.snap) { s.snap = !s.snap; }
            if tombol(br(3.0), "Tampilkan FPS", s.fps) { s.fps = !s.fps; }
            if tombol(br(4.0), "Pusatkan kamera", false) { geser = vec2(0.0, 0.0); zoom = 1.0; }
            if tombol(br(5.0), "Simpan & tutup", false) { simpan(&s, &daftar); buka_setelan = false; }
        }

        if s.fps { ukur_fps(awal, &mut rata, sisi + 10.0, h - 15.0, atas * 0.4); }
        if get_time() < pesan_sampai { draw_text(pesan, sisi + 10.0, atas * 1.6, atas * 0.5, GREEN); }
        next_frame().await;
    }
}
