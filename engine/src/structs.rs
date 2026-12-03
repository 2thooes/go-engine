use burn::{
    tensor::{Device},
};
use go_core::{Net};

pub struct EngineStructs{
    pub device: Device,
    pub net: Net,
    pub komi: f32,
    pub current_size: u8,
    pub board9_states: Vec<[[u8;9];9]>,
    pub board13_states: Vec<[[u8;13];13]>,
    pub board19_states: Vec<[[u8;19];19]>,
}