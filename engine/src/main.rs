use burn::{
    tensor::{Device},
};
use go_core::{NetConfig,Net};

use crate::structs::EngineStructs;

mod gtp;
mod structs;
mod showboard;
mod play;

fn main() {

    let device = Device::default();

    let mut obj = EngineStructs {
        net: NetConfig::new()
            .with_size(19)
            .with_in_channels(1)
            .with_channels(32)
            .init(&device),
        device,
        komi: 6.5,
        current_size: 19,
        board9: [[0; 9]; 9],
        board13: [[0; 13]; 13],
        board19: [[0; 19]; 19],
    };

    gtp::gtp_loop(&mut obj);
    
}
