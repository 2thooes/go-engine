use std::io;
use crate::showboard;
use go_core::{EngineStructs,get_net_input};
use crate::play::play;

fn clear(obj: &mut EngineStructs){
    let size = obj.board[obj.board.len() - 1].size;
    obj.board.clear();
    obj.board.push(go_core::Board{size: size, cells: vec![0; (size) * (size)]});
    obj.white_capture = 0;
    obj.black_capture = 0;
}

pub fn gtp_loop(obj:&mut EngineStructs){
    loop{
        let all_supported_commands = ["protocol_version","name","version","known_command","list_command","quit","boardsize","clear_board","komi","play","genmove","showboard"];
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
                    println!("= 0.0.0");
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
                    print!("= ");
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
                                let mut board = obj.board.last().cloned().unwrap();
                                let smth = obj.board.len() - 1;
                                obj.board[smth].size = number as usize;
                                println!("{}",obj.board[obj.board.len() - 1].size);
                                clear(obj);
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
                clear(obj);
                println!("= ");
            }
            "komi" => {
                if data.len() >= 2{
                    match data[1].parse::<f32>() {
                        Ok(number) => {
                            obj.komi = number;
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
                get_net_input(obj);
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
        }
    }
}