
use go_core::{EngineStructs};

mod gtp;
mod showboard;
mod play;

fn main() {

    let mut obj = EngineStructs::default();
    
    gtp::gtp_loop(&mut obj);
    
}
