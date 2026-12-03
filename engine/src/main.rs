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
        board9_moves: vec![],
        board13_moves: vec![],
        board19_moves: vec![],
    };

    gtp::gtp_loop(&mut obj);
    
}
