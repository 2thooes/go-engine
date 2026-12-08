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

use crate::functions::{self, game_data_from_sgf, load_weight, save_weight};
use crate::samples::{Sample,Samples};

//counts amount of the files
fn count_files_in_dir(dir_name: &str,size:usize) -> u32{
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

pub fn data_train(obj: &mut EngineStructs){
    let device = Device::default();
    let file_path = PathBuf::from(format!("weights/net_{}x{}.bpk", obj.size, obj.size));
    //println!("{}",file_path.display());
    if file_path.is_file() {//if file exists, we will download the weights to our model
        functions::load_weight(obj);
    } else { //if file does not exists, we will create it and save the weights
        functions::save_weight(obj);
    }

    
    let files_amount = count_files_in_dir("training_data",obj.size);

    let mut samples: Samples = Default::default();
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

                    samples.put(sample);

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
