use burn::{
    prelude::*,
    tensor::{Device, Distribution},
};
use go_core::{NetConfig,Net};
use std::path::Path;
use burn_store::{BurnpackStore, ModuleSnapshot};
use std::path::PathBuf;
use sgf_parse::go::{parse, Move, Prop};
use std::{error::Error, fs};

pub fn new_board(size: usize) -> Net{
    let device = Device::default();
    let net = NetConfig::new()
        .with_size(size)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);
    net
}

pub fn data_train(mut size:&mut usize,mut neural_network:&mut Net){
    let device = Device::default();
    let file_path = PathBuf::from(format!("weights/net_{}x{}.bpk", size, size));
    println!("{}",file_path.display());
    if file_path.is_file() {//if file exists, we will download the weights to our model
        let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",size,size));
        *neural_network = NetConfig::new().init(&device);
        neural_network.load_from(&mut store).expect("не удалось загрузить из BurnpackStore");
    } else { //if file does not exists, we will create it and save the weights
        let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",size,size));
        neural_network.clone().save_into(&mut store);
    }
    println!("{}",neural_network);
    let result = sgf_train(size,neural_network);
    match result{
        Ok(()) => println!("ok"),
        _ => println!("Error"),
    }
}

pub fn self_train(){
    println!("selftrainwascalled");
}

fn sgf_train(size: &usize,mut neural_network: &mut Net) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(format!("training_data/{}x{}/1.sgf",size,size))?;
    let collection = parse(&text)?;

    for game_tree in &collection {
        for node in game_tree.main_variation() {
            for prop in node.properties() {
                match prop {
                    Prop::B(Move::Move(p)) => println!("B: ({}, {})", p.x, p.y),
                    Prop::W(Move::Move(p)) => println!("W: ({}, {})", p.x, p.y),
                    Prop::B(Move::Pass) => println!("B: pass"),
                    Prop::W(Move::Pass) => println!("W: pass"),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}