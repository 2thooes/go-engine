use burn::{
    tensor::{Device},
};
use go_core::{NetConfig,Net};
use std::io;
fn main() {
    let device = Device::default();
    let mut neural_network:Net = NetConfig::new()
        .with_size(19)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);
    
    loop{
        let mut command = String::new();
        io::stdin()
        .read_line(&mut command)
        .expect("Failed to read line");
        let mut data:Vec<&str> = command.trim().split(' ').collect();
        data.retain(|s| *s != " ");
        data.retain(|s| !s.is_empty());
        //println!("/{:?}/",data);
        match data[0]{
            "protocol_version" => {
                if data.len() == 1{
                    println!("2");
                }
            }
            "name" => {
                if data.len() == 1{
                    println!("testName");
                }
            }
            "version" => {
                if data.len() == 1{
                    println!("0.0.0");
                }
            }
            "known_command" => {
                
            }
            "list_commands" => {
                if data.len() == 1{
                    println!("protocol_version\nname\nversion\nknown_command\nlist_command\nquit\nboardsize\nclear_board\nkomi\nplay\ngenmove");
                }
            }
            "quit" => {
                
            }
            "boardsize" => {
                
            }
            "clear_board" => {
                
            }
            "komi" => {
                
            }
            "play" => {
                
            }
            "genmove" => {
                
            }
            _ => {
                println!("Command not found");
            }
        }
    }
}
