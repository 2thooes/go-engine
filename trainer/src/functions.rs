use burn::{
    //prelude::*,
    tensor::{Device, /*Distribution*/},
    prelude::*,
};
use go_core::{NetConfig,Net,EngineStructs,tensor_prep::{get_net_input,get_policy_output,get_value_output}};
//use std::path::Path;
use burn_store::{BurnpackStore, ModuleSnapshot};
use std::path::PathBuf;
use sgf_parse::go::{parse, Move, Prop};
use std::{error::Error, fs};

pub struct Sample {
    pub planes: Vec<f32>,    // has length of C * size^2
    pub policy: usize, // from 0 to Size^2 is move, if size^2 pass
    pub value: f32,          
}
pub fn new_board(size: usize, device: Device) -> Net{
    let net = NetConfig::new()
        .with_size(size)
        .with_in_channels(12)
        .with_channels(32)
        .init(&device);
    net
}

fn save_weight(obj: &mut EngineStructs){
    let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",obj.size,obj.size));
    obj.net.clone().save_into(&mut store);
}

fn load_weight(obj: &mut EngineStructs){
    let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",obj.size,obj.size));
    obj.net = new_board(obj.size as usize, obj.device.clone());
    obj.net.load_from(&mut store).expect("не удалось загрузить из BurnpackStore");
}

pub fn data_train(obj: &mut EngineStructs){
    let device = Device::default();
    let file_path = PathBuf::from(format!("weights/net_{}x{}.bpk", obj.size, obj.size));
    println!("{}",file_path.display());
    if file_path.is_file() {//if file exists, we will download the weights to our model
        load_weight(obj);
    } else { //if file does not exists, we will create it and save the weights
        save_weight(obj);
    }

    //counts amount of the files
    let mut files_amount = 0;
    if let Ok(entries) = fs::read_dir(format!("training_data/{}x{}",obj.size,obj.size)) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    let file_path = entry.path();
                    files_amount += 1;
                }
            }
        }
    }

    let mut samples: Vec<Sample> = Vec::new();
    for file_ind in 1..=files_amount{
        let mut is_black_won = true; 
        let turns = game_data_from_sgf(obj,&mut is_black_won,file_ind);

        if(is_black_won){
            println!("black won");
        }
        else{
            println!("white won");
        }
        
        match turns{
            Ok(res) => {
                let moves: Vec<(String, u8, u8)> = res
                    .into_iter()
                    .map(|(s, a, b)| (s.to_string(), a, b))
                    .collect();
                for i in moves{
                    let input: Vec<f32> = get_net_input(obj);
                    let target_policy: usize = get_policy_output(i.1,i.2,obj.size);
                    let target_value: f32 = get_value_output(is_black_won,obj);

                    let sample = Sample{
                        planes: input,
                        policy: target_policy,
                        value: target_value};

                    samples.push(sample);

                    obj.make_move(i.1, i.2, &i.0);
                    if file_ind % 10 == 0 {
                        println!("Games data collected, learning time");
                    }
                }
            }
            _ => println!("Error"),
        }
    }
}

pub fn self_train(obj: & EngineStructs){
    println!("selftrainwascalled");
}

fn game_data_from_sgf(obj: &EngineStructs,is_black_won: &mut bool, id: u32) -> Result<Vec<(String,u8,u8)>, Box<dyn Error>> {
    let text = fs::read_to_string(format!("training_data/{}x{}/{}.sgf",obj.size,obj.size,id))?;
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