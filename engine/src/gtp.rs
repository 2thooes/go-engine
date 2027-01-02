use std::io;
use go_core::{
    EngineStructs,
    tensor_prep::is_legal_move,
    weights,
    config::CONFIG,
};


use crate::showboard;
use crate::play::play;
use crate::genmove::genmove;
use crate::data_to_coord;

pub fn gtp_loop(obj:&mut EngineStructs){
    loop{
        let all_supported_commands = ["boardsize","clear_board","genmove","get_komi","is_legal","known_command","komi","list_commands","move_history","name","play","protocol_version","query_boardsize","quit","reg_genmove","showboard","version"];
        let mut command = String::new();
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");
        let mut data:Vec<&str> = command.trim().split(' ').collect();
        data.retain(|s| *s != " ");
        data.retain(|s| !s.is_empty());
        if data.len()>0{
            match data[0]{
            "boardsize" => { //Changes the boardsize 
                if data.len() == 2{
                    match data[1].parse::<u8>() {
                        Ok(number) => {
                            if number == CONFIG.big_board_size as u8 || number == CONFIG.middle_board_size as u8 || number == CONFIG.small_board_size as u8 {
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
            "clear_board" => {// Clears board
                obj.clear();
                let _ = weights::load_weight(obj);//I searched for this bug for 5 hours
                println!("= ");
            }
            "genmove" => { //Generates and makes move
                let x:u8;
                let y:u8;
                (x,y) = genmove(obj,&data);
                if x != CONFIG.error_magic_number && y != CONFIG.error_magic_number{
                    let colour_owned = data[1].to_lowercase();
                    obj.board_info.make_move(x,y,&colour_owned);
                    let letter = "ABCDEFGHJKLMNOPQRST".chars().nth(x.into()).unwrap();
                    let colour = if colour_owned == "b" || colour_owned == "black" {"black"} else {"white"};
                    let last_move = format!("{} {}{}",colour,letter,y.to_string()); 
                    obj.board_info.history.push(last_move);
                }
            }
            "get_komi" => {
                println!("= {}",obj.board_info.komi);
            }
            "is_legal" => {
                let x:u8;
                let y:u8;
                let colour: String;
                (colour,x,y) = data_to_coord(obj,&data);
                let is_legal = is_legal_move(obj,x,y,colour.as_str());
                if x == CONFIG.success_magic_number || is_legal{
                    println!("= 1");
                }
                if x == CONFIG.error_magic_number || !is_legal{
                    println!("= 0");
                }

            }
            "known_command" => { //Checks is the command supported by the engine
                if data.len() == 2{
                    if all_supported_commands.contains(&data[1]){
                        println!("= true");
                    }
                    else{
                        println!("= false");
                    }
                }
            }
            "komi" => { //Sets the komi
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
            "list_commands" => { //Shows all the available commands
                    println!("= ");
                    for command in all_supported_commands{
                        println!("{}",command);
                    }
            }
            "move_history" => {
                print!("= ");
                for turn in (0..obj.board_info.history.len()).rev(){
                    println!("{}",obj.board_info.history[turn]);
                }
            }
            "name" => { //Shows the engine's name
                if data.len() == 1{
                    println!("= testName");
                }
            }
            "play" => { //Changing the board by making move
                play(obj, data);
            }
            "protocol_version" => { //Shows the current protocol's version
                if data.len() == 1{
                    println!("= 2");
                }
            }
            "query_boardsize" => {
                println!("= {}",obj.board_info.size);
            }            
            "quit" => { //Stops the program
                break;
            }
            "reg_genmove" => { //Generates move suggestion
                genmove(obj,&data);
            }
            "showboard" => { //Shows the board
                if data.len() == 1{
                    showboard::show_board(obj);
                }
            }
            "version" => { //Shows current version of the engine
                if data.len() == 1{
                    println!("= 1.3.1");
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