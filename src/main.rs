use macroquad::prelude::*;

#[macroquad::main("MyGame")]
async fn main() {
    let mut y = screen_height() / 2.0;
    let mut x = screen_width() / 2.0;
    let speed = 200.0;

    let texture: Texture2D = load_texture("assets/character.png").await.unwrap();

    texture.set_filter(FilterMode::Nearest);

    loop {
        clear_background(BLACK);

        let dt = get_frame_time();

        if is_key_down(KeyCode::Left) {
            x -= speed * dt;
        }
        if is_key_down(KeyCode::Right) {
            x += speed * dt;
        }

        if is_key_down(KeyCode::Up) {
            y -= speed * dt;
        }
        if is_key_down(KeyCode::Down) {
            y += speed * dt;
        }

        draw_texture_ex(
            &texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(64.0, 64.0)),
                ..Default::default()
            },
        );

        next_frame().await
    }
}
