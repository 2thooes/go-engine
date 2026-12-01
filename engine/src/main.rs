use burn::{
    tensor::{Device},
};
use go_core::{NetConfig,Net};
use std::io;

struct Board9{
    komi:f32,
    cells:[[u8;9];9],
}
struct Board13{
    komi:f32,
    cells:[[u8;13];13],
}
struct Board19{
    komi:f32,
    cells:[[u8;19];19],
}

fn main() {
    let device = Device::default();
    let mut neural_network:Net = NetConfig::new()
        .with_size(19)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);

    let board9:Board9 = Board9{
        komi:7.5,
        cells: [[0;9];9]
    };
    let board13:Board13 = Board13{
        komi:7.5,
        cells: [[0;13];13]
    };
    let board19:Board19 = Board19{
        komi:7.5,
        cells: [[0;19];19]
    };

    let current_size = 19;

    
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
                break;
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
