use burn::{
    tensor::{Device},
};
use go_core::{NetConfig,Net};

pub struct EngineStructs{
    pub device: Device,
    pub net: Net,
    pub komi: f32,
    pub current_size: u8,
    pub board9_moves: Vec<[[u8;9];9]>,
    pub board13_moves: Vec<[[u8;13];13]>,
    pub board19_moves: Vec<[[u8;19];19]>,
    pub white_capture: u16,
    pub black_capture: u16,
}

impl Default for EngineStructs{
    fn default() -> Self{
        let device = Device::default();
        Self{
        net: NetConfig::new()
            .with_size(19)
            .with_in_channels(1)
            .with_channels(32)
            .init(&device),
        device,
        komi: 6.5,
        current_size: 19,
        board9_moves: vec![[[0;9];9]],
        board13_moves: vec![[[0;13];13]],
        board19_moves: vec![[[0;19];19]],
        white_capture: 0,
        black_capture: 0,
        }
    }
}