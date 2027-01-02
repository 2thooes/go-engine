
use go_core::{EngineStructs,weights,tensor_prep,config::CONFIG};

mod gtp;
mod showboard;
mod play;
mod genmove;

pub fn data_to_coord(obj: &mut EngineStructs,data: &Vec<&str>) -> (String,u8,u8){
    let possible_colours = ["b", "w", "black", "white"];
    let possible_coordinates = [
        "a", "b", "c", "d", "e", "f", "g", "h", "j",
        "k", "l", "m", "n", "o", "p", "q", "r", "s", "t",
    ];

    let colour = data[1].to_lowercase();
    if !possible_colours.contains(&colour.as_str()) {
        return (String::new(),CONFIG.error_magic_number,CONFIG.error_magic_number);
    }

    let coord_lower = data[2].to_lowercase();
    if coord_lower == "pass" || coord_lower == "resign" { //manual pass check
        return (String::new(),CONFIG.success_magic_number,CONFIG.success_magic_number);
    }

    let first_coord_owned: String = coord_lower
        .chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_default();
    let first_coordinate = first_coord_owned.as_str();

    if !possible_coordinates.contains(&first_coordinate) {
        return (String::new(),CONFIG.error_magic_number,CONFIG.error_magic_number);
    }
    let mut x_coord = first_coordinate.chars().next().unwrap() as u8 - 'a' as u8;
    if first_coordinate >= "i" {
        // Skipping "i" letter 
        x_coord -= 1;
    }

    let y_coord = obj.board_info.size as u8 - coord_lower[1..].parse::<u8>().unwrap_or(0);
    (colour,x_coord,y_coord)
} 

fn main() {
    let mut obj = EngineStructs::default();
    println!("Loaded config: {}", CONFIG.debug);
    let _ = weights::load_weight(&mut obj);
    gtp::gtp_loop(&mut obj);
    
}
