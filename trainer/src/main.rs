// trainer/src/main.rs
use burn::backend::{Autodiff, NdArray};
use go_core::{Net, NetConfig};

type TrainBackend = Autodiff<NdArray>;

fn main() {
    let device = Default::default();
    let model: Net<TrainBackend> = NetConfig::new()
        .with_channels(32)
        .with_size(9)
        .init(&device);

    let _ = model;
}