use burn::{
    prelude::*,
    tensor::{Device, Distribution},
};
use go_core::NetConfig;
use burn_store::{BurnpackStore, ModuleSnapshot};
use std::io::{self, BufRead};

fn parse_cmd_arg(line: &str) -> Option<(&str, &str)> {
    let line = line.strip_suffix('\n').unwrap_or(line);
    let line = line.strip_suffix('\r').unwrap_or(line);

    let (cmd, arg) = line.split_once(' ')?;
    let valid_token = |s: &str| !s.is_empty() && !s.chars().any(char::is_whitespace);

    if valid_token(cmd) && valid_token(arg) {
        Some((cmd, arg))
    } else {
        None
    }
}

fn command_line_input() -> Option<(String, String)> {
    let stdin = io::stdin();
    let mut line = String::new();

    if stdin.lock().read_line(&mut line).ok()? == 0 {
        return None; // EOF
    }

    let (cmd, arg) = parse_cmd_arg(&line)?;
    Some((cmd.to_string(), arg.to_string()))
}

fn main()-> Result<(), Box<dyn std::error::Error>> {

    
    loop {
        let command = command_line_input();
        match command{
            Some(arguments) => {
                println!("some arguments were recieved");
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