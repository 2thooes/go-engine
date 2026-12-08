use burn::{
    tensor::{Device},
    prelude::*,
};
use go_core::{NetConfig,Net,EngineStructs};

mod cmd;
mod functions;
mod test;
mod datatrain;
mod selftrain;
mod samples;

fn match_cmd(arguments: (String,String), obj: &mut EngineStructs){
    match arguments.0.as_str(){
        "boardsize" => {
            let size: usize = arguments.1.trim().parse().expect("expected a valid usize");
            if size == 9 || size == 13 || size == 19{
                obj.net = functions::new_board(size,obj.device.clone());
                obj.change_size(size);
            } 
            else{
                println!("\"boardsize\" cannot be called with argument {}",arguments.1);
            }
        }
        "datatrain" => {
            //let size: u64 = arguments.1.trim().parse().expect("expected a valid usize");
            datatrain::data_train(obj);
        },
        "selftrain" => {
            //let size: u64 = arguments.1.trim().parse().expect("expected a valid usize");
            selftrain::self_train(obj);
        },
        "test" => {
            test::test(obj);
        }
        _ => println!("err"),
    }
}

fn main()-> Result<(), Box<dyn std::error::Error>> {
    let device = Device::default();
    let mut obj = EngineStructs::default();

    loop {
        let command = cmd::command_line_input();
        match command{
            Some(arguments) => {
                match_cmd(arguments,&mut obj);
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