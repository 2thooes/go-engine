use burn::{
    prelude::*,
    tensor::{Device, Distribution},
};
use go_core::{NetConfig,Net};
use std::path::Path;
use burn_store::{BurnpackStore, ModuleSnapshot};

pub fn new_board(size: usize) -> Net{
    let device = Device::default();
    let net = NetConfig::new()
        .with_size(9)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);
    net
}

pub fn data_train(size:usize,mut neural_network:&mut Net){
    println!("datatrainwascalled");
    let file_path = Path::new("weights/net_9x9.sgf");

    if file_path.is_file() {
        println!("Это существующий файл");
    } else {
        println!("Файл не существует");
        let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",size,size));
        neural_network.clone().save_into(&mut store);
    }
}

pub fn self_train(){
    println!("selftrainwascalled");
}

