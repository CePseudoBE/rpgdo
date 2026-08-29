mod game_state;
mod map_file;
mod player;
mod script_engine;

use egui_macroquad::egui;
use game_state::GameState;
use macroquad::prelude::*;
use map_file::{Entity, MapFile};
use mlua::Thread;
use player::{Direction, MovementState, Player};
use script_engine::ScriptEngine;

const TILE_SIZE: f32 = 16.0;
const VIEWPORT_WIDTH_TILES: f32 = 5.0;

//const MOVE_DURATION: f32 = 0.2;

const COLORS: [Color; 3] = [RED, BLUE, GREEN];

#[macroquad::main("MyGame")]
async fn main() {
    let map_data = read_and_parse_file("assets/maps/map.json").await;

    let script_engine = ScriptEngine::new("scripts/".to_string()).expect("script engine");
    script_engine.run_script("lib.lua").await.expect("lib Lua");

    let mut player = Player::new(ivec2(1, 1));

    let texture: Texture2D = load_texture("assets/character.png").await.unwrap();

    texture.set_filter(FilterMode::Nearest);

    let mut game_state = GameState::Exploration;

    let mut current_thread: Option<Thread> = None;

    let mut move_duration = 0.2;

    loop {
        clear_background(BLACK);

        let dt = get_frame_time();

        let direction_input = input_direction();

        match &game_state {
            GameState::Exploration => {
                if input_interaction() {
                    if let Some(entity) =
                        find_entity_at(player.pos + player.facing.to_ivec2(), &map_data.entities)
                    {
                        current_thread = Some(
                            script_engine
                                .start_script(&entity.script)
                                .await
                                .expect("Erreur lua in script"),
                        );

                        advance_dialog(&mut game_state, &mut current_thread);
                    }
                }

                match &mut player.movement_state {
                    MovementState::Still => {
                        if let Some(dir) = direction_input {
                            player.facing = dir;
                            let conv_dir = dir.to_ivec2();
                            if !is_tile_collide(player.pos + conv_dir, &map_data)
                                && find_entity_at(player.pos + conv_dir, &map_data.entities)
                                    .is_none()
                            {
                                player.movement_state = MovementState::Moving {
                                    direction: conv_dir,
                                    progress: 0.0,
                                }
                            }
                        }
                    }
                    MovementState::Moving {
                        direction,
                        progress,
                    } => {
                        *progress += dt / move_duration;
                        if *progress >= 1.0 {
                            player.pos += *direction;
                            player.movement_state = MovementState::Still;
                        }
                    }
                }
            }
            GameState::InDialog { dialog: _ } => {
                if input_interaction() {
                    advance_dialog(&mut game_state, &mut current_thread);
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

        set_default_camera();

        egui_macroquad::ui(|egui_ctx| {
            egui::Window::new("Debug").show(egui_ctx, |ui| {
                ui.label(format!("FPS: {}", get_fps()));
                ui.separator();
                ui.label(format!("Position: {}, {}", player.pos.x, player.pos.y));
                ui.label(format!("Facing: {:?}", player.facing));
                ui.label(format!("Mouvement: {:?}", player.movement_state));
                ui.separator();
                ui.label(format!("État: {:?}", game_state));
                ui.label(format!("Script actif: {}", current_thread.is_some()));
                ui.add(egui::Slider::new(&mut move_duration, 0.05..=0.5).text("Durée du pas"));
            });
        });

        egui_macroquad::draw();

        if let GameState::InDialog { dialog } = &game_state {
            draw_text(dialog, 0.0, screen_height() - 40.0, 40.0, WHITE);
        }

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

fn input_interaction() -> bool {
    is_key_pressed(KeyCode::Space)
}

fn input_direction() -> Option<Direction> {
    if is_key_down(KeyCode::Left) {
        Some(Direction::Left)
    } else if is_key_down(KeyCode::Right) {
        Some(Direction::Right)
    } else if is_key_down(KeyCode::Up) {
        Some(Direction::Up)
    } else if is_key_down(KeyCode::Down) {
        Some(Direction::Down)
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

fn find_entity_at(pos: IVec2, entities: &[Entity]) -> Option<&Entity> {
    entities
        .iter()
        .find(|entity| entity.x == pos.x && entity.y == pos.y)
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

fn advance_dialog(game_state: &mut GameState, current_thread: &mut Option<Thread>) {
    if let Some(thread) = current_thread.as_ref() {
        if let Some(dialog) = resume_dialog(thread) {
            *game_state = GameState::InDialog { dialog }
        } else {
            *game_state = GameState::Exploration;
            *current_thread = None;
        }
    }
}

fn resume_dialog(thread: &Thread) -> Option<String> {
    thread
        .resume::<Option<String>>(())
        .expect("Panic at resuming thread")
}
