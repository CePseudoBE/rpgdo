mod map_file;

use macroquad::prelude::*;
use map_file::MapFile;

struct Player {
    pos: Vec2,
    speed: f32,
}

#[macroquad::main("MyGame")]
async fn main() {
    const TILE_SIZE: f32 = 16.0;

    let map_data = read_and_parse_file("assets/maps/map.json").await;

    let mut player = Player {
        pos: vec2(TILE_SIZE / 2.0, TILE_SIZE / 2.0),
        speed: 200.0,
    };

    let colors: [Color; 3] = [RED, BLUE, GREEN];

    let texture: Texture2D = load_texture("assets/character.png").await.unwrap();

    texture.set_filter(FilterMode::Nearest);

    let world_width = map_data.width as f32 * TILE_SIZE;
    let world_height = map_data.height as f32 * TILE_SIZE;

    let zoom_x = 2.0 / world_width;
    let zoom_y = 2.0 / world_height;

    let mut camera = Camera2D {
        target: player.pos,
        zoom: vec2(zoom_x, zoom_y * (screen_width() / screen_height())),
        ..Default::default()
    };

    loop {
        clear_background(BLACK);

        let dt = get_frame_time();

        if is_key_down(KeyCode::Left) {
            player.pos.x -= player.speed * dt;
        }
        if is_key_down(KeyCode::Right) {
            player.pos.x += player.speed * dt;
        }

        if is_key_down(KeyCode::Up) {
            player.pos.y -= player.speed * dt;
        }
        if is_key_down(KeyCode::Down) {
            player.pos.y += player.speed * dt;
        }

        camera.target = player.pos;

        camera.zoom = vec2(zoom_x, zoom_y * (screen_width() / screen_height()));

        set_camera(&camera);

        for (index, value) in map_data.map.iter().enumerate() {
            let line = index / map_data.width;
            let column = index % map_data.width;

            let tile_x = column as f32 * TILE_SIZE;
            let tile_y = line as f32 * TILE_SIZE;

            draw_rectangle(
                tile_x,
                tile_y,
                TILE_SIZE,
                TILE_SIZE,
                colors[*value as usize],
            );
        }

        draw_texture(&texture, player.pos.x, player.pos.y, WHITE);

        next_frame().await
    }
}

async fn read_and_parse_file(path: &str) -> MapFile {
    let json_content = load_string(path)
        .await
        .expect("CRASH : Le fichier n'a pas pu être lu par Macroquad (vérifiez le chemin)");

    serde_json::from_str(&json_content)
        .expect("CRASH : Le contenu lue n'est pas un JSON valide pour MapFile")
}
