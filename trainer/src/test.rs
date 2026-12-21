use burn::{
    prelude::*,
};
use go_core::{EngineStructs,Board,tensor_prep::{get_net_input,get_policy_output,get_value_output}};
use crate::functions::{count_files_in_dir,game_data_from_sgf};
use crate::samples::{Sample,Samples};

pub fn test(obj: &mut EngineStructs) -> (f32,f32){
    let files_amount = count_files_in_dir("testing_data",obj.size);
    let mut samples: Samples = Default::default();
    for i in 1..=files_amount{
        obj.board.clear();
        obj.board.push(Board{cells: vec![0; (obj.size) * (obj.size)]});
        println!("{}",i);
        let mut is_black_won = true; 
        let turns = game_data_from_sgf(obj,&mut is_black_won,i,"testing_data");
        match turns{
            Ok(res) => {
                let moves: Vec<(String, u8, u8)> = res
                    .into_iter()
                    .map(|(s, a, b)| (s.to_string(), a, b))
                    .collect();
                for i in moves{
                    let input: Vec<f32> = get_net_input(obj,&1);
                    let target_policy: usize = get_policy_output(i.1,i.2,obj.size,&1);
                    let target_value: f32 = get_value_output(is_black_won,obj);

                    let sample = Sample{
                        planes: input,
                        policy: target_policy,
                        value: target_value};

                    samples.put(sample);

                    obj.make_move(i.1, i.2, &i.0);
                    
                }
            }
            Err(e) => println!("Error on file #{i} in testing_data: {e:?}"),
        }
    }
    let first: Vec<_> = samples.array.drain(0..samples.len()).collect();
    let input_tensor = samples.get_input_tensor(&first,obj.size,&obj.device);
    let a:Tensor<2>;
    let b:Tensor<2>;
    (a,b) = obj.net.forward(&input_tensor);

    let pt = samples.get_policy_tensor(&first, obj.size, &obj.device);
    let vt = samples.get_value_tensor(&first, &obj.device);

    let policy_error: Tensor<1>;
    let value_error: Tensor<1>;

    (policy_error, value_error) = obj.net.measure_error(&a,&b,&pt,&vt);
    println!("Policy err on test dataset:{}\nValue err on test dataset: {}",policy_error.clone().into_scalar::<f32>().elem::<f32>(),value_error.clone().into_scalar::<f32>().elem::<f32>());

    let p_err: f32 = policy_error.into_scalar();
    let v_err: f32 = value_error.into_scalar();
    (p_err,v_err)
}