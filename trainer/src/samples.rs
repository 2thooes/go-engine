use burn::{
    //prelude::*,
    tensor::{Device, /*Distribution*/},
    prelude::*,
};
use go_core::{NetConfig,Net,EngineStructs,tensor_prep::{get_net_input,get_policy_output,get_value_output}};
//use std::path::Path;
use burn_store::{BurnpackStore, ModuleSnapshot};
use std::path::PathBuf;
use sgf_parse::go::{parse, Move, Prop};
use std::{error::Error, fs};

pub struct Sample {
    pub planes: Vec<f32>,    // has length of C * size^2
    pub policy: usize, // from 0 to Size^2 is move, if size^2 pass
    pub value: f32,          
}

pub struct Samples {
    pub array: Vec<Sample>,         
}

impl Default for Samples{
    fn default() -> Self{
        Self{
            array: Vec::new(),
        }
    }
}

impl Samples{ 
    pub fn put(&mut self,sample:Sample) { 
        self.array.push(sample); 
    }

    pub fn len(&self) -> usize {
        self.array.len()
    }

    pub fn get_input_tensor(&self,batch: &[Sample], size: usize, device: &Device) -> Tensor<4> {
        assert!(!batch.is_empty(), "empty batch");
        let plane_len = batch[0].planes.len();
        assert!(
            plane_len % (size * size) == 0,
            "planes length {plane_len} is not a multiple of size^2 = {}",
            size * size
        );
        let channels = plane_len / (size * size);

        let mut data: Vec<f32> = Vec::with_capacity(batch.len() * plane_len);
        for s in batch {
            assert_eq!(s.planes.len(), plane_len, "samples have different planes length");
            data.extend_from_slice(&s.planes);
        }

        Tensor::<4>::from_data(
            TensorData::new(data, [batch.len(), channels, size, size]),
            device,
        )
    }

    pub fn get_policy_tensor(&self,batch: &[Sample], size: usize, device: &Device) -> Tensor<1, Int> {
        let data: Vec<i64> = batch
            .iter()
            .map(|s| {
                assert!(s.policy <= size * size, "policy index {} out of range", s.policy);
                s.policy as i64
            })
            .collect();
        Tensor::<1, Int>::from_data(TensorData::new(data, [batch.len()]), device)
    }

    pub fn get_value_tensor(&self,batch: &[Sample], device: &Device) -> Tensor<2> {
        let data: Vec<f32> = batch.iter().map(|s| s.value).collect();
        Tensor::<2>::from_data(TensorData::new(data, [batch.len(), 1]), device)
    }
}