mod map_file;

use macroquad::prelude::*;
use map_file::MapFile;

struct Player {
    pos: IVec2,
}

const TILE_SIZE: f32 = 16.0;
const VIEWPORT_WIDTH_TILES: f32 = 5.0;

const COLORS: [Color; 3] = [RED, BLUE, GREEN];

#[macroquad::main("MyGame")]
async fn main() {
    let map_data = read_and_parse_file("assets/maps/map.json").await;

    let mut player = Player { pos: ivec2(1, 1) };

    let texture: Texture2D = load_texture("assets/character.png").await.unwrap();

    texture.set_filter(FilterMode::Nearest);

    loop {
        clear_background(BLACK);

        let direction = input_direction();

        match direction {
            Some(dir) => player.pos += dir,
            None => {}
        }

        let camera = build_camera(&player);

        set_camera(&camera);

        draw_map(&map_data);

        draw_texture(
            &texture,
            player.pos.x as f32 * TILE_SIZE,
            player.pos.y as f32 * TILE_SIZE,
            WHITE,
        );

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

fn draw_map(map: &MapFile) {
    for (index, value) in map.map.iter().enumerate() {
        let line = index / map.width;
        let column = index % map.width;

        let tile_x = column as f32 * TILE_SIZE;
        let tile_y = line as f32 * TILE_SIZE;

        draw_rectangle(
            tile_x,
            tile_y,
            TILE_SIZE,
            TILE_SIZE,
            COLORS[*value as usize],
        );
    }
}

fn input_direction() -> Option<IVec2> {
    if is_key_pressed(KeyCode::Left) {
        Some(ivec2(-1, 0))
    } else if is_key_pressed(KeyCode::Right) {
        Some(ivec2(1, 0))
    } else if is_key_pressed(KeyCode::Up) {
        Some(ivec2(0, -1))
    } else if is_key_pressed(KeyCode::Down) {
        Some(ivec2(0, 1))
    } else {
        None
    }
}

fn build_camera(player: &Player) -> Camera2D {
    let zoom_x = 2.0 / (TILE_SIZE * VIEWPORT_WIDTH_TILES);
    let zoom_y = zoom_x * (screen_width() / screen_height());

    Camera2D {
        target: player.pos.as_vec2() * TILE_SIZE + TILE_SIZE / 2.0,
        zoom: vec2(zoom_x, zoom_y),
        ..Default::default()
    }
}
