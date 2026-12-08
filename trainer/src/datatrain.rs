use burn::{
    tensor::{Device},
    prelude::*,
};
use go_core::{NetConfig,Net,EngineStructs,tensor_prep::{get_net_input,get_policy_output,get_value_output}};
//use std::path::Path;
use burn_store::{BurnpackStore};
use burn::optim::{GradientsParams, ModuleOptimizer, Optimizer,AdamConfig};
use std::path::PathBuf;
use sgf_parse::go::{parse, Move, Prop};

use crate::functions::{self, game_data_from_sgf, load_weight, save_weight, count_files_in_dir};
use crate::samples::{Sample,Samples};

pub fn data_train(obj: &mut EngineStructs){
    //let device = Device::default();
    let mut optim = AdamConfig::new().init(); // API?
    
    let file_path = PathBuf::from(format!("weights/net_{}x{}.bpk", obj.size, obj.size));
    //println!("{}",file_path.display());
    if file_path.is_file() {//if file exists, we will download the weights to our model
        functions::load_weight(obj);
    } else { //if file does not exists, we will create it and save the weights
        functions::save_weight(obj);
    }
    let mut net = obj.net.clone();
    
    let files_amount = count_files_in_dir("training_data",obj.size);

    let mut samples: Samples = Default::default();
    for file_ind in 1..=files_amount{
        obj.clear();
        let mut is_black_won = true; 
        let turns = game_data_from_sgf(obj,&mut is_black_won,file_ind);

        if is_black_won{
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
                    
                }
            }
            _ => println!("Error"),
        }
        if file_ind % 10 == 0 {
            while samples.len() >= 128 {
                println!("Games data collected, learning time");
                //println!("{}",samples.len());
                let first: Vec<_> = samples.array.drain(0..128).collect();
                /*
                //println!("{}",samples.len());

                
                let policy_tensor = samples.get_policy_tensor(&first,obj.size,&obj.device);
                let value_tensor = samples.get_value_tensor(&first,&obj.device);
                println!("policy expected:{}",policy_tensor);

                

                println!("policy real result:{}",a);

                
                */
                // sanity-check: 200 шагов на одном и том же батче из 128 примеров
                

                for step in 0..200 {
                    
                    let input_tensor = samples.get_input_tensor(&first,obj.size,&obj.device);
                    let a:Tensor<2>;
                    let b:Tensor<2>;
                    let input_tensor = input_tensor.autodiff().require_grad();
                    (a,b) = net.forward(input_tensor);

                    let pt = samples.get_policy_tensor(&first, obj.size, &obj.device);
                    let vt = samples.get_value_tensor(&first, &obj.device);

                    let policy_error: Tensor<1>;
                    let value_error: Tensor<1>;

                    (policy_error, value_error) = net.measure_error(&a,&b,&pt,&vt);

                    let (n, p, v) = net.learn(&mut optim, 1e-3, 1.0,policy_error,value_error);
                    net = n;
                    if step % 20 == 0 {
                        println!("step {step}: policy {p:.3} value {v:.3}");
                    }
                }
                obj.net = net.clone();  
            }
            println!("ostatok:{}",samples.len());
        }
    }
}
