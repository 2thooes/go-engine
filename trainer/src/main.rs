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
            let epoch: u64 = arguments.1.trim().parse().expect("expected a valid usize");
            if (epoch > 0 && epoch < 1000){
                datatrain::data_train(obj,epoch);
            }
            else{
                println!("\"data_train\" cannot be called with argument {}",arguments.1);
            }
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
    let mut obj = EngineStructs::default();
    let train_device = obj.device.clone().autodiff();

    obj.device = train_device;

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

    Ok(())
}