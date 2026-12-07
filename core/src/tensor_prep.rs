use burn::{
    nn::{
        conv::{Conv2d, Conv2dConfig},
        Linear, LinearConfig, PaddingConfig2d, Relu,Tanh,
    },
    prelude::*,
    tensor::Device,
};
use std::{thread, time::Duration};
use crate::engine_structs::EngineStructs;

pub fn is_legal_move(obj: &EngineStructs, x: u8, y: u8) -> bool {
    let size = obj.size;
    if x < 0 || x >= size as u8 || y < 0 || y >= size as u8 {
        return false;
    }
    let last_idx = obj.board.len() - 1;
    if obj.get(last_idx, y as usize, x as usize) != 0 {
        return false;
    }
    true
}

pub fn get_net_input(obj: & EngineStructs) -> Tensor<4> {
    //println!("{:?}",obj.board9_moves[obj.board9_moves.len() - 1]);
    let channels: usize = 12;
    let size: usize = obj.size;
    let mut data: Vec<f32> = Vec::with_capacity(channels * size * size);
    //first 8 planes are the last 4 moves
    for i in 0..4 as u16 {

        let len:usize = obj.board.len();
        let mut black_stones: Vec<u8> = vec![0; size * size];
        let mut white_stones: Vec<u8> = vec![0; size * size];
        for j in 0..size {
            for k in 0..size {
                if obj.get(len - 1, j, k) == 2{
                    white_stones[j * size + k] = 1;
                    black_stones[j * size + k] = 0;
                }
                else if obj.get(len - 1, j, k) == 1{
                    white_stones[j * size + k] = 0;
                    black_stones[j * size + k] = 1;
                }
                else{
                    white_stones[j * size + k] = 0;
                    black_stones[j * size + k] = 0;
                }
            }
        }
        if len % 2 == 1{
            data.extend(white_stones.iter().map(|&v| v as f32));
            data.extend(black_stones.iter().map(|&v| v as f32));
        }
        else{
            data.extend(black_stones.iter().map(|&v| v as f32));
            data.extend(white_stones.iter().map(|&v| v as f32));
        }
    }
    //9th plane for the komi value, normalized by 15.0 
    let mut komi_plane = vec![obj.komi/15.0; size * size];
    data.append(&mut komi_plane);
    //10th plane for my colour, 1 for black, 0 for white
    let mut color_plane = vec![];
    let len:u16 = obj.board.len() as u16;
    if len % 2 == 1{
        color_plane = vec![1.0; size * size];
    }
    else{
        color_plane = vec![0.0; size * size];
    }
    data.append(&mut color_plane);
    //11th plane for legal moves, 1 for legal, 0 for illegal
    for y in 0..size as u8 {
        for x in 0..size as u8 {
            if is_legal_move(obj, x, y) {
                data.push(1.0);
            } else {
                data.push(0.0);
            }
        }
    }

    //12th plane: enemy's last move.
    // The enemy stone is opposite to the colour whose turn it is now.
    let enemy_stone = if len % 2 == 1 { 2 } else { 1 }; // 1=black, 2=white
    let mut last_enemy_move = vec![0.0; size * size];

    if obj.board.len() >= 2 {
        let previous_board_ind = obj.board.len() - 2;
        let current_board_ind = obj.board.len() - 1;
        for y in 0..size {
            for x in 0..size {
                if obj.get(previous_board_ind, y, x) == 0 && obj.get(current_board_ind, y, x) == enemy_stone {
                    last_enemy_move[y * size + x] = 1.0;
                }
            }
        }
    }

    data.append(&mut last_enemy_move);
    for i in 0..channels as u16 {
        for j in 0..size {
            for k in 0..size {
                print!(" {} ",data[i as usize * size * size + j * size + k]);
            }
            println!("");
        }
        println!("");
        println!("");
    }
    thread::sleep(Duration::from_secs(1));
    let tensor_data = TensorData::new(data, Shape::new([1, channels, size, size]));
    Tensor::<4>::from_data(tensor_data, &obj.device)
}