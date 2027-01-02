use go_core::{EngineStructs};
use sgf_parse::go::{parse, Move, Prop};
use std::{error::Error, fs};
use crate::CONFIG;

//counts amount of the files
pub fn count_files_in_dir(dir_name: &str,size:usize) -> u32{
    let mut files_amount = 0;
    if let Ok(entries) = fs::read_dir(format!("{}/{}x{}",dir_name,size,size)) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    files_amount += 1;
                }
            }
        }
    }
    files_amount
}

//Loads moves from sgf
pub fn game_data_from_sgf(obj: &EngineStructs,is_black_won: &mut bool, id: u32,folder: &str) -> Result<Vec<(String,u8,u8)>, Box<dyn Error>> {
    let text = fs::read_to_string(format!("{}/{}x{}/{}.sgf",folder,obj.board_info.size,obj.board_info.size,id))?;
    let collection = parse(&text)?;

    let mut result: Option<bool> = None;

    let mut moves:Vec<(String,u8,u8)> = vec![];
    for game_tree in &collection {
        for node in game_tree.main_variation() {
            for prop in node.properties() {
                match prop {
                    Prop::B(Move::Move(p)) => moves.push(("B".to_string(),p.x,p.y)),
                    Prop::W(Move::Move(p)) => moves.push(("W".to_string(),p.x,p.y)),
                    Prop::B(Move::Pass) => moves.push(("B".to_string(),CONFIG.pass_magic_number,CONFIG.pass_magic_number)),
                    Prop::W(Move::Pass) => moves.push(("W".to_string(),CONFIG.pass_magic_number,CONFIG.pass_magic_number)),
                    Prop::RE(re) => {
                        let r = re.text.trim().to_uppercase();
                        if r.starts_with('B') {
                            result = Some(true);
                        } else if r.starts_with('W') {
                            result = Some(false);
                        }
                        // "0", "Draw", "?" or empty return result = None
                    }
                    _ => {}
                }
            }
        }
    }
    *is_black_won = result.ok_or_else(|| format!("sgf {id}: no winner in RE"))?;
    Ok(moves)
}

