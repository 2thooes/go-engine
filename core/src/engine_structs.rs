use burn::{
    nn::{
        conv::{Conv2d, Conv2dConfig},
        Linear, LinearConfig, PaddingConfig2d, Relu,Tanh,
    },
    prelude::*,
    tensor::Device,
};
use std::{thread, time::Duration};
use crate::net::Net;
use crate::net_config::NetConfig;

#[derive(Debug, Clone)]
pub struct Board{
    pub cells: Vec<u8>,
}

pub struct EngineStructs{
    pub device: Device,
    pub net: Net,
    pub komi: f32,
    pub size: usize,
    pub board: Vec<Board>,
    pub white_capture: u16,
    pub black_capture: u16,
}

impl Default for EngineStructs{
    fn default() -> Self{
        let device = Device::default();
        Self{
            net: NetConfig::new()
                .with_size(19)
                .with_in_channels(12)
                .with_channels(32)
                .init(&device),
            device,
            komi: 6.5,
            size: 19,
            board: vec![Board{cells: vec![0; 19*19]}],
            white_capture: 0,
            black_capture: 0,
        }
    }
}

impl EngineStructs{
    #[inline] 
    pub fn get(&self,idx: usize, y: usize, x: usize) -> u8 { 
        self.board[idx].cells[y * self.size + x] 
    }

    #[inline] 
    pub fn put(&mut self,idx: usize, y: usize, x: usize, value: u8) { 
        self.board[idx].cells[y * self.size + x] = value;
    }

    pub fn change_size(&mut self, new_size: usize) {
        self.size = new_size;
        self.board.clear();
        self.board.push(Board {cells: vec![0; new_size * new_size] });
    }

    pub fn clear(&mut self) {
        let size = self.size;
        self.board.clear();
        self.board.push(Board{cells: vec![0; (size) * (size)]});
        self.white_capture = 0;
        self.black_capture = 0;
    }

    pub fn make_move(&mut self, x: u8, y: u8, colour: &str) {
        println!("{},{}",x,y);
        println!("{}",colour);
        let stone_value = if colour.to_lowercase() == "b" || colour.to_lowercase() == "black" { 1 } else { 2 };
        let last_index = self.board.len() - 1;
        let mut next_board = self.board[last_index].clone();
        next_board.cells[y as usize * self.size + x as usize] = stone_value;
        self.board.push(next_board);
    }
}
 