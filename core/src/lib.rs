use burn::{
    nn::{
        conv::{Conv2d, Conv2dConfig},
        Linear, LinearConfig, PaddingConfig2d, Relu,
    },
    prelude::*,
    tensor::Device,
};



#[derive(Module, Debug)]
pub struct Net {
    conv1: Conv2d,
    conv2: Conv2d,
    conv3: Conv2d,
    conv4: Conv2d,
    fc: Linear,
    act: Relu,
    #[module(skip)]
    channels: usize,
    #[module(skip)]
    size: usize,
}

#[derive(Config, Debug)]
pub struct NetConfig {
    #[config(default = 32)]
    pub channels: usize,
    #[config(default = 9)]
    pub size: usize,
    #[config(default = 1)]
    pub in_channels: usize,
}

impl NetConfig {
    pub fn init(&self, device: &Device) -> Net {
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
            channels: c,
            size: n,
        }
    }
}

impl Net {
    /// x: [batch, in_channels, size, size] -> logits: [batch, size*size + 1]
    pub fn forward(&self, x: Tensor<4>) -> Tensor<2> {
        let [batch, _, _, _] = x.dims();
        let x = self.act.forward(self.conv1.forward(x));
        let x = self.act.forward(self.conv2.forward(x));
        let x = self.act.forward(self.conv3.forward(x));
        let x = self.act.forward(self.conv4.forward(x));
        let x = x.reshape([batch, self.channels * self.size * self.size]);
        self.fc.forward(x)
    }
}