use burn::{
    prelude::*,
    tensor::{Device, Distribution},
};
use go_core::{NetConfig,Net};
use std::path::Path;
use burn_store::{BurnpackStore, ModuleSnapshot};
use std::path::PathBuf;

pub fn new_board(size: usize) -> Net{
    let device = Device::default();
    let net = NetConfig::new()
        .with_size(9)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);
    net
}

pub fn data_train(mut size:&mut usize,mut neural_network:&mut Net){
    println!("{}",size);
    let device = Device::default();
    let file_path = PathBuf::from(format!("weights/net_{}x{}.bpk", size, size));
    println!("{}",file_path.display());
    if file_path.is_file() {//if file exists, we will download the weights to our model
        println!("Это существующий файл");
        let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",size,size));
        *neural_network = NetConfig::new().init(&device);
        neural_network.load_from(&mut store).expect("не удалось загрузить из BurnpackStore");
    } else { //if file does not exists, we will create it and save the weights
        let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",size,size));
        neural_network.clone().save_into(&mut store);
    }
    println!("{}",neural_network);
}

pub fn self_train(){
    println!("selftrainwascalled");
}

