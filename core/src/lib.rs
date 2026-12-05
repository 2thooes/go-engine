use burn::{
    nn::{
        conv::{Conv2d, Conv2dConfig},
        Linear, LinearConfig, PaddingConfig2d, Relu,Tanh,
    },
    prelude::*,
    tensor::Device,
};
use std::{thread, time::Duration};

#[derive(Module, Debug)]
pub struct Net {
    conv1: Conv2d,
    conv2: Conv2d,
    conv3: Conv2d,
    conv4: Conv2d,
    policy_fc: Linear,
    value_fc1: Linear,
    value_fc2: Linear,
    act: Relu,
    tanh: Tanh,
    #[module(skip)]
    channels: usize,
    #[module(skip)]
    size: usize,
}

impl Net {
    /// x: [batch, in_channels, size, size] -> logits: [batch, size*size + 1]
    pub fn forward(&self, x: Tensor<4>) -> (Tensor<2>, Tensor<2>) {
        let [batch, _, _, _] = x.dims();
        let x = self.act.forward(self.conv1.forward(x));
        let x = self.act.forward(self.conv2.forward(x));
        let x = self.act.forward(self.conv3.forward(x));
        let x = self.act.forward(self.conv4.forward(x));

        let flat = x.reshape([batch, self.channels * self.size * self.size]);
        let policy_logits = self.policy_fc.forward(flat.clone());
        let v = self.act.forward(self.value_fc1.forward(flat));
        let value = self.tanh.forward(self.value_fc2.forward(v));

        (policy_logits, value)
    }
}

#[derive(Config, Debug)]
pub struct NetConfig {
    #[config(default = 32)]
    pub channels: usize,
    #[config(default = 19)]
    pub size: usize,
    #[config(default = 12)]
    pub in_channels: usize,
    #[config(default = 64)]
    pub value_hidden: usize,
}

impl NetConfig {
    pub fn init(&self, device: &Device) -> Net {
        let c = self.channels;
        let n = self.size;
        let flat_dim = c * n * n;
        let conv = |inp: usize, out: usize| {
            Conv2dConfig::new([inp, out], [3, 3])
                .with_padding(PaddingConfig2d::Same)
                .init(device)
        };

        Net {
            conv1: conv(self.in_channels, c),
            conv2: conv(c, c),
            conv3: conv(c, c),
            conv4: conv(c, c),
            policy_fc: LinearConfig::new(flat_dim, n * n + 1).init(device),
            value_fc1: LinearConfig::new(flat_dim, self.value_hidden).init(device),
            value_fc2: LinearConfig::new(self.value_hidden, 1).init(device),
            act: Relu::new(),
            tanh: Tanh::new(),
            channels: c,
            size: n,
        }
    }
}

pub struct EngineStructs{
    pub device: Device,
    pub net: Net,
    pub komi: f32,
    pub current_size: u8,
    pub board9_moves: Vec<[[u8;9];9]>,
    pub board13_moves: Vec<[[u8;13];13]>,
    pub board19_moves: Vec<[[u8;19];19]>,
    pub white_capture: u16,
    pub black_capture: u16,
}

impl Default for EngineStructs{
    fn default() -> Self{
        let device = Device::default();
        Self{
        net: NetConfig::new()
            .with_size(19)
            .with_in_channels(12)
            .with_channels(32)
            .init(&device),
        device,
        komi: 6.5,
        current_size: 19,
        board9_moves: vec![[[0;9];9]],
        board13_moves: vec![[[0;13];13]],
        board19_moves: vec![[[0;19];19]],
        white_capture: 0,
        black_capture: 0,
        }
    }
}

fn push_board<const N: usize>(data: &mut Vec<f32>, board: &[[u8; N]; N]) {
    for row in board {
        for &cell in row {
            data.push(cell as f32);
        }
    }
}

pub fn is_legal_move(obj: &EngineStructs, x: u8, y: u8) -> bool {
    let size = obj.current_size;
    if x < 0 || x >= size || y < 0 || y >= size {
        return false;
    }
    match size {
        19 => {
            if obj.board19_moves[obj.board19_moves.len() - 1][(y ) as usize][(x ) as usize] != 0 {
                return false;
            }
        }
        13 => {
            if obj.board13_moves[obj.board13_moves.len() - 1][(y) as usize][(x ) as usize] != 0 {
                return false;
            }
        }
        9 => {
            if obj.board9_moves[obj.board9_moves.len() - 1][(y) as usize][(x) as usize] != 0 {
                return false;
            }
        }
        _ => return false,
    }
    true
}

pub fn get_net_input(obj: & EngineStructs) -> Tensor<4> {
    println!("{:?}",obj.board9_moves[obj.board9_moves.len() - 1]);
    let channels: usize = 12;
    let size: usize = obj.current_size as usize;
    let mut data: Vec<f32> = Vec::with_capacity(channels * size * size);
    //first 8 planes are the last 4 moves
    for i in 0..4 as u16 {
        match obj.current_size {
            19 => {
                let len = obj.board19_moves.len() as u16;
                let idx = len.saturating_sub(1 + i) as usize;
                let board = obj.board19_moves.get(idx).unwrap_or(&obj.board19_moves[0]);
                let mut black_stones: [[u8;19];19] = [[0;19];19];
                let mut white_stones: [[u8;19];19] = [[0;19];19];
                for j in 0..size {
                    for k in 0..size {
                        if board[j][k] == 2{
                            white_stones[j][k] = 1;
                            black_stones[j][k] = 0;
                        }
                        else if board[j][k] == 1{
                            white_stones[j][k] = 0;
                            black_stones[j][k] = 1;
                        }
                        else{
                            white_stones[j][k] = 0;
                            black_stones[j][k] = 0;
                        }
                        
                    }
                }
                if obj.board19_moves.len() as u8 % 2 == 1{
                    push_board::<19>(&mut data, &white_stones);
                    push_board::<19>(&mut data, &black_stones);
                }
                else{
                    push_board::<19>(&mut data, &black_stones);
                    push_board::<19>(&mut data, &white_stones);
                }
            }
            13 => {
                let len = obj.board13_moves.len() as u16;
                let idx = len.saturating_sub(1 + i) as usize;
                let board = obj.board13_moves.get(idx).unwrap_or(&obj.board13_moves[0]);
                let mut black_stones: [[u8;13];13] = [[0;13];13];
                let mut white_stones: [[u8;13];13] = [[0;13];13];
                for j in 0..size {
                    for k in 0..size {
                        if board[j][k] == 2{
                            white_stones[j][k] = 1;
                            black_stones[j][k] = 0;
                        }
                        else if board[j][k] == 1{
                            white_stones[j][k] = 0;
                            black_stones[j][k] = 1;
                        }
                        else{
                            white_stones[j][k] = 0;
                            black_stones[j][k] = 0;
                        }
                        
                    }
                }
                if obj.board13_moves.len() as u8 % 2 == 1{
                    push_board::<13>(&mut data, &white_stones);
                    push_board::<13>(&mut data, &black_stones);
                }
                else{
                    push_board::<13>(&mut data, &black_stones);
                    push_board::<13>(&mut data, &white_stones);
                }
            }
            9 => {
                let len = obj.board9_moves.len() as u16;
                let idx = len.saturating_sub(1 + i) as usize;
                let board = obj.board9_moves.get(idx).unwrap_or(&obj.board9_moves[0]);
                let mut black_stones: [[u8;9];9] = [[0;9];9];
                let mut white_stones: [[u8;9];9] = [[0;9];9];
                for j in 0..size {
                    for k in 0..size {
                        if board[j][k] == 2{
                            white_stones[j][k] = 1;
                            black_stones[j][k] = 0;
                        }
                        else if board[j][k] == 1{
                            white_stones[j][k] = 0;
                            black_stones[j][k] = 1;
                        }
                        else{
                            white_stones[j][k] = 0;
                            black_stones[j][k] = 0;
                        }
                        
                    }
                }
                if obj.board9_moves.len() as u8 % 2 == 1{
                    push_board::<9>(&mut data, &white_stones);
                    push_board::<9>(&mut data, &black_stones);
                }
                else{
                    push_board::<9>(&mut data, &black_stones);
                    push_board::<9>(&mut data, &white_stones);
                }
            }
            _ => {
                data.resize(data.len() + size * size, 0.0);
            }
        }
    }
    //9th plane for the komi value, normalized by 15.0 
    let mut komi_plane = vec![obj.komi/15.0; size * size];
    data.append(&mut komi_plane);
    //10th plane for my colour, 1 for black, 0 for white
    let mut color_plane = vec![];
    let len:u16;
    if obj.current_size == 19{
        len = obj.board19_moves.len() as u16;
    }
    else if obj.current_size == 13{
        len = obj.board13_moves.len() as u16;
    }
    else{
        len = obj.board9_moves.len() as u16;
    }
    if len % 2 == 1{
        color_plane = vec![1.0; size * size];
    }
    else{
        color_plane = vec![0.0; size * size];
    }
    data.append(&mut color_plane);
    //11th plane for legal moves, 1 for legal, 0 for illegal
    for y in 0..size as u8 {
        for x in 0..size as u8 {
            if is_legal_move(obj, x, y) {
                data.push(1.0);
            } else {
                data.push(0.0);
            }
        }
    }

    //12th plane: enemy's last move.
    // The enemy stone is opposite to the colour whose turn it is now.
    let enemy_stone = if len % 2 == 1 { 2 } else { 1 }; // 1=black, 2=white
    let mut last_enemy_move = vec![0.0; size * size];

    match obj.current_size {
        19 => {
            if obj.board19_moves.len() >= 2 {
                let previous = &obj.board19_moves[obj.board19_moves.len() - 2];
                let current = &obj.board19_moves[obj.board19_moves.len() - 1];
                for y in 0..size {
                    for x in 0..size {
                        if previous[y][x] == 0 && current[y][x] == enemy_stone {
                            last_enemy_move[y * size + x] = 1.0;
                        }
                    }
                }
            }
        }
        13 => {
            if obj.board13_moves.len() >= 2 {
                let previous = &obj.board13_moves[obj.board13_moves.len() - 2];
                let current = &obj.board13_moves[obj.board13_moves.len() - 1];
                for y in 0..size {
                    for x in 0..size {
                        if previous[y][x] == 0 && current[y][x] == enemy_stone {
                            last_enemy_move[y * size + x] = 1.0;
                        }
                    }
                }
            }
        }
        9 => {
            if obj.board9_moves.len() >= 2 {
                let previous = &obj.board9_moves[obj.board9_moves.len() - 2];
                let current = &obj.board9_moves[obj.board9_moves.len() - 1];
                for y in 0..size {
                    for x in 0..size {
                        if previous[y][x] == 0 && current[y][x] == enemy_stone {
                            last_enemy_move[y * size + x] = 1.0;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    data.append(&mut last_enemy_move);
    for i in 0..channels as u16 {
        for j in 0..size {
            for k in 0..size {
                print!(" {} ",data[i as usize * size * size + j * size + k]);
            }
            println!("");
        }
        println!("");
        println!("");
    }
    thread::sleep(Duration::from_secs(1));
    let tensor_data = TensorData::new(data, Shape::new([1, channels, size, size]));
    Tensor::<4>::from_data(tensor_data, &obj.device)
}

pub fn make_move(obj: &mut EngineStructs, x: u8, y: u8, colour: &str) {
    println!("{},{}",x,y);
    let size = obj.current_size;
    println!("{}",colour);
    let stone_value = if colour.to_lowercase() == "b" || colour.to_lowercase() == "black" { 1 } else { 2 };
    match size {
        19 => {
            let mut board = obj.board19_moves.last().copied().unwrap_or([[0; 19]; 19]);
            board[(y) as usize][(x) as usize ] = stone_value;
            obj.board19_moves.push(board);
        }
        13 => {
            let mut board = obj.board13_moves.last().copied().unwrap_or([[0; 13]; 13]);
            board[(y) as usize][(x) as usize ] = stone_value;
            obj.board13_moves.push(board);
        }
        9 => {
            let mut board = obj.board9_moves.last().copied().unwrap_or([[0; 9]; 9]);
            board[(y) as usize][(x) as usize ] = stone_value;
            obj.board9_moves.push(board);
        }
        _ => return,
    };
}