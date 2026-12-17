use crate::EngineStructs;
use std::io;
use std::io::Write;

//Just shows board
pub fn show_board(obj:&EngineStructs){
    let letters = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T'];
    let size = obj.size;
    print!("   ");
    for i in 0..size{
        print!(" {} ", letters[i as usize]);
    }
    println!();
    for y in 0..size{
        print!("{:>2} ", size - y);
        for x in 0..size{
            let last_idx = obj.last_ind();
            let cell_value = obj.get(last_idx, y as usize, x as usize);
            let cell_char = match cell_value {
                0 => '.',
                1 => 'X',
                2 => 'O',
                _ => '?',
            };
            print!(" {} ", cell_char);
        }
        print!("{:>2} ", size - y);
        if size - y == 2 {
            print!("\tWHITE (O) has captured {} stones", obj.white_capture);
        } 
        if size - y == 1 {
            print!("\tBLACK (X) has captured {} stones", obj.black_capture);
        }
        println!();
    }
    print!("   ");
    for i in 0..size{
        print!(" {} ", letters[i as usize]);
    }
    println!();
    io::stdout().flush().unwrap();
}