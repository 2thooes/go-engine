use go_core::{
    EngineStructs,
    tensor_prep::is_legal_move,
    config::CONFIG,
};

use crate::data_to_coord;

//Returns true if it is autopass, false if not
fn is_auto_pass(obj: &mut EngineStructs,is_black: bool) -> bool{
    (obj.board_info.board.len() % 2) as u8 == !is_black as u8
}

pub fn play(obj: &mut EngineStructs, data:Vec<&str>){
    
    let x_coord: u8;
    let y_coord: u8;
    let colour: String;

    (colour,x_coord,y_coord) = data_to_coord(obj,&data);
    

    if x_coord == CONFIG.success_magic_number && y_coord == CONFIG.success_magic_number { //manual pass check
        let last_board = obj.board_info.board.last().clone();
        obj.board_info.board.push(last_board.unwrap().clone());
        let colour = if data[1] == "b" || data[1] == "black" {"black"} else {"white"};
        let last_move = format!("{} {}",colour,data[2].to_string().to_uppercase()); 
        obj.board_info.history.push(last_move);
        println!("= ");
        return;
    }

    if x_coord == CONFIG.error_magic_number && y_coord == CONFIG.error_magic_number { //error handling
        println!("? invalid colour or coordinate");
        return;
    }

    if is_auto_pass(obj,["b","black"].contains(&colour.as_str())){
        let last_board = obj.board_info.board.last().clone();
        obj.board_info.board.push(last_board.unwrap().clone());
        //println!("autopass");
    }

    
    if is_legal_move(&obj, x_coord, y_coord, &colour) {
        let colour = if data[1] == "b" || data[1] == "black" {"black"} else {"white"};
        let last_move = format!("{} {}",colour,data[2].to_string().to_uppercase()); 
        obj.board_info.history.push(last_move);
        obj.board_info.make_move(x_coord, y_coord, &colour);
        println!("= ");
    } else {
        println!("? illegal move");
    }
}