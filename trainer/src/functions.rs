use burn::{
    prelude::*,
    tensor::{Device, Distribution},
};
use go_core::{NetConfig,Net};

pub fn new_board(size: usize) -> Net{
    let device = Device::default();
    let net = NetConfig::new()
        .with_size(9)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);
    net
}

pub fn data_train(){
    println!("datatrainwascalled");
}

pub fn self_train(){
    println!("selftrainwascalled");
}