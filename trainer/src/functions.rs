use burn::{
    //prelude::*,
    tensor::{Device, /*Distribution*/},
    prelude::*,
};
use go_core::{NetConfig,Net,EngineStructs,get_net_input,make_move};
//use std::path::Path;
use burn_store::{BurnpackStore, ModuleSnapshot};
use std::path::PathBuf;
use sgf_parse::go::{parse, Move, Prop};
use std::{error::Error, fs};

pub fn new_board(size: usize, device: Device) -> Net{
    let net = NetConfig::new()
        .with_size(size)
        .with_in_channels(11)
        .with_channels(32)
        .init(&device);
    net
}

pub fn data_train(obj: &mut EngineStructs){
    let device = Device::default();
    let file_path = PathBuf::from(format!("weights/net_{}x{}.bpk", obj.current_size, obj.current_size));
    println!("{}",file_path.display());
    if file_path.is_file() {//if file exists, we will download the weights to our model
        let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",obj.current_size,obj.current_size));
        obj.net = new_board(obj.current_size as usize, obj.device.clone());
        obj.net.load_from(&mut store).expect("не удалось загрузить из BurnpackStore");
    } else { //if file does not exists, we will create it and save the weights
        let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",obj.current_size,obj.current_size));
        obj.net.clone().save_into(&mut store);
    }
    println!("{}",obj.net);
    let mut data: Vec<Tensor<4>> = Vec::new();
    let result = game_data_from_sgf(obj,1);
    
    match result{
        Ok(res) => {
            //println!("{:?}",res);
            let moves: Vec<(String, u8, u8)> = res
                .into_iter()
                .map(|(s, a, b)| (s.to_string(), a, b))
                .collect();
            for i in moves{
                make_move(obj, i.1, i.2, &i.0);
                println!("{},{}",i.1,i.2);
                data.push(get_net_input(obj));
            }
        }
        _ => println!("Error"),
    }
}

pub fn self_train(obj: & EngineStructs){
    println!("selftrainwascalled");
}

fn game_data_from_sgf(obj: &EngineStructs, id: u32) -> Result<Vec<(&str,u8,u8)>, Box<dyn Error>> {
    let text = fs::read_to_string(format!("training_data/{}x{}/{}.sgf",obj.current_size,obj.current_size,id))?;
    let collection = parse(&text)?;
    let mut moves:Vec<(&str,u8,u8)> = vec![];
    for game_tree in &collection {
        for node in game_tree.main_variation() {
            for prop in node.properties() {
                match prop {
                    Prop::B(Move::Move(p)) => moves.push(("B",p.x,p.y)),
                    Prop::W(Move::Move(p)) => moves.push(("W",p.x,p.y)),
                    Prop::B(Move::Pass) => moves.push(("B",99,99)),
                    Prop::W(Move::Pass) => moves.push(("W",99,99)),
                    _ => {}
                }
            }
        }
    }
    Ok(moves)
}