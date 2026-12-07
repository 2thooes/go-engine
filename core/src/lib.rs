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



