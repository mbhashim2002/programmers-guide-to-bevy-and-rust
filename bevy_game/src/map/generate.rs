use bevy::prelude::*;
use bevy_procedural_tilemaps::prelude::*;

use crate::map::{
    assets::{load_assets, prepare_tilemap_handles},
    rules::build_world,
};

// -----------------  Configurable values ---------------------------
/// Modify these values to control the map size.
pub const GRID_X: u32 = 25;
pub const GRID_Y: u32 = 18;
// 25x18 grid means (25x18=)450 total tiles
// ------------------------------------------------------------------

const ASSETS_PATH: &str = "tile_layers";
const TILEMAP_FILE: &str = "tilemap.png";
/// size of a block in world units (in Bevy 2D, 1 pixel is 1 world unit)
pub const TILE_SIZE: f32 = 32.;
/// size of a grid node in world units
const NODE_SIZE: Vec3 = Vec3::new(TILE_SIZE, TILE_SIZE, 1.);

/// Controls size multiplier for sprites (Vec3::ONE means keep sprites at original size)
const ASSETS_SCALE: Vec3 = Vec3::ONE;
/// Number of z layers in the map, derived from the default terrain layers
const GRID_Z: u32 = 1;

pub fn map_pixel_dimensions() -> Vec2 {
    Vec2::new(TILE_SIZE * GRID_X as f32, TILE_SIZE * GRID_Y as f32)
}

/// sets up procedural generation engine
pub fn setup_generator(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    // 1. Rules Initialization - Get tile definitions and connection rules
    let (assets_definitions, models, socket_collection) = build_world();
    // creates constraint solver that WFC algorithm uses
    let rules = RulesBuilder::new_cartesian_3d(models, socket_collection)
        // Use ZForward as the up axis (rotation axis for models) since we are using Bevy in 2D
        .with_rotation_axis(Direction::ZForward)
        .build()
        .unwrap();

    // 2. Grid - Create 3D world space with wrapping behaviour (false, false, false)
    let grid = CartesianGrid::new_cartesian_3d(GRID_X, GRID_Y, GRID_Z, false, false, false);
    // (false, false, false) - Most games like Minecraft, Terraria (hard boundaries)
    // (true, true, false) - Classic Asteroids or Pac-Man (wraps left-right and up-down)
    // (true, true, true) - Advanced simulations with infinite-feeling 3D worlds

    // 3. Configuring the Algorithm - Set up WFC behaviour
    let gen_builder = GeneratorBuilder::new()
        .with_rules(rules)
        .with_grid(grid.clone())
        .with_rng(RngMode::RandomSeed) // same seed = same world every time
        .with_node_heuristic(NodeSelectionHeuristic::MinimumRemainingValue) // always pick most constrained cell (fewest valid tiles)
        .with_model_heuristic(ModelSelectionHeuristic::WeightedProbability); // pick tiles based on weights (higher weight = more likely)

    let generator = gen_builder.build().unwrap();

    // 4. Loading Assets - Load sprite atlas and convert to renderable assets
    let tilemap_handles =
        // loads sprite atlas from disk
        prepare_tilemap_handles(&asset_server, &mut atlas_layouts, ASSETS_PATH, TILEMAP_FILE);
    // converts sprite definitions into renderable assets
    let models_assets = load_assets(&tilemap_handles, assets_definitions);

    // 5. Spawning the Generator - Create entity with Transform and Nodes Spawner
    commands.spawn((
        // centers the world on screen
        Transform::from_translation(Vec3 {
            x: -TILE_SIZE * grid.size_x() as f32 / 2.,
            y: -TILE_SIZE * grid.size_y() as f32 / 2.,
            z: 0.,
        }),
        grid,
        generator,
        // NodesSpawner handles the actual tile creation
        // with_z_offset_from_y(true) setting uses Y coordinates for Z-layer positioning
        // tiles higher up on screen render in front, creating natural depth ordering (e.g., tree at Y=10 appears in front of rock at Y=5)
        NodesSpawner::new(models_assets, NODE_SIZE, ASSETS_SCALE).with_z_offset_from_y(true),
    ));
}
