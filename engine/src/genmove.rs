use go_core::{
    EngineStructs,
    tensor_prep::{
        is_legal_move,
        get_net_input
    },
    config::CONFIG,
};
use burn::prelude::*;

pub fn softmax(policy: Tensor<2>) -> Vec<f32> {
    let data = policy.into_data();
    let values: Vec<f32> = data.to_vec().unwrap_or_default();

    if values.is_empty() {
        return Vec::new();
    }

    let max_val = values
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);

    let exps: Vec<f32> = values
        .iter()
        .map(|&x| (x - max_val).exp())
        .collect();

    let sum: f32 = exps.iter().sum();

    if sum == 0.0 || !sum.is_finite() {
        return vec![1.0 / values.len() as f32; values.len()];
    }

    exps.into_iter().map(|e| e / sum).collect()
}

//Function that generates move
pub fn genmove(obj: &mut EngineStructs, data:&Vec<&str>) -> (u8,u8){
    let possible_colours = ["b", "w", "black", "white"];

    if data.len() < 2 {// Arguments restriction
        println!("? invalid color or");
        return (CONFIG.error_magic_number,CONFIG.error_magic_number);
    }

    let colour_owned = data[1].to_lowercase();
    let colour = colour_owned.as_str();
    if !possible_colours.contains(&colour) {
        println!("? invalid color");
        return (CONFIG.error_magic_number,CONFIG.error_magic_number);
    }

    if (obj.board_info.board.len() % 2) as u8 == !(["b","black"].contains(&colour)) as u8{
        let last_board = obj.board_info.board.last().clone();
        obj.board_info.board.push(last_board.unwrap().clone());
        println!("autopass");
    }
    let data = get_net_input(obj,&1);
    let size = obj.board_info.size;
    let channels = data.len() / (size * size);
    let input_tensor = Tensor::<4>::from_data(TensorData::new(data, [1, channels, size, size]),&obj.device);
    let policy: Tensor<2>;
    let value: Tensor<2>; 
    (policy,value)= obj.net.forward(&input_tensor);
    let mut policy_data = softmax(policy);
    for i in 0..policy_data.len()-1{
        if !is_legal_move(obj,(i%size) as u8,(i/size) as u8,&colour_owned){
            policy_data[i] = 0.0;
        }
    }

    let pass_idx = size * size;

    let temperature: f32 = if obj.board_info.board.len() < 12 { 0.8 } else { 0.2 };
    let top_k: usize = CONFIG.top_k_value;

    // candidates for move
    let mut cand: Vec<(usize, f32)> = policy_data[..pass_idx]
        .iter()
        .enumerate()
        .filter(|(_, p)| **p > 0.0)
        .map(|(i, &p)| (i, p.powf(1.0 / temperature)))
        .collect();

    let mv: usize = if cand.is_empty() {
        pass_idx 
    } else {
        cand.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        cand.truncate(top_k);

        let sum: f32 = cand.iter().map(|c| c.1).sum();
        let mut r = rand::random::<f32>() * sum;
        let mut chosen = cand[0].0;
        for (i, w) in &cand {
            if r < *w {
                chosen = *i;
                break;
            }
            r -= *w;
        }
        chosen
    };

    for y in 0..size {
        for x in 0..size {
            let idx = y * size + x;
            let p = policy_data.get(idx).copied().unwrap_or(0.0);
            eprint!("{:6.2}% ", p * 100.0);
        }
        eprintln!();
        eprintln!();
    }

    let pass_idx = size * size;
    if let Some(&pass_p) = policy_data.get(pass_idx) {
        eprintln!("pass: {:.2}", pass_p * 100.0);
    }
    eprintln!("value:{}", value);


    if mv == pass_idx {
        println!("= pass");
        return (CONFIG.pass_magic_number,CONFIG.pass_magic_number);
    } 
    let letter = "ABCDEFGHJKLMNOPQRST".chars().nth(mv % size).unwrap();
    println!("= {}{}", letter, size - mv / size);
    ((mv%size) as u8,(mv/size) as u8)
}