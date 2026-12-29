use std::io;
use go_core::{EngineStructs,weights};

use crate::showboard;
use crate::play::play;
use crate::genmove::genmove;

pub fn gtp_loop(obj:&mut EngineStructs){
    loop{
        let all_supported_commands = ["protocol_version","name","version","known_command","list_commands","quit","boardsize","clear_board","komi","play","genmove","reg_genmove","showboard"];
        let mut command = String::new();
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");
        let mut data:Vec<&str> = command.trim().split(' ').collect();
        data.retain(|s| *s != " ");
        data.retain(|s| !s.is_empty());
        if data.len()>0{
            match data[0]{
            "protocol_version" => {
                if data.len() == 1{
                    println!("= 2");
                }
            }
            "name" => {
                if data.len() == 1{
                    println!("= testName");
                }
            }
            "version" => {
                if data.len() == 1{
                    println!("= 1.2.1");
                }
            }
            "known_command" => {
                if data.len() == 2{
                    if all_supported_commands.contains(&data[1]){
                        println!("= true");
                    }
                    else{
                        println!("= false");
                    }
                }
            }
            "list_commands" => {
                    println!("= ");
                    for command in all_supported_commands{
                        println!("{}",command);
                    }
            }
            "quit" => {
                break;
            }
            "boardsize" => {
                if data.len() == 2{
                    match data[1].parse::<u8>() {
                        Ok(number) => {
                            if number == 19 || number == 13 || number == 9 {
                                obj.change_size(number as usize);
                                let _ = weights::load_weight(obj);
                                println!("= ");
                            }
                            else {
                                println!("? unacceptable size");
                            }
                        }
                        Err(_) => {
                            println!("Err: argument must be a number");
                        }
                    }
                }
                
            }
            "clear_board" => {
                obj.clear();
                let _ = weights::load_weight(obj);//I searched for this bug for 5 hours
                println!("= ");
            }
            "komi" => {
                if data.len() >= 2{
                    match data[1].parse::<f32>() {
                        Ok(number) => {
                            obj.board_info.komi = number;
                            println!("=");
                        }
                        Err(_) => {
                            println!("? komi not a float");
                        }
                    }
                }
                else {
                    println!("? komi not a float");
                }
            }
            "play" => {
                play(obj, data);
            }
            "genmove" => {
                let mut x:u8 = 0;
                let mut y:u8 = 0;
                (x,y) = genmove(obj,&data);
                if x != 228 && y != 228{
                    let colour_owned = data[1].to_lowercase();
                    obj.board_info.make_move(x,y,&colour_owned);
                }
            }
            "reg_genmove" => {
                genmove(obj,&data);
            }
            "showboard" => {
                if data.len() == 1{
                    showboard::show_board(obj);
                }
            }
            _ => {
                println!("Command not found");
            }
            }
            println!();
        }
    }
}