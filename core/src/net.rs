use burn::{
    nn::{
        conv::Conv2d,
        Linear, 
        Relu,
        Tanh,
    },
    prelude::*,
    tensor::activation,
};

use burn::optim::{GradientsParams, ModuleOptimizer};
use crate::net_config::NetConfig;

#[derive(Module, Debug)]
pub struct Net {
    pub conv1: Conv2d,//First convolutional layer
    pub conv2: Conv2d,//Second convolutional layer
    pub conv3: Conv2d,//Third convolutional layer
    pub conv4: Conv2d,//Fourth convolutional layer
    pub policy_fc: Linear,//Linear layer for policy output with size = size^2 + 1
    pub value_fc1: Linear,//First linear value layer
    pub value_fc2: Linear,//Second linear value layer
    pub act: Relu,
    pub tanh: Tanh,
    #[module(skip)]
    pub channels: usize, //amount of channels
    #[module(skip)]
    pub size: usize,//size of the board
}

impl Net {


    /// x: [batch, in_channels, size, size] -> logits: [batch, size*size + 1]
    pub fn forward(&self, x: &Tensor<4>) -> (Tensor<2>, Tensor<2>) {
        let [batch, _, _, _] = x.dims();
        let x = self.act.forward(self.conv1.forward(x.clone()));
        let x = self.act.forward(self.conv2.forward(x));
        let x = self.act.forward(self.conv3.forward(x));
        let x = self.act.forward(self.conv4.forward(x));

        let flat = x.reshape([batch, self.channels * self.size * self.size]);
        let policy_logits = self.policy_fc.forward(flat.clone());
        let v = self.act.forward(self.value_fc1.forward(flat));
        let value = self.tanh.forward(self.value_fc2.forward(v));

        (policy_logits, value)
    }

    pub fn measure_error(&self,input_policy:& Tensor<2>,input_value:& Tensor<2>,target_policy:& Tensor<2>,target_value:& Tensor<2>) -> (Tensor<1>,Tensor<1>){
        //Policy cross-entropy: -sum(target * log_softmax(logits))
        let log_probs = activation::log_softmax(input_policy.clone(), 1);
        let policy_loss = -(target_policy.clone() * log_probs).sum_dim(1).mean();

        //Value MSE: mean((pred - target)^2)
        let diff = input_value.clone() - target_value.clone();
        let value_loss = (diff.clone() * diff).mean();

        (policy_loss,value_loss)
    }


    pub fn learn(self,optim: &mut ModuleOptimizer,lr: f64,value_weight: f32,policy_loss: Tensor<1>,value_loss: Tensor<1>) -> (Self, f32, f32) {
        // Here we are taking scalars, to use them in backward()
        let p: f32 = policy_loss.clone().into_scalar::<f32>().elem();
        let v: f32 = value_loss.clone().into_scalar::<f32>().elem();

        let loss = policy_loss + value_loss * value_weight;
        let grads = GradientsParams::from_grads(loss.backward(), &self);
        let net = optim.step(lr, self, grads);

        
        (net, p, v)
    }
    pub fn new_board(size: usize, device: Device) -> Net{
        let net = NetConfig::new()
            .with_size(size)
            .with_in_channels(14)
            .with_channels(32)
            .init(&device);
        net
    }
}