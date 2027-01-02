use crate::engine_structs::EngineStructs;
use crate::CONFIG;

pub fn is_legal_move(obj: &EngineStructs, x: u8, y: u8, colour: &str) -> bool {
    // Check if the board is empty
    if obj.board_info.board.is_empty() {
        return false;
    }
    let size = obj.board_info.size;

    // Check if the coordinates are within bounds and the position is empty
    if x >= size as u8 || y >= size as u8 {
        return false;
    }
    let last_idx = obj.board_info.last_ind();
    if obj.board_info.get(last_idx, y as usize, x as usize) != 0 {
        return false;
    }
    // Check if the move is a suicide move
    let mut temp_info = obj.board_info.clone();
    let enemy_captures = if colour.to_lowercase() == "b" || colour.to_lowercase() == "black" { temp_info.black_capture } else { temp_info.white_capture };
    temp_info.make_move(x,y,colour);
    let new_enemy_captures = if colour.to_lowercase() == "b" || colour.to_lowercase() == "black" { temp_info.black_capture } else { temp_info.white_capture };
    if enemy_captures > new_enemy_captures {
        return false;
    }

    //Check if the position repeating itself
    if obj.board_info.board.contains(&temp_info.board[temp_info.last_ind()]) {
        return false;
    }
    true
}

fn transform_coord(sym: &u8, x: usize, y: usize, size: usize) -> (usize, usize) {
    let last = size - 1;
    match sym {
        // 1:(0°)
        1 => (x, y),
        // 2: 90° clockwise
        2 => (last - y, x),
        // 3: 180°
        3 => (last - x, last - y),
        // 4: 270° clockwise
        4 => (y, last - x),
        // 5: horizontal reflection
        5 => (last - x, y),
        // 6: vertical reflection 
        6 => (x, last - y),
        // 7: Reflection by main diagonal
        7 => (y, x),
        // 8: reflection by side diagonal
        8 | _ => (last - y, last - x),
    }
}

//This function is filling the vector, but turned by rotation argument.
pub fn rotation(data: Vec<f32>, channels: usize, size: usize,rotation: &u8) -> Vec<f32> {
    let plane_size = size * size;
    debug_assert_eq!(data.len(), channels * plane_size);

    if *rotation == 1 {//If we have default rotation, we just dont nned to rotate
        return data;
    }

    let mut out = vec![0.0f32; data.len()];
    for c in 0..channels {
        let base = c * plane_size;
        for y in 0..size {
            for x in 0..size {
                let (nx, ny) = transform_coord(rotation, x, y, size);
                let src_idx = base + y * size + x;
                let dst_idx = base + ny * size + nx;
                out[dst_idx] = data[src_idx];
            }
        }
    }

    out
}

//Translates the last boardstate to vector, which will go to network input
pub fn get_net_input(obj: &EngineStructs,sym: &u8) -> Vec<f32> {
    let size: usize = obj.board_info.size;
    let plane_size = size * size;
    let len:u16 = obj.board_info.board.len() as u16;
    let is_black:bool = len % 2 == 1;
    let my_colour = if is_black { "b" } else { "w" };
    let enemy_colour = if is_black { "w" } else { "b" };
    let channels: usize = CONFIG.input_channels;
    let mut data: Vec<f32> = Vec::with_capacity(channels * plane_size);
    //first 8 planes are the last 4 moves
    for i in 0..4 as u16 {

        let len:usize = obj.board_info.last_ind();
        let mut black_stones: Vec<u8> = vec![0; size * size];
        let mut white_stones: Vec<u8> = vec![0; size * size];
        let current_board_ind = if len >= i as usize { len - i as usize } else { 0 };
        for j in 0..size {
            for k in 0..size {
                if obj.board_info.get(current_board_ind, j, k) == 2{
                    white_stones[j * size + k] = 1;
                    black_stones[j * size + k] = 0;
                }
                else if obj.board_info.get(current_board_ind, j, k) == 1{
                    white_stones[j * size + k] = 0;
                    black_stones[j * size + k] = 1;
                }
                else{
                    white_stones[j * size + k] = 0;
                    black_stones[j * size + k] = 0;
                }
            }
        }
        if is_black == false{
            data.extend(white_stones.iter().map(|&v| v as f32));
            data.extend(black_stones.iter().map(|&v| v as f32));
        }
        else{
            data.extend(black_stones.iter().map(|&v| v as f32));
            data.extend(white_stones.iter().map(|&v| v as f32));
        }
    }
    //9th plane for the komi value, normalized by 15.0 
    let mut komi_plane = vec![obj.board_info.komi/15.0; plane_size];
    data.append(&mut komi_plane);
    //10th plane for my colour, 1 for black, 0 for white
    let mut color_plane = vec![];

    if is_black == true{
        color_plane = vec![1.0; plane_size];
    }
    else{
        color_plane = vec![0.0; plane_size];
    }
    data.append(&mut color_plane);
    //11th plane for legal moves, 1 for legal, 0 for illegal
    
    for y in 0..size as u8 {
        for x in 0..size as u8 {
            if is_legal_move(obj, x, y, my_colour) {
                data.push(1.0);
            } else {
                data.push(0.0);
            }
        }
    }

    //12th plane: enemy's last move.
    // The enemy stone is opposite to the colour whose turn it is now.
    let enemy_stone = if is_black == true { 2 } else { 1 }; // 1=black, 2=white
    let mut last_enemy_move = vec![0.0; plane_size];

    if obj.board_info.board.len() >= 2 {
        let previous_board_ind = obj.board_info.last_ind() - 1;
        let current_board_ind = obj.board_info.last_ind();
        for y in 0..size {
            for x in 0..size {
                if obj.board_info.get(previous_board_ind, y, x) == 0 && obj.board_info.get(current_board_ind, y, x) == enemy_stone {
                    last_enemy_move[y * size + x] = 1.0;
                }
            }
        }
    }
    data.append(&mut last_enemy_move);
    //13th plane for placements,which can kill any enemy group
    //14th plane for placements,which can kill my group
    let mut dangers_to_enemy = vec![0.0; plane_size];
    let mut dangers_to_me = vec![0.0; plane_size];
    for y in 0..size {
        for x in 0..size{
            let enemy_is_white = enemy_colour.eq_ignore_ascii_case("w") || enemy_colour.eq_ignore_ascii_case("white");
            let my_is_white = my_colour.eq_ignore_ascii_case("w") || my_colour.eq_ignore_ascii_case("white");

            if is_legal_move(obj, x as u8, y as u8, my_colour) {
                let mut temp = obj.clone();
                temp.board_info.make_move(x as u8, y as u8, my_colour);
                let captured_enemy = if !enemy_is_white {
                    temp.board_info.white_capture > obj.board_info.white_capture
                } else {
                    temp.board_info.black_capture > obj.board_info.black_capture
                };
                if captured_enemy {
                    dangers_to_enemy[y * size + x] = 1.0;
                }
            }

            if is_legal_move(obj, x as u8, y as u8, enemy_colour) {
                let mut temp = obj.clone();
                temp.board_info.make_move(x as u8, y as u8, enemy_colour);
                let captured_me = if !my_is_white {
                    temp.board_info.white_capture > obj.board_info.white_capture
                } else {
                    temp.board_info.black_capture > obj.board_info.black_capture
                };
                if captured_me {
                    dangers_to_me[y * size + x] = 1.0;
                }
            }
        }
    }
    data.append(&mut dangers_to_enemy);
    data.append(&mut dangers_to_me);

    for i in 0..channels{
        for y in 0..size{
            for x in 0..size{
                print!(" {} ",data[i*size*size + y*size + x]);
            }
            println!();
        }
        println!();
    }
    rotation(data,channels,size,sym)
}

pub fn get_policy_output(x:u8,y:u8,size:usize,sum:&u8) -> usize{
    if x == CONFIG.pass_magic_number && y == CONFIG.pass_magic_number {
        return size * size;
    }
    let (newx, newy) = transform_coord(sum,x.into(),y.into(),size);
    (newy as usize) * size + (newx as usize)
}

pub fn get_value_output(is_black_won:bool, obj: &EngineStructs) -> f32{
    if (obj.board_info.board.len() % 2) as u8 == !is_black_won as u8{
        return 1 as f32;
    }
    -1 as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- helpers ----------

    fn parse_board(rows: &[&str]) -> Board {
        let cells = rows
            .iter()
            .flat_map(|r| r.chars().filter(|c| !c.is_whitespace()))
            .map(|ch| match ch {
                '.' => 0u8,
                'X' => 1,
                'O' => 2,
                other => panic!("unknown char in diagram: {other}"),
            })
            .collect();
        Board { cells }
    }

    /// Checks if last position is current one.
    fn make_engine(history: &[&[&str]]) -> EngineStructs {
        let size = history[0].len();
        let board: Vec<Board> = history.iter().map(|h| parse_board(h)).collect();
        for b in &board {
            assert_eq!(b.cells.len(), size * size, "diagram must be square");
        }
        let device = Device::default();
        let net = NetConfig::new()
            .with_size(size)
            .with_channels(1)
            .with_in_channels(1)
            .with_value_hidden(1)
            .init(&device);
        EngineStructs {
            device,
            net,
            komi: 6.5,
            size,
            board,
            white_capture: 0,
            black_capture: 0,
        }
    }

    /// One position without history.
    fn pos(rows: &[&str]) -> EngineStructs {
        make_engine(&[rows])
    }

    /// Tunnel to is_legal_move.
    fn legal(e: &EngineStructs, x: u8, y: u8, colour: &str) -> bool {
        is_legal_move(e, x, y, colour)
    }

    const B: &str = "b";
    const W: &str = "w";

    const EMPTY5: [&str; 5] = [".....", ".....", ".....", ".....", "....."];

    // ---------- borders ----------

    #[test]
    fn empty_board_all_points_legal_for_both_colours() {
        let e = pos(&EMPTY5);
        for colour in [B, W] {
            for y in 0..5u8 {
                for x in 0..5u8 {
                    assert!(legal(&e, x, y, colour), "({x},{y}) {colour} should be legal");
                }
            }
        }
    }

    #[test]
    fn out_of_bounds_is_illegal() {
        let e = pos(&EMPTY5);
        for colour in [B, W] {
            assert!(!legal(&e, 5, 0, colour));
            assert!(!legal(&e, 0, 5, colour));
            assert!(!legal(&e, 5, 5, colour));
            assert!(!legal(&e, 255, 0, colour));
            assert!(!legal(&e, 0, 255, colour));
            assert!(!legal(&e, 255, 255, colour));
        }
    }

    #[test]
    fn works_on_9x9_and_19x19() {
        let rows9 = vec!["........."; 9];
        let e = pos(&rows9);
        assert!(legal(&e, 8, 8, B));
        assert!(!legal(&e, 9, 8, B));

        let rows19 = vec!["..................."; 19];
        let e = pos(&rows19);
        assert!(legal(&e, 18, 18, W));
        assert!(!legal(&e, 19, 0, W));
    }

    #[test]
    fn empty_history_is_illegal_without_panic() {
        let mut e = pos(&EMPTY5);
        e.board.clear();
        assert!(!legal(&e, 0, 0, B));
        assert!(!legal(&e, 0, 0, W));
    }

    // ---------- Colour ----------

    #[test]
    fn colour_accepts_all_spellings() {
        let e = pos(&EMPTY5);
        for colour in ["b", "B", "black", "Black", "w", "W", "white", "White"] {
            assert!(legal(&e, 2, 2, colour), "colour {colour}");
        }
    }

    #[test]
    fn colour_does_not_depend_on_history_length() {
        let rows = [".X...", "X....", ".....", ".....", "....."];
        let short = pos(&rows);
        let long = make_engine(&[&EMPTY5, &EMPTY5, &rows]);
        assert_eq!(legal(&short, 0, 0, B), legal(&long, 0, 0, B));
        assert_eq!(legal(&short, 0, 0, W), legal(&long, 0, 0, W));
        assert!(legal(&long, 0, 0, B));
        assert!(!legal(&long, 0, 0, W));
    }

    // ---------- Is taken ----------

    #[test]
    fn occupied_points_are_illegal_for_both_colours() {
        let e = pos(&[".....", ".X...", "..O..", ".....", "....."]);
        for colour in [B, W] {
            assert!(!legal(&e, 1, 1, colour));
            assert!(!legal(&e, 2, 2, colour));
        }
    }

    #[test]
    fn corners_occupied_detected() {
        let e = pos(&["X...O", ".....", ".....", ".....", "O...X"]);
        for colour in [B, W] {
            assert!(!legal(&e, 0, 0, colour));
            assert!(!legal(&e, 4, 0, colour));
            assert!(!legal(&e, 0, 4, colour));
            assert!(!legal(&e, 4, 4, colour));
        }
    }

    #[test]
    fn x_is_column_y_is_row() {
        let e = pos(&["...X.", ".....", ".....", ".....", "....."]);
        assert!(!legal(&e, 3, 0, B));
        assert!(legal(&e, 0, 3, B));
    }

    #[test]
    fn uses_latest_position_not_first() {
        let first = [".....", ".O...", ".....", ".....", "....."];
        let e = make_engine(&[&first, &EMPTY5]);
        assert!(legal(&e, 1, 1, B));

        let e = make_engine(&[&EMPTY5, &first]);
        assert!(!legal(&e, 1, 1, B));
    }

    #[test]
    fn function_does_not_mutate_state() {
        let e = pos(&[".O...", "O....", ".....", ".....", "....."]);
        let before = e.board[0].cells.clone();
        let _ = legal(&e, 0, 0, B);
        let _ = legal(&e, 2, 2, W);
        assert_eq!(e.board[0].cells, before, "cells changed");
        assert_eq!(e.board.len(), 1, "history length changed");
        assert_eq!(e.black_capture, 0, "black_capture changed");
        assert_eq!(e.white_capture, 0, "white_capture changed");
    }

    // ---------- suiside ----------

    #[test]
    fn suicide_in_corner_is_illegal() {
        let e = pos(&[".O...", "O....", ".....", ".....", "....."]);
        assert!(!legal(&e, 0, 0, B));
    }

    #[test]
    fn suicide_in_corner_is_illegal_for_white_too() {
        let e = pos(&[".X...", "X....", ".....", ".....", "....."]);
        assert!(!legal(&e, 0, 0, W));
    }

    #[test]
    fn suicide_on_edge_is_illegal() {
        let e = pos(&[".....", ".....", ".O...", "O.O..", ".O..."]);
        assert!(!legal(&e, 1, 3, B));
    }

    #[test]
    fn suicide_in_center_eye_is_illegal() {
        let e = pos(&[".....", "..O..", ".O.O.", "..O..", "....."]);
        assert!(!legal(&e, 2, 2, B));
    }

    #[test]
    fn filling_last_liberty_of_own_group_is_illegal() {
        let e = pos(&[".XO..", "XXO..", "OOO..", ".....", "....."]);
        assert!(!legal(&e, 0, 0, B));
    }

    #[test]
    fn joining_own_group_with_other_liberties_is_legal() {
        let e = pos(&[".X...", "XX...", ".....", ".....", "....."]);
        assert!(legal(&e, 0, 0, B));
    }

    #[test]
    fn point_is_suicide_for_one_colour_but_legal_for_other() {
        let e = pos(&[".X...", "X....", ".....", ".....", "....."]);
        assert!(legal(&e, 0, 0, B));
        assert!(!legal(&e, 0, 0, W));
    }

    // ---------- capture ----------

    #[test]
    fn capturing_move_without_own_liberties_is_legal() {
        let e = pos(&[".OX..", "OX...", "X....", ".....", "....."]);
        assert!(legal(&e, 0, 0, B));
    }

    #[test]
    fn capturing_group_by_filling_its_last_liberty_is_legal() {
        let e = pos(&[".OX..", "OOX..", "XXX..", ".....", "....."]);
        assert!(legal(&e, 0, 0, B));
    }

    #[test]
    fn same_point_is_capture_for_white_suicide_for_black() {
        let e = pos(&[".XO..", "XXO..", "OOO..", ".....", "....."]);
        assert!(!legal(&e, 0, 0, B));
        assert!(legal(&e, 0, 0, W));
    }

    #[test]
    fn not_a_capture_if_group_keeps_a_liberty() {
        let e = pos(&[".O...", "O....", "X....", ".....", "....."]);
        assert!(!legal(&e, 0, 0, B));
    }

    // ---------- ko ----------

    const KO_BEFORE: [&str; 5] = [".XO..", "XO.O.", ".XO..", ".....", "....."];
    const KO_AFTER: [&str; 5] = [".XO..", "X.XO.", ".XO..", ".....", "....."];

    #[test]
    fn ko_immediate_recapture_is_illegal() {
        let e = make_engine(&[&KO_BEFORE, &KO_AFTER]);
        assert!(!legal(&e, 1, 1, W));
    }

    #[test]
    fn ko_other_moves_remain_legal() {
        let e = make_engine(&[&KO_BEFORE, &KO_AFTER]);
        assert!(legal(&e, 4, 4, W));
        assert!(legal(&e, 0, 4, W));
        assert!(legal(&e, 4, 0, W));
    }

    #[test]
    fn ko_recapture_is_legal_after_ko_threat_exchange() {
        let p2 = [".XO..", "X.XO.", ".XO..", ".....", "....O"];
        let p3 = [".XO..", "X.XO.", ".XO..", ".....", "X...O"];
        let e = make_engine(&[&KO_BEFORE, &KO_AFTER, &p2, &p3]);
        assert!(legal(&e, 1, 1, W));
    }

    #[test]
    fn same_shape_without_history_is_not_ko() {
        let e = pos(&KO_AFTER);
        assert!(legal(&e, 1, 1, W));
    }
}