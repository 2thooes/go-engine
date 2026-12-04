use go_core::{EngineStructs,is_legal_move};

fn make_move(obj: &mut EngineStructs, x: u8, y: u8, colour: &str) {
    let size = obj.current_size;
    let stone_value = if colour == "b" || colour == "black" { 1 } else { 2 };
    match size {
        19 => {
            let mut board = obj.board19_moves.last().copied().unwrap_or([[0; 19]; 19]);
            board[19 - y as usize][x as usize - 1] = stone_value;
            obj.board19_moves.push(board);
        }
        13 => {
            let mut board = obj.board13_moves.last().copied().unwrap_or([[0; 13]; 13]);
            board[13- y as usize][x as usize - 1] = stone_value;
            obj.board13_moves.push(board);
        }
        9 => {
            let mut board = obj.board9_moves.last().copied().unwrap_or([[0; 9]; 9]);
            board[9 - y as usize][x as usize - 1] = stone_value;
            obj.board9_moves.push(board);
        }
        _ => return,
    };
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
    if coord_lower == "pass" || coord_lower == "resign" {
        // обработка паса или сдачи
        return;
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
    let x_coord = first_coordinate.chars().next().unwrap() as u8 - 'a' as u8 + 1;
    let y_coord = coord_lower[1..].parse::<u8>().unwrap_or(0);
    if is_legal_move(&obj, x_coord, y_coord) {
        make_move(obj, x_coord, y_coord, colour);
        println!("= ");
    } else {
        println!("? illegal move");
    }
}