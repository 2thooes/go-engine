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

#[derive(Debug, Clone)]
pub struct Board{
    pub size: usize,
    pub cells: Vec<u8>,
}

impl Board {
    #[inline] 
    pub fn get(&self, y: usize, x: usize) -> u8 { 
        self.cells[y * self.size + x] 
    }
}

impl Board {
    #[inline] 
    pub fn put(&mut self, y: usize, x: usize, value: u8) { 
        self.cells[y * self.size + x] = value;
    }
}

impl Board{
    pub fn change_size(&mut self, new_size: usize) {
        self.size = new_size;
        self.cells.clear();
        self.cells.resize(new_size * new_size, 0);
    }
}

pub struct EngineStructs{
    pub device: Device,
    pub net: Net,
    pub komi: f32,
    pub board: Vec<Board>,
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
        board: vec![Board{size: 19, cells: vec![0; 19*19]}],
        white_capture: 0,
        black_capture: 0,
        }
    }
}

pub fn is_legal_move(obj: &EngineStructs, x: u8, y: u8) -> bool {
    let size = obj.board[obj.board.len() - 1].size;
    if x < 0 || x >= size as u8 || y < 0 || y >= size as u8 {
        return false;
    }
    if obj.board[obj.board.len() - 1].get(y as usize, x as usize) != 0 {
        return false;
    }
    true
}

pub fn get_net_input(obj: & EngineStructs) -> Tensor<4> {
    //println!("{:?}",obj.board9_moves[obj.board9_moves.len() - 1]);
    let channels: usize = 12;
    let size: usize = obj.board[obj.board.len() - 1].size;
    let mut data: Vec<f32> = Vec::with_capacity(channels * size * size);
    //first 8 planes are the last 4 moves
    for i in 0..4 as u16 {

        let len:u16 = obj.board.len() as u16;
        let idx = len.saturating_sub(1 + i) as usize;
        let board = obj.board.get(idx).unwrap_or(&obj.board[0]);
        let mut black_stones: Vec<u8> = vec![0; size * size];
        let mut white_stones: Vec<u8> = vec![0; size * size];
        for j in 0..size {
            for k in 0..size {
                if board.get(j, k) == 2{
                    white_stones[j * size + k] = 1;
                    black_stones[j * size + k] = 0;
                }
                else if board.get(j, k) == 1{
                    white_stones[j * size + k] = 0;
                    black_stones[j * size + k] = 1;
                }
                else{
                    white_stones[j * size + k] = 0;
                    black_stones[j * size + k] = 0;
                }
            }
        }
        if len % 2 == 1{
            data.extend(white_stones.iter().map(|&v| v as f32));
            data.extend(black_stones.iter().map(|&v| v as f32));
        }
        else{
            data.extend(black_stones.iter().map(|&v| v as f32));
            data.extend(white_stones.iter().map(|&v| v as f32));
        }
    }
    //9th plane for the komi value, normalized by 15.0 
    let mut komi_plane = vec![obj.komi/15.0; size * size];
    data.append(&mut komi_plane);
    //10th plane for my colour, 1 for black, 0 for white
    let mut color_plane = vec![];
    let len:u16 = obj.board.len() as u16;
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

    if obj.board.len() >= 2 {
        let previous_board = &obj.board[obj.board.len() - 2];
        let current_board = &obj.board[obj.board.len() - 1];
        for y in 0..size {
            for x in 0..size {
                if previous_board.get(y, x) == 0 && current_board.get(y, x) == enemy_stone {
                    last_enemy_move[y * size + x] = 1.0;
                }
            }
        }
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
    println!("{}",colour);
    let stone_value = if colour.to_lowercase() == "b" || colour.to_lowercase() == "black" { 1 } else { 2 };
    let mut board = obj.board.last().cloned().unwrap();
    board.put(y as usize, x as usize, stone_value);
    obj.board.push(board);
}