use burn::{
    nn::{
        conv::{Conv2d, Conv2dConfig},
        Linear, LinearConfig, PaddingConfig2d, Relu,Tanh,
    },
    prelude::*,
    tensor::Device,
    tensor::activation,
};
use std::{thread, time::Duration};

#[derive(Module, Debug)]
pub struct Net {
    pub conv1: Conv2d,
    pub conv2: Conv2d,
    pub conv3: Conv2d,
    pub conv4: Conv2d,
    pub policy_fc: Linear,
    pub value_fc1: Linear,
    pub value_fc2: Linear,
    pub act: Relu,
    pub tanh: Tanh,
    #[module(skip)]
    pub channels: usize,
    #[module(skip)]
    pub size: usize,
}

impl Net {
    /// x: [batch, in_channels, size, size] -> logits: [batch, size*size + 1]
    pub fn forward(&self, x: Tensor<4>) -> (Tensor<2>, Tensor<2>) {
        let [batch, _, _, _] = x.dims();
        let x = self.act.forward(self.conv1.forward(x));
        let x = self.act.forward(self.conv2.forward(x));
        let x = self.act.forward(self.conv3.forward(x));
        let x = self.act.forward(self.conv4.forward(x));

        let flat = x.reshape([batch, self.channels * self.size * self.size]);
        let policy_logits = self.policy_fc.forward(flat.clone());
        let v = self.act.forward(self.value_fc1.forward(flat));
        let value = self.tanh.forward(self.value_fc2.forward(v));

        (policy_logits, value)
    }

    pub fn measure_error(&self,input_policy: Tensor<2>,input_value: Tensor<2>,target_policy: Tensor<2>,target_value: Tensor<2>){
        // 1. Policy cross-entropy: -sum(target * log_softmax(logits))
        let log_probs = activation::log_softmax(input_policy, 1);
        let policy_loss = -(target_policy * log_probs).sum_dim(1).mean();

        // 2. Value MSE: mean((pred - target)^2)
        let diff = input_value - target_value;
        let value_loss = (diff.clone() * diff).mean();

        println!("Policy lost {} Value lost {}",policy_loss,value_loss);
    }
}