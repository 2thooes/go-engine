use crate::EngineStructs;
use std::io;
use std::io::Write;

pub fn show_board(obj:&EngineStructs){
    if obj.current_size == 19{

        show_board19(&obj.board19);
    }
    else if obj.current_size == 13{
        show_board13(&obj.board13);
    }
    else {
        show_board9(&obj.board9);
    }
}

fn show_board9(array: &[[u8;9];9]){
    println!("  -------------------------  ");
    for i in 0..9{
        print!("|");
        for j in 0..9{
            let mut symbol:char = '*';
            if array[i][j] == 1{
                symbol = 'O';
            }
            if array[i][j] == 2{
                symbol = 'x';
            }
            print!(" {} ",symbol);
        }
        println!("|");
    }
    println!("  -------------------------  ");
    io::stdout().flush().unwrap();
}

fn show_board13(array: &[[u8;13];13]){
    println!("  -------------------------------------");
    for i in 0..13{
        print!("|");
        for j in 0..13{
            let mut symbol:char = '*';
            if array[i][j] == 1{
                symbol = 'O';
            }
            if array[i][j] == 2{
                symbol = 'x';
            }
            print!(" {} ",symbol);
        }
        println!("|");
    }
    println!("  -------------------------------------");
    io::stdout().flush().unwrap();
}

fn show_board19(array: &[[u8;19];19]){
    println!("  -------------------------------------------------------");
    for i in 0..19{
        print!("|");
        for j in 0..19{
            let mut symbol:char = '*';
            if array[i][j] == 1{
                symbol = 'O';
            }
            if array[i][j] == 2{
                symbol = 'x';
            }
            print!(" {} ",symbol);
        }
        println!("|");
    }
    println!("  -------------------------------------------------------");
    io::stdout().flush().unwrap();
}