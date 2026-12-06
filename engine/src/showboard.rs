use crate::EngineStructs;
use std::io;
use std::io::Write;

pub fn show_board(obj:&EngineStructs){
    let letters = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T'];
    let size = obj.board[obj.board.len() - 1].size;
    for i in 0..size{
        print!("{} ", letters[i as usize]);
    }
    for y in 0..size{
        print!("{:>2} ", size - y);
        for x in 0..size{
            let cell_value = obj.board[obj.board.len() - 1].get(y as usize, x as usize);
            let cell_char = match cell_value {
                0 => '.',
                1 => 'X',
                2 => 'O',
                _ => '?',
            };
            print!("{} ", cell_char);
        }
        println!();
    }
    for i in 0..size{
        print!("{} ", letters[i as usize]);
    }
    io::stdout().flush().unwrap();
}