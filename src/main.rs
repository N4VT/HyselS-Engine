use macroquad::prelude::*;

struct Peluru {
    pos: Vec2,
    vel: Vec2,
}

fn tambah(daftar: &mut Vec<Peluru>, jumlah: usize) {
    for _ in 0..jumlah {
        daftar.push(Peluru {
            pos: vec2(screen_width() / 2.0, screen_height() / 2.0),
            vel: vec2(rand::gen_range(-300.0, 300.0), rand::gen_range(-300.0, 300.0)),
        });
    }
}

#[macroquad::main("HyselS")]
async fn main() {
    let mut daftar: Vec<Peluru> = Vec::with_capacity(20_000);

    loop {
        clear_background(BLACK);
        let dt = get_frame_time().min(0.05);
        let (w, h) = (screen_width(), screen_height());

        if is_mouse_button_pressed(MouseButton::Left) {
            tambah(&mut daftar, 500);
        }

        for p in daftar.iter_mut() {
            p.pos += p.vel * dt;
            if p.pos.x < 0.0 || p.pos.x > w {
                p.vel.x = -p.vel.x;
                p.pos.x = p.pos.x.max(0.0).min(w);
            }
            if p.pos.y < 0.0 || p.pos.y > h {
                p.vel.y = -p.vel.y;
                p.pos.y = p.pos.y.max(0.0).min(h);
            }
            draw_rectangle(p.pos.x, p.pos.y, 6.0, 6.0, YELLOW);
        }

        let teks = format!("FPS: {}  Objek: {}", get_fps(), daftar.len());
        draw_text(&teks, 20.0, h * 0.08, h * 0.05, WHITE);

        next_frame().await;
    }
}
