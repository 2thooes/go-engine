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

    let mut obj = EngineStructs::default();

    gtp::gtp_loop(&mut obj);
    
}
