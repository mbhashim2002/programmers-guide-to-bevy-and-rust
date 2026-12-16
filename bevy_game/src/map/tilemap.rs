use bevy::math::{URect, UVec2};

pub struct TilemapSprite {
    pub name: &'static str,

    // pixel co-ordinates of sprite inside the atlas (big image with all sprites)
    pub pixel_x: u32,
    pub pixel_y: u32,
}

pub struct TilemapDefinition {
    // how big each individual sprite is (in this case, 32x32 pixels)
    pub tile_width: u32,
    pub tile_height: u32,

    // total size of entire sprite atlas (big image containing all sprites)
    pub atlas_width: u32,
    pub atlas_height: u32,

    // List of all sprites in the atlas, each with its name and location
    pub sprites: &'static [TilemapSprite],
}

impl TilemapDefinition {
    // used by bevy for size calculations
    pub const fn tile_size(&self) -> UVec2 {
        UVec2::new(self.tile_width, self.tile_height)
    }

    // used by bevy to create texture atlas layout
    pub const fn atlas_size(&self) -> UVec2 {
        UVec2::new(self.atlas_width, self.atlas_height)
    }

    // helps find sprites by name
    pub fn sprite_index(&self, name: &str) -> Option<usize> {
        self.sprites.iter().position(|sprite| sprite.name == name)
    }

    // takes sprite index and calculates exact rectangular region in atlas that contains given sprite
    // uses URect to define boundaries which bevy's texture atlas system requires to know which part of atlas to display
    pub fn sprite_rect(&self, index: usize) -> URect {
        let sprite = &self.sprites[index];
        let min = UVec2::new(sprite.pixel_x, sprite.pixel_y);
        URect::from_corners(min, min + self.tile_size())
    }
}

pub const TILEMAP: TilemapDefinition = TilemapDefinition {
    tile_width: 32,
    tile_height: 32,
    atlas_width: 256,
    atlas_height: 320,
    sprites: &[TilemapSprite { name: "dirt", pixel_x: 128, pixel_y: 0 }],
};
