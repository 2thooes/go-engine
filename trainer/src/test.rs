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
use crate::functions::{count_files_in_dir};

pub fn test(obj: &mut EngineStructs){
    let files_amount = count_files_in_dir("testing_data",obj.size);

    println!("{}",files_amount);

    //let mut samples: Vec<Sample> = Vec::new();
    //for file_ind in 1..=files_amount{
        
    //}
}