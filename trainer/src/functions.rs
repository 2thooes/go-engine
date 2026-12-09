use burn::{
    //prelude::*,
    tensor::Device,
};
use go_core::{NetConfig,Net,EngineStructs,tensor_prep::{get_net_input,get_policy_output,get_value_output}};
//use std::path::Path;
use burn_store::{BurnpackStore, ModuleSnapshot};
use sgf_parse::go::{parse, Move, Prop};
use std::{error::Error, fs};

pub fn new_board(size: usize, device: Device) -> Net{
    let net = NetConfig::new()
        .with_size(size)
        .with_in_channels(12)
        .with_channels(32)
        .init(&device);
    net
}

pub fn save_weight(obj: &mut EngineStructs) {
    let path = format!("weights/net_{}x{}.bpk", obj.size, obj.size);
    std::fs::create_dir_all("weights").expect("failed to create weights dir");
    let _ = std::fs::remove_file(&path);

    let mut store = BurnpackStore::from_file(path);
    obj.net
        .clone()
        .save_into(&mut store)
        .expect("failed to save weights");
}

pub fn load_weight(obj: &mut EngineStructs){
    let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",obj.size,obj.size));
    obj.net = new_board(obj.size as usize, obj.device.clone());
    obj.net.load_from(&mut store).expect("cannot load from BurnpackStore");
}

//counts amount of the files
pub fn count_files_in_dir(dir_name: &str,size:usize) -> u32{
    let mut files_amount = 0;
    if let Ok(entries) = fs::read_dir(format!("{}/{}x{}",dir_name,size,size)) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    let file_path = entry.path();
                    files_amount += 1;
                }
            }
        }
    }
    files_amount
}

pub fn game_data_from_sgf(obj: &EngineStructs,is_black_won: &mut bool, id: u32,folder: &str) -> Result<Vec<(String,u8,u8)>, Box<dyn Error>> {
    let text = fs::read_to_string(format!("{}/{}x{}/{}.sgf",folder,obj.size,obj.size,id))?;
    let collection = parse(&text)?;

    let mut result: Option<bool> = None;

    let mut moves:Vec<(String,u8,u8)> = vec![];
    for game_tree in &collection {
        for node in game_tree.main_variation() {
            for prop in node.properties() {
                match prop {
                    Prop::B(Move::Move(p)) => moves.push(("B".to_string(),p.x,p.y)),
                    Prop::W(Move::Move(p)) => moves.push(("W".to_string(),p.x,p.y)),
                    Prop::B(Move::Pass) => moves.push(("B".to_string(),99,99)),
                    Prop::W(Move::Pass) => moves.push(("W".to_string(),99,99)),
                    Prop::RE(re) => {
                        let r = re.text.trim().to_uppercase();
                        if r.starts_with('B') {
                            result = Some(true);
                        } else if r.starts_with('W') {
                            result = Some(false);
                        }
                        // "0", "Draw", "?" or empty return result = None
                    }
                    _ => {}
                }
            }
        }
    }
    *is_black_won = result.ok_or_else(|| format!("sgf {id}: no winner in RE"))?;
    Ok(moves)
}

