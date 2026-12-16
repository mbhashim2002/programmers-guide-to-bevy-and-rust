use crate::map::assets::SpawnableAsset;
use bevy_procedural_tilemaps::prelude::*;

/// Utility wrapper that ensures model declarations and their asset bindings stay aligned.
pub struct TerrainModelBuilder {
    pub models: ModelCollection<Cartesian3D>, // what the WFC algorithm sees
    pub assets: Vec<Vec<SpawnableAsset>>,     // the sprites for the respective model
}

impl TerrainModelBuilder {
    // creates an empty builder to start with
    pub fn new() -> Self {
        Self { models: ModelCollection::new(), assets: Vec::new() }
    }

    // creates both a socket definition and the corresponding sprites,
    // then adds them to their respective collections at the same index
    pub fn create_model<T>(
        // T required to pass in different types of socket definitions (e.g. single-socket tiles, multi-socket tiles)
        &mut self,
        template: T,
        assets: Vec<SpawnableAsset>,
    ) -> &mut Model<Cartesian3D>
    where
        // trait bound which specifies what capabilities the generic type T must have
        // Into is Rust keyword to specify that the type knows how to transform itself into the given type
        // e.g. how string can be converted to number, or how socket definitions can be converted into model templates
        // "T must be able to convert itself into a ModelTemplate<Cartesian3D> (a 3D model template)"
        T: Into<ModelTemplate<Cartesian3D>>,
    {
        let model_ref = self.models.create(template);
        self.assets.push(assets);
        model_ref
    }

    // splits the builder back into separate collections when done building,
    // so assets can go to renderer and models can go to WFC generator
    pub fn into_parts(self) -> (Vec<Vec<SpawnableAsset>>, ModelCollection<Cartesian3D>) {
        (self.assets, self.models)
    }
}
