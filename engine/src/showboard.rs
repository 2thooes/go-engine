use crate::EngineStructs;
use std::io;
use std::io::Write;

//Just shows board
pub fn show_board(obj:&EngineStructs){
    let letters = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T'];
    let size = obj.board_info.size;
    eprint!("   ");
    for i in 0..size{
        eprint!(" {} ", letters[i as usize]);
    }
    eprintln!();
    for y in 0..size{
        eprint!("{:>2} ", size - y);
        for x in 0..size{
            let last_idx = obj.board_info.last_ind();
            let cell_value = obj.board_info.get(last_idx, y as usize, x as usize);
            let cell_char = match cell_value {
                0 => '.',
                1 => 'X',
                2 => 'O',
                _ => '?',
            };
            eprint!(" {} ", cell_char);
        }
        eprint!("{:>2} ", size - y);
        if size - y == 2 {
            eprint!("\tWHITE (O) has captured {} stones", obj.board_info.white_capture);
        } 
        if size - y == 1 {
            eprint!("\tBLACK (X) has captured {} stones", obj.board_info.black_capture);
        }
        eprintln!();
    }
    eprint!("   ");
    for i in 0..size{
        eprint!(" {} ", letters[i as usize]);
    }
    eprintln!();
    io::stdout().flush().unwrap();
}