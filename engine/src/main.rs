use burn::{
    tensor::{Device},
};
use go_core::{Net, NetConfig,EngineStructs};

mod gtp;
mod showboard;
mod play;

fn main() {

    let device = Device::default();

    let mut obj = EngineStructs::default();
    
    gtp::gtp_loop(&mut obj);
    
}
