use burn::{
    tensor::{Device},
};
use go_core::{NetConfig,Net};
use std::io;

mod gtp;

struct Board9{
    komi:f32,
    cells:[[u8;9];9],
}
struct Board13{
    komi:f32,
    cells:[[u8;13];13],
}
struct Board19{
    komi:f32,
    cells:[[u8;19];19],
}

fn main() {
    let device = Device::default();
    let mut neural_network:Net = NetConfig::new()
        .with_size(19)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);

    let board9:Board9 = Board9{
        komi:7.5,
        cells: [[0;9];9]
    };
    let board13:Board13 = Board13{
        komi:7.5,
        cells: [[0;13];13]
    };
    let board19:Board19 = Board19{
        komi:7.5,
        cells: [[0;19];19]
    };

    let current_size = 19;

    gtp::gtp_loop();
    
}
