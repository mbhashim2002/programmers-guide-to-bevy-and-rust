use bevy_procedural_tilemaps::prelude::*;

pub struct TerrainSockets {
    pub dirt: DirtLayerSockets,
}

pub struct DirtLayerSockets {
    // layers are to separate rule cram concerns (water can be above grass without touching it)
    pub layer_up: Socket,   // What can sit on top of dirt
    pub layer_down: Socket, // What dirt can sit on
    pub material: Socket,   // What dirt connects to horizontally
}

/// takes a SocketCollection and creates all our socket instances
pub fn create_sockets(socket_collection: &mut SocketCollection) -> TerrainSockets {
    // helper that calls socket_collection.create() to generate unique socket IDs
    // Each socket gets a unique identifier that the WFC algorithm uses to track compatibility rules
    let mut new_socket = || -> Socket { socket_collection.create() };

    let sockets = TerrainSockets {
        dirt: DirtLayerSockets {
            layer_up: new_socket(),
            layer_down: new_socket(),
            material: new_socket(),
        },
    };
    sockets
}
