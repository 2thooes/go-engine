use burn::{
    tensor::{Device},
};
use go_core::{NetConfig,Net};

mod cmd;
mod functions;

fn match_cmd(arguments: (String,String), mut neural_network:&mut Net, mut board_size:&mut usize){

    match arguments.0.as_str(){
        "boardsize" => {
            let size: usize = arguments.1.trim().parse().expect("expected a valid usize");
            if size == 9 || size == 13 || size == 19{
                *neural_network = functions::new_board(size);
                *board_size = size;
            } 
            else{
                println!("\"boardsize\" cannot be called with argument {}",arguments.1);
            }
        }
        "datatrain" => {
            let size: u64 = arguments.1.trim().parse().expect("expected a valid usize");
            functions::data_train(board_size,neural_network);
        },
        "selftrain" => {
            let size: u64 = arguments.1.trim().parse().expect("expected a valid usize");
            functions::self_train();
        },
        _ => println!("err"),
    }
}

fn main()-> Result<(), Box<dyn std::error::Error>> {
    let device = Device::default();
    let mut neural_network:Net = NetConfig::new()
        .with_size(19)
        .with_in_channels(1)
        .with_channels(32)
        .init(&device);
    let mut board_size:usize = 19;//value by default

    loop {
        let command = cmd::command_line_input();
        match command{
            Some(arguments) => {
                match_cmd(arguments,&mut neural_network,&mut board_size);
            }
            None =>{
                println!("no arguments were recieved");
            }
        }
    }

   
    /*let x: Tensor<4> = Tensor::random([1, 1, 9, 9], Distribution::Default, &device);
    let logits: Tensor<2> = net.forward(x);
    println!("logits shape: {:?}", logits.dims());

    let mut store = BurnpackStore::from_file(format!("weights/net_{}x{}.bpk",size,size));
    let res = net.clone().save_into(&mut store)?;
    */
    Ok(())
}