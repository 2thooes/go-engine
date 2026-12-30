use go_core::{
    EngineStructs,
    tensor_prep::is_legal_move
};

//Returns true if it is autopass, false if not
fn is_auto_pass(obj: &mut EngineStructs,is_black: bool) -> bool{
    (obj.board_info.board.len() % 2) as u8 == !is_black as u8
}

pub fn play(obj: &mut EngineStructs, data:Vec<&str>){
    let possible_colours = ["b", "w", "black", "white"];
    let possible_coordinates = [
        "a", "b", "c", "d", "e", "f", "g", "h", "j",
        "k", "l", "m", "n", "o", "p", "q", "r", "s", "t",
    ];

    if data.len() < 3 {
        println!("? invalid color or coordinate");
        return;
    }

    let colour_owned = data[1].to_lowercase();
    let colour = colour_owned.as_str();
    if !possible_colours.contains(&colour) {
        println!("? invalid color or coordinate");
        return;
    }

    let coord_lower = data[2].to_lowercase();
    if coord_lower == "pass" || coord_lower == "resign" { //manual pass check
        let last_board = obj.board_info.board.last().clone();
        obj.board_info.board.push(last_board.unwrap().clone());
        obj.board_info.history.push(data[2].to_string().to_uppercase());
        println!("= ");
        return;
    }

    if is_auto_pass(obj,["b","black"].contains(&colour)){
        let last_board = obj.board_info.board.last().clone();
        obj.board_info.board.push(last_board.unwrap().clone());
        //println!("autopass");
    }

    let first_coord_owned: String = coord_lower
        .chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_default();
    let first_coordinate = first_coord_owned.as_str();

    if !possible_coordinates.contains(&first_coordinate) {
        println!("? invalid color or coordinate");
        return;
    }
    let mut x_coord = first_coordinate.chars().next().unwrap() as u8 - 'a' as u8;
    if first_coordinate >= "i" {
        // Skipping "i" letter 
        x_coord -= 1;
    }

    let y_coord = obj.board_info.size as u8 - coord_lower[1..].parse::<u8>().unwrap_or(0);
    if is_legal_move(&obj, x_coord, y_coord, colour) {
        obj.board_info.history.push(data[2].to_string().to_uppercase());
        obj.board_info.make_move(x_coord, y_coord, colour);
        println!("= ");
    } else {
        println!("? illegal move");
    }
}