use burn::prelude::*;
use go_core::{EngineStructs,tensor_prep::{get_net_input,get_policy_output,get_value_output}};
//use std::path::Path;
use burn::optim::AdamConfig;
use rand::seq::SliceRandom;

use crate::functions::{game_data_from_sgf, count_files_in_dir};
use crate::weights::{save_weight};
use crate::samples::{Sample,Samples};
use crate::CONFIG;

pub fn data_train(obj: &mut EngineStructs,epoch: u64) -> (f32,f32){
    let mut optim = AdamConfig::new().init();
    let mut net = obj.net.clone();
    
    let mut policy_err: Vec<f32> = vec![];
    let mut value_err: Vec<f32> = vec![];

    let files_amount = count_files_in_dir("training_data",obj.board_info.size);

    let mut samples: Samples = Default::default();
    for _epoch_idx in 0..epoch{
        for file_ind in 1..=files_amount{
            //println!("parsing: {}", file_ind);
            obj.clear();
            let mut is_black_won = true; 
            let turns = game_data_from_sgf(obj,&mut is_black_won,file_ind,"training_data");
            match turns{
                Ok(res) => {
                    let moves: Vec<(String, u8, u8)> = res
                        .into_iter()
                        .map(|(s, a, b)| (s.to_string(), a, b))
                        .collect();

                    for i in moves{
                        let sum = rand::random_range(1..=8);
                        let input: Vec<f32> = get_net_input(obj,&sum);
                        let target_policy: usize = get_policy_output(i.1,i.2,obj.board_info.size,&sum);
                        let target_value: f32 = get_value_output(is_black_won,obj);

                        let sample = Sample{
                            planes: input,
                            policy: target_policy,
                            value: target_value};

                        samples.put(sample);

                        obj.board_info.make_move(i.1, i.2, &i.0);
                        
                    }
                }
                _ => println!("Error"),
            }
            if file_ind % 100 == 0 {
                let mut rng = rand::rng(); 
                samples.array.shuffle(&mut rng);
                while samples.len() >= 128 {
                    //println!("Games data collected, learning time");
                    let first: Vec<_> = samples.array.drain(0..128).collect();
                    let input_tensor = samples.get_input_tensor(&first,obj.board_info.size,&obj.device);
                    let a:Tensor<2>;
                    let b:Tensor<2>;
                    (a,b) = net.forward(&input_tensor);

                    let pt = samples.get_policy_tensor(&first, obj.board_info.size, &obj.device);
                    let vt = samples.get_value_tensor(&first, &obj.device);

                    let policy_error: Tensor<1>;
                    let value_error: Tensor<1>;

                    (policy_error, value_error) = net.measure_error(&a,&b,&pt,&vt);
                    let (n, p, v) = net.learn(&mut optim, CONFIG.learning_rate, 1.0,policy_error,value_error);
                    net = n;
                    //println!("step {}: policy {p:.3} value {v:.3}",epoch_idx+1);
                    policy_err.push(p);
                    value_err.push(v);
                    obj.net = net.clone();  
                }
                
                println!("ostatok:{}",samples.len());
            }
        }
        save_weight(obj);
    }
    let avg_policy: f32 = policy_err.iter().sum::<f32>() / (policy_err.len() as f32);
    let avg_value: f32 = value_err.iter().sum::<f32>() / (value_err.len() as f32);
    (avg_policy,avg_value)
}