use burn::{
    tensor::{Device},
};
use go_core::{NetConfig,Net};

pub struct EngineStructures{
    pub device: Device,
    pub net: Net,
    pub komi: f32,
    pub current_size: u8,
    pub board9: [[u8;9];9],
    pub board13: [[u8;13];13],
    pub board19: [[u8;19];19],
}