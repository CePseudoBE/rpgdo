use macroquad::prelude::*;

#[macroquad::main("MyGame")]
async fn main() {
    let mut y = screen_height() / 2.0;
    let mut x = screen_width() / 2.0;
    let speed = 200.0;

    const MAP_WIDTH: usize = 10;
    const MAP_HEIGHT: usize = 8;
    const TILE_SIZE: f32 = 16.0;

    #[rustfmt::skip]
    let map: Vec<u32> = vec![
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        1, 0, 0, 2, 2, 0, 0, 0, 0, 1,
        1, 0, 0, 2, 2, 0, 0, 0, 0, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        1, 0, 0, 0, 0, 0, 2, 0, 0, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ];

    let colors: [Color; 3] = [RED, BLUE, GREEN];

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

        for (index, value) in map.iter().enumerate() {
            let tile_y = index / MAP_WIDTH * TILE_SIZE as usize;
            let tile_x = index % MAP_WIDTH * TILE_SIZE as usize;

            draw_rectangle(
                tile_y as f32,
                tile_x as f32,
                TILE_SIZE,
                TILE_SIZE,
                colors[*value as usize],
            );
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
