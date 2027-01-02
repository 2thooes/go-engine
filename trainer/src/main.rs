use go_core::{EngineStructs,Net,weights,config::CONFIG};
use std::path::PathBuf;

mod cmd;
mod functions;
mod test;
mod datatrain;
mod selftrain;
mod samples;

fn weights(obj: &mut EngineStructs){
    let file_path = PathBuf::from(format!("weights/net_{}x{}.bpk", obj.board_info.size, obj.board_info.size));
    if file_path.is_file() {//if file exists, we will download the weights to our model
        let _ = weights::load_weight(obj);
    } else { //if file does not exists, we will create it and save the weights
        weights::save_weight(obj);
    }
}

fn match_cmd(arguments: (String,String), obj: &mut EngineStructs){
    match arguments.0.as_str(){
        "boardsize" => {
            let size: usize = arguments.1.trim().parse().expect("expected a valid usize");
            if size == CONFIG.small_board_size || size == CONFIG.middle_board_size || size == CONFIG.big_board_size{
                obj.net = Net::new_board(size,obj.device.clone());
                obj.change_size(size);
                weights(obj);
            } 
            else{
                println!("\"boardsize\" cannot be called with argument {}",arguments.1);
            }
        }
        "datatrain" => {
            let epoch: u64 = arguments.1.trim().parse().expect("expected a valid usize");
            if epoch > 0 && epoch < 1000{
                datatrain::data_train(obj,epoch);
            }
            else{
                println!("\"data_train\" cannot be called with argument {}",arguments.1);
            }
        },
        "measuretrain" => {
            let mut train_policy_err_arr: Vec<f32> = Vec::new();
            let mut train_value_err_arr: Vec<f32> = Vec::new();
            let mut train_policy_err: Vec<f32> = Vec::new();
            let mut train_value_err: Vec<f32> = Vec::new();
            let mut test_policy_err_arr: Vec<f32> = Vec::new();
            let mut test_value_err_arr: Vec<f32> = Vec::new();

            if let Ok(steps) = arguments.1.parse::<usize>() {
                for i in 0..steps {
                    println!("{i}");
                    let (temp1, temp2) = datatrain::data_train(obj, 1);
                    train_policy_err.push(temp1);
                    train_value_err.push(temp2);

                    if (i + 1) % 10 == 0 {
                        let train_p_avg = train_policy_err.iter().sum::<f32>() / (train_policy_err.len() as f32);
                        let train_v_avg = train_value_err.iter().sum::<f32>() / (train_value_err.len() as f32);
                        train_policy_err_arr.push(train_p_avg);
                        train_value_err_arr.push(train_v_avg);

                        let (test_p, test_v) = test::test(obj);
                        test_policy_err_arr.push(test_p);
                        test_value_err_arr.push(test_v);
                    }
                }
            } else {
                eprintln!("Invalid step count: {}", arguments.1);
            }

            for (i, (((tp, tv), ep), ev)) in train_policy_err_arr
                .iter()
                .zip(&train_value_err_arr)
                .zip(&test_policy_err_arr)
                .zip(&test_value_err_arr)
                .enumerate()
                {
                println!(
                    "step {}: tr_p: {} tr_v: {} te_p: {} te_v: {}",
                    i, tp, tv, ep, ev
                );
            }
        }
        "selftrain" => {
            //let size: u64 = arguments.1.trim().parse().expect("expected a valid usize");
            selftrain::self_train(obj);
        },
        "test" => {
            test::test(obj);
        }
        _ => println!("err"),
    }
}

fn main()-> Result<(), Box<dyn std::error::Error>> {
    let mut obj = EngineStructs::default();
    let train_device = obj.device.clone().autodiff();
    weights(&mut obj);
    obj.device = train_device;

    loop {
        let command = cmd::command_line_input();
        match command{
            Some(arguments) => {
                match_cmd(arguments,&mut obj);
            }
            None =>{
                println!("no arguments were recieved");
            }
        }
    }
}