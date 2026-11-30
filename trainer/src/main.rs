use burn::{
    prelude::*,
    tensor::{Device, Distribution},
};
use go_core::NetConfig;
use burn_store::{BurnpackStore, ModuleSnapshot};
use std::io::{self, BufRead};
mod cmd;

fn match_cmd(arguments: (String,String)){
    match arguments.0.as_str(){
        "boardsize" => println!("boardsize asked"),
        _ => println!("err"),
    }
}

fn main()-> Result<(), Box<dyn std::error::Error>> {
    loop {
        let command = cmd::command_line_input();
        match command{
            Some(arguments) => {
                match_cmd(arguments);
            }
            None =>{
                println!("no arguments were recieved");
            }
        }
    }

    const size: usize = 9;

    let device = Device::default();
    let net = NetConfig::new()
        .with_size(9)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);

    let x: Tensor<4> = Tensor::random([1, 1, 9, 9], Distribution::Default, &device);
    let logits: Tensor<2> = net.forward(x);
    println!("logits shape: {:?}", logits.dims());

    let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",size,size));
    let res = net.clone().save_into(&mut store)?;
    Ok(())
}