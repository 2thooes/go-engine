use burn::{
    nn::{
        conv::Conv2dConfig,
        LinearConfig, 
        PaddingConfig2d, 
        Relu,
        Tanh,
    },
    prelude::*,
    tensor::Device,
};
use crate::net::Net;
use crate::CONFIG;

#[derive(Debug)]
pub struct NetConfig {
    //#[config(default = 32)]
    pub channels: usize,
    //#[config(default = 19)]
    pub size: usize,
    //#[config(default = 14)]
    pub in_channels: usize,
    //#[config(default = 64)]
    pub value_hidden: usize,
}

impl Default for NetConfig {
    fn default() -> Self {
        Self {
            channels: CONFIG.conv_channels,
            size: 19,
            in_channels: CONFIG.input_channels,
            value_hidden: 64,
        }
    }
}

impl NetConfig {

    pub fn new_with_size(new_size: usize) -> Self {
        Self {
            channels: CONFIG.conv_channels,
            size: new_size,
            in_channels: CONFIG.input_channels,
            value_hidden: 64,
        }
    }

    //Initializing of Net
    pub fn init(&self, device: &Device) -> Net {
        let c = self.channels;
        let n = self.size;
        let flat_dim = c * n * n;
        let conv = |inp: usize, out: usize| {
            Conv2dConfig::new([inp, out], [3, 3])
                .with_padding(PaddingConfig2d::Same)
                .init(device)
        };

        Net {
            conv1: conv(self.in_channels, c),
            conv2: conv(c, c),
            conv3: conv(c, c),
            conv4: conv(c, c),
            policy_fc: LinearConfig::new(flat_dim, n * n + 1).init(device),
            value_fc1: LinearConfig::new(flat_dim, self.value_hidden).init(device),
            value_fc2: LinearConfig::new(self.value_hidden, 1).init(device),
            act: Relu::new(),
            tanh: Tanh::new(),
            channels: c,
            size: n,
        }
    }
}