use burn::{
    nn::{
        conv::{Conv2d, Conv2dConfig},
        Linear, LinearConfig, PaddingConfig2d, Relu,Tanh,
    },
    prelude::*,
    tensor::Device,
};
use std::{thread, time::Duration};

pub mod net;
pub mod net_config;
pub mod engine_structs;
pub mod tensor_prep;

pub use crate::net::Net;
pub use crate::net_config::NetConfig;
pub use crate::engine_structs::EngineStructs;
pub use crate::engine_structs::Board;



pub fn make_move(obj: &mut EngineStructs, x: u8, y: u8, colour: &str) {
    println!("{},{}",x,y);
    println!("{}",colour);
    let stone_value = if colour.to_lowercase() == "b" || colour.to_lowercase() == "black" { 1 } else { 2 };
    let last_index = obj.board.len() - 1;
    let mut next_board = obj.board[last_index].clone();
    next_board.cells[y as usize * obj.size + x as usize] = stone_value;
    obj.board.push(next_board);
}