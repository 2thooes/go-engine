
use go_core::{EngineStructs,weights};

mod gtp;
mod showboard;
mod play;
mod genmove;

fn main() {

    let mut obj = EngineStructs::default();
    let _ = weights::load_weight(&mut obj);
    gtp::gtp_loop(&mut obj);
    
}
