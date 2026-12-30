
use crate::net::Net;
use crate::net_config::NetConfig;
use burn::tensor::Device;

#[derive(Debug, Clone, PartialEq,Eq)]
pub struct Board{
    pub cells: Vec<u8>,
}

#[derive(Clone)]
pub struct BoardInfo{
    pub board: Vec<Board>,
    pub size: usize,
    pub komi: f32,
    pub white_capture: i16,
    pub black_capture: i16,
    pub history: Vec<String>,
}

#[derive(Clone)]
pub struct EngineStructs{
    pub device: Device,
    pub net: Net,
    pub board_info: BoardInfo,
}
//Default constructor for Engine Struct
impl Default for EngineStructs{
    fn default() -> Self{
        let device = Device::default();
        Self{
            net: NetConfig::new()
                .with_size(19)
                .with_in_channels(14)
                .with_channels(32)
                .init(&device),
            device,
            board_info: BoardInfo{
                board:vec![Board{cells: vec![0; 19*19]}],
                size: 19,
                komi: 6.5,
                white_capture: 0,
                black_capture: 0, 
                history: vec![],
            }
        }
    }
}

impl Default for BoardInfo{
    fn default() -> Self{
        Self{
            board: vec![Board{cells: vec![0; 19*19]}],      
            size: 19,
            komi: 6.5,
            white_capture: 0,
            black_capture: 0,
            history: vec![],
        }
    }
}

impl EngineStructs{
    
    //Changes the size of board
    pub fn change_size(&mut self, new_size: usize) {
        self.net = NetConfig::new()
            .with_size(new_size)
            .with_channels(32)
            .with_in_channels(14)
            .with_value_hidden(64)
            .init(&self.device);

        self.board_info.size = new_size;
        self.board_info.clear();
        self.board_info.history = vec![];
        
    }
    //Clears the board
    pub fn clear(&mut self) {
        self.net = NetConfig::new()
            .with_size(self.board_info.size)
            .with_channels(32)
            .with_in_channels(14)
            .with_value_hidden(64)
            .init(&self.device);
        self.board_info.clear();
    } 
}
 

impl BoardInfo {
    #[inline] 
    pub fn get(&self,idx: usize, y: usize, x: usize) -> u8 { 
        self.board[idx].cells[y * self.size + x] 
    }

    #[inline] 
    pub fn put(&mut self,idx: usize, y: usize, x: usize, value: u8) { 
        self.board[idx].cells[y * self.size + x] = value;
    }

    pub fn last_ind(&self) -> usize {
        self.board.len() - 1
    }

    pub fn make_move(&mut self, x: u8, y: u8, colour: &str) {
        let stone_value = if colour.to_lowercase() == "b" || colour.to_lowercase() == "black" { 1 } else { 2 };
        let last_index = self.last_ind();
        let mut next_board = self.board[last_index].clone();
        if x != 99 && y != 99{
            next_board.cells[y as usize * self.size + x as usize] = stone_value;
        }
        self.board.push(next_board);
        self.resolve_captures(colour);

        
    }

    fn test_liberties(&mut self, x: usize, y: usize, my_colour: u8, visited: &mut Vec<(u8, u8)>) -> bool{

        if self.get(self.last_ind(), y as usize, x as usize) == 0{
            return true;
        }

        if self.get(self.last_ind(), y as usize, x as usize) != my_colour{
            return false;
        }
        visited.push((x as u8, y as u8));
        let mut left_res:bool = false;
        let mut right_res:bool = false;
        let mut up_res:bool = false;
        let mut down_res:bool = false;
        
        if my_colour == self.get(self.last_ind(), y as usize, x as usize){
            if y > 0 && !visited.contains(&(x as u8, y as u8-1)){
                up_res = self.test_liberties(x as usize, y as usize-1, my_colour, visited);
            }
            if y < self.size-1 && !visited.contains(&(x as u8, y as u8+1)){
                down_res = self.test_liberties(x as usize, y as usize+1, my_colour, visited);
            }
            if x > 0 && !visited.contains(&(x as u8-1, y as u8)){
                left_res = self.test_liberties(x as usize-1, y as usize, my_colour, visited);
            }
            if x < self.size-1 && !visited.contains(&(x as u8+1, y as u8)){
                right_res = self.test_liberties(x as usize+1, y as usize, my_colour, visited);
            }

        }
        left_res || right_res || up_res || down_res
    }

    pub fn resolve_captures(&mut self, colour: &str) {
        let is_black = colour.eq_ignore_ascii_case("b") || colour.eq_ignore_ascii_case("black");
        let my_num: u8 = if is_black { 1 } else { 2 };
        let enemy_num: u8 = if is_black { 2 } else { 1 };
        let last_idx = self.last_ind();

        let mut enemy_kill = false;
        let mut visited = Vec::<(u8, u8)>::new();

        for y in 0..self.size {
            for x in 0..self.size {
                if self.get(last_idx, y, x) == enemy_num {
                    if !self.test_liberties(x, y, enemy_num, &mut visited) {
                        enemy_kill = true;
                        let killed = visited.len() as i16;
                        for &(vx, vy) in &visited {
                            self.put(last_idx, vy as usize, vx as usize, 0);
                        }
                        if is_black {
                            self.black_capture += killed;
                        } else {
                            self.white_capture += killed;
                        }
                    }
                    visited.clear();
                }
            }
        }

        if !enemy_kill {
            for y in 0..self.size {
                for x in 0..self.size {
                    if self.get(last_idx, y, x) == my_num {
                        if !self.test_liberties(x, y, my_num, &mut visited) {
                            let killed = visited.len() as i16;
                            for &(vx, vy) in &visited {
                                self.put(last_idx, vy as usize, vx as usize, 0);
                            }
                            if is_black {
                                self.white_capture += killed;
                            } else {
                                self.black_capture += killed;
                            }
                        }
                        visited.clear();
                    }
                }
            }
        }
    }


    pub fn clear(&mut self){
        self.white_capture = 0;
        self.black_capture = 0;
        self.board = vec![Board{cells: vec![0; self.size*self.size]}]
    }
}