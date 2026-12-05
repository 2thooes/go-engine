use crate::EngineStructs;
use std::io;
use std::io::Write;

pub fn show_board(obj:&EngineStructs){
    if obj.current_size == 19{
        let last_index = &obj.board19_moves.len() - 1;
        show_board19(&obj.board19_moves[last_index]);
    }
    else if obj.current_size == 13{
        let last_index = &obj.board13_moves.len() - 1;
        show_board13(&obj.board13_moves[last_index]);
    }
    else {
        let last_index = &obj.board9_moves.len() - 1;
        show_board9(&obj.board9_moves[last_index]);
    }
}

fn show_board9(array: &[[u8;9];9]){
    println!("  A  B  C  D  E  F  G  H  J");
    for i in 0..9{
        print!("{}",9-i);
        for j in 0..9{
            let mut symbol:char = '*';
            if array[i][j] == 1{
                symbol = 'O';
            }
            if array[i][j] == 2{
                symbol = 'X';
            }
            print!(" {} ",symbol);
        }
        println!("{}",9-i);
    }
    println!("  A  B  C  D  E  F  G  H  J");
    io::stdout().flush().unwrap();
}

fn show_board13(array: &[[u8;13];13]){
    println!("   A  B  C  D  E  F  G  H  J  K  L  M  N");
    for i in 0..13{
        print!("{}",13-i);
        if i>3 {print!(" ")};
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
        println!("{}",13-i);
    }
    println!("   A  B  C  D  E  F  G  H  J  K  L  M  N");
    io::stdout().flush().unwrap();
}

fn show_board19(array: &[[u8;19];19]){
    println!("   A  B  C  D  E  F  G  H  J  K  L  M  N  O  P  Q  R  S  T");
    for row in 0..19{
        print!("{}",19-row);
        if row>9 {print!(" ")};
        for j in 0..19{
            let mut symbol:char = '*';
            if array[19 - row -1][j] == 1{
                symbol = 'O';
            }
            if array[19 - row - 1][j] == 2{
                symbol = 'x';
            }
            print!(" {} ",symbol);
        }
        println!("{}",19-row);
    }
    println!("   A  B  C  D  E  F  G  H  J  K  L  M  N  O  P  Q  R  S  T");
    io::stdout().flush().unwrap();
}