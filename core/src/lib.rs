use burn::{
    backend::{Autodiff, NdArray},
    nn::{
        conv::{Conv2d, Conv2dConfig},
        loss::CrossEntropyLossConfig,
        Linear, LinearConfig, PaddingConfig2d, Relu,
    },
    optim::{AdamConfig, GradientsParams, Optimizer},
    prelude::*,
    tensor::{ElementConversion, Distribution},
};

//Structure of neural network
#[derive(Module,Debug)]
pub struct Net<B: Backend>{
    conv1: Conv2d<B>,
    conv2: Conv2d<B>,
    conv3: Conv2d<B>,
    conv4: Conv2d<B>,
    fc: Linear<B>,
    act: Relu,
}

//Additional information about neural network
#[derive(Config, Debug)]
pub struct NetConfig {
    #[config(default = 32)]
    pub channels: usize,
    #[config(default = 9)]
    pub size: usize,
    #[config(default = 1)]
    pub in_channels: usize,
}

//Initialization of neural network
impl NetConfig {
    pub fn init<B: Backend>(&self, device: &B::Device) -> Net<B> {
        let c = self.channels;
        let n = self.size;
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
            fc: LinearConfig::new(c * n * n, n * n + 1).init(device),
            act: Relu::new(),
        }
    }
}

//calculatinп function
impl<B: Backend> Net<B> {
    /// x: [batch, in_channels, size, size] -> logits: [batch, size*size + 1]
    pub fn forward(&self, x: Tensor<B, 4>) -> Tensor<B, 2> {
        let x = self.act.forward(self.conv1.forward(x));
        let x = self.act.forward(self.conv2.forward(x));
        let x = self.act.forward(self.conv3.forward(x));
        let x = self.act.forward(self.conv4.forward(x));
        let x = x.flatten(1, 3);
        self.fc.forward(x)
    }
}

