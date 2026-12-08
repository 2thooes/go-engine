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

pub fn test(obj: &mut EngineStructs){
    let mut files_amount = 0;
    if let Ok(entries) = fs::read_dir(format!("testing_data/{}x{}",obj.size,obj.size)) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    let file_path = entry.path();
                    files_amount += 1;
                }
            }
        }
    }

    println!("{}",files_amount);

    //let mut samples: Vec<Sample> = Vec::new();
    //for file_ind in 1..=files_amount{
        
    //}
}