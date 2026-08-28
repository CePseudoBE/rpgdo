mod map_file;
mod script_engine;

use macroquad::prelude::*;
use map_file::{Entity, MapFile};
use script_engine::ScriptEngine;

struct Player {
    pos: IVec2,
    movement_state: MovementState,
}

enum MovementState {
    Still,
    Moving { direction: IVec2, progress: f32 },
}

const TILE_SIZE: f32 = 16.0;
const VIEWPORT_WIDTH_TILES: f32 = 5.0;

const COLORS: [Color; 3] = [RED, BLUE, GREEN];

#[macroquad::main("MyGame")]
async fn main() {
    let map_data = read_and_parse_file("assets/maps/map.json").await;

    let script_engine = ScriptEngine::new("scripts/".to_string()).expect("script engine");

    let mut player = Player {
        pos: ivec2(1, 1),
        movement_state: MovementState::Still,
    };

    let texture: Texture2D = load_texture("assets/character.png").await.unwrap();

    texture.set_filter(FilterMode::Nearest);

    script_engine
        .run_script("test.lua")
        .await
        .expect("Erreur lua in main");

    loop {
        clear_background(BLACK);

        let dt = get_frame_time();

        let direction_input = input_direction();

        match &mut player.movement_state {
            MovementState::Still => {
                if let Some(dir) = direction_input {
                    let is_blocked = is_tile_collide(player.pos + dir, &map_data);
                    let is_entity_blocked =
                        is_entities_collide(player.pos + dir, &map_data.entities);
                    if !is_blocked && !is_entity_blocked {
                        player.movement_state = MovementState::Moving {
                            direction: dir,
                            progress: 0.0,
                        }
                    }
                };
            }
            MovementState::Moving {
                direction,
                progress,
            } => {
                *progress += dt / 0.2;
                if *progress >= 1.0 {
                    player.pos += *direction;
                    player.movement_state = MovementState::Still;
                }
            }
        }

        let display_pos = match player.movement_state {
            MovementState::Moving {
                direction,
                progress,
            } => player.pos.as_vec2() + direction.as_vec2() * progress,
            MovementState::Still => player.pos.as_vec2(),
        };

        let camera = build_camera(display_pos);

        set_camera(&camera);

        draw_map(&map_data);

        draw_entities(&map_data.entities, &texture);

        draw_texture(
            &texture,
            display_pos.x * TILE_SIZE,
            display_pos.y * TILE_SIZE,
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
    if is_key_down(KeyCode::Left) {
        Some(ivec2(-1, 0))
    } else if is_key_down(KeyCode::Right) {
        Some(ivec2(1, 0))
    } else if is_key_down(KeyCode::Up) {
        Some(ivec2(0, -1))
    } else if is_key_down(KeyCode::Down) {
        Some(ivec2(0, 1))
    } else {
        None
    }
}

fn build_camera(pos: Vec2) -> Camera2D {
    let zoom_x = 2.0 / (TILE_SIZE * VIEWPORT_WIDTH_TILES);
    let zoom_y = zoom_x * (screen_width() / screen_height());

    Camera2D {
        target: pos * TILE_SIZE + TILE_SIZE / 2.0,
        zoom: vec2(zoom_x, zoom_y),
        ..Default::default()
    }
}

fn is_tile_collide(pos: IVec2, map: &MapFile) -> bool {
    if pos.x < 0 || pos.x >= map.width as i32 {
        return true;
    }
    if pos.y < 0 || pos.y >= map.height as i32 {
        return true;
    }
    let index = pos.y as usize * map.width + pos.x as usize;

    match map.map.get(index) {
        Some(value) => *value == 1,
        None => true,
    }
}

fn is_entities_collide(pos: IVec2, entities: &[Entity]) -> bool {
    for entity in entities {
        let entity_pos = ivec2(entity.x, entity.y);
        if pos == entity_pos {
            return true;
        }
    }

    false
}

fn draw_entities(entities: &[Entity], texture: &Texture2D) {
    for entity in entities {
        draw_texture(
            texture,
            entity.x as f32 * TILE_SIZE,
            entity.y as f32 * TILE_SIZE,
            WHITE,
        );
    }
}
