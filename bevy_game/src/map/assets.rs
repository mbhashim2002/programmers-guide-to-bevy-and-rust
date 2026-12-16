use crate::map::tilemap::TILEMAP;
use bevy::{prelude::*, sprite::Anchor};
use bevy_procedural_tilemaps::prelude::*;

#[derive(Clone)]
pub struct SpawnableAsset {
    // Name of the sprite inside our tilemap atlas
    sprite_name: &'static str,
    // Offset in grid coordinates (for multi-tile objects, specify offset for each tile)
    grid_offset: GridDelta,
    // Offset in world coordinates (fine positioning of the sprite within it's tile)
    offset: Vec3,
    // Function to add custom components (like collision, physics, etc.)
    components_spawner: fn(&mut EntityCommands),
}

impl SpawnableAsset {
    pub fn new(sprite_name: &'static str) -> Self {
        Self {
            sprite_name,
            grid_offset: GridDelta { dx: 0, dy: 0, dz: 0 },
            offset: Vec3::ZERO,
            components_spawner: |_| {}, // Default: no extra components
        }
    }

    pub fn with_grid_offset(mut self, offset: GridDelta) -> Self {
        self.grid_offset = offset;
        self
    }
}

/// Container that holds our loaded atlas and layout data
#[derive(Clone)]
pub struct TilemapHandles {
    // points to our loaded sprite sheet file
    pub image: Handle<Image>,

    // point to the atlas layout bevy uses to know how to slice above image into individual sprites
    pub layout: Handle<TextureAtlasLayout>,
}

impl TilemapHandles {
    // creates ready-to-render Sprite by combining the image and layout with a specific index
    // e.g. if dirt tile is at index 0, calling this gives Sprite configured to display just the dirt tile from atlas
    pub fn sprite(&self, atlas_index: usize) -> Sprite {
        Sprite::from_atlas_image(
            self.image.clone(),
            TextureAtlas::from(self.layout.clone()).with_index(atlas_index),
        )
    }
}

/// Loads the atlas image from disk and creates the texture atlas layout defining each sprite’s rectangular region
pub fn prepare_tilemap_handles(
    asset_server: &Res<AssetServer>,
    atlas_layouts: &mut ResMut<Assets<TextureAtlasLayout>>,
    assets_directory: &str,
    tilemap_file: &str,
) -> TilemapHandles {
    let image = asset_server.load::<Image>(format!("{assets_directory}/{tilemap_file}"));

    // create empty layout that matches our 256x320 atlas
    let mut layout = TextureAtlasLayout::new_empty(TILEMAP.atlas_size());

    // register each sprite's coordinates and add them to layout
    for index in 0..TILEMAP.sprites.len() {
        layout.add_texture(TILEMAP.sprite_rect(index));
    }

    // add layout to bevy's asset system
    let layout = atlas_layouts.add(layout);

    TilemapHandles { image, layout }
}

/// Converts sprite names into Sprite data structures ready for rendering
pub fn load_assets(
    tilemap_handles: &TilemapHandles,
    assets_definitions: Vec<Vec<SpawnableAsset>>,
) -> ModelsAssets<Sprite> {
    let mut models_assets = ModelsAssets::<Sprite>::new();

    // for each type of tile (dirt, tree, etc.)...
    for (model_index, assets) in assets_definitions.into_iter().enumerate() {
        // for each sprite that tile needs (e.g. tree needs 4 sprites)...
        for asset_def in assets {
            // e.g. SpawnableAsset { sprite_name: "dirt", ... }
            let SpawnableAsset { sprite_name, grid_offset, offset, components_spawner } = asset_def;
            // for sprite_name 'dirt', TILEMAP gives Index 0 i.e. 'dirt' is the first Sprite in it
            let Some(atlas_index) = TILEMAP.sprite_index(sprite_name) else {
                panic!("Unknown atlas sprite '{}'", sprite_name)
            };

            models_assets.add(
                model_index,
                ModelAsset {
                    assets_bundle: tilemap_handles.sprite(atlas_index), // e.g. for 'dirt', give sprite for index 0
                    spawn_commands: components_spawner,
                    grid_offset,
                    world_offset: offset,
                },
            );
        }
    }
    models_assets
}
