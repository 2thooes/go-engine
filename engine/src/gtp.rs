use std::io;

pub fn gtp_loop(){
    loop{
        let mut command = String::new();
        io::stdin()
        .read_line(&mut command)
        .expect("Failed to read line");
        let mut data:Vec<&str> = command.trim().split(' ').collect();
        data.retain(|s| *s != " ");
        data.retain(|s| !s.is_empty());
        //println!("/{:?}/",data);
        match data[0]{
            "protocol_version" => {
                if data.len() == 1{
                    println!("2");
                }
            }
            "name" => {
                if data.len() == 1{
                    println!("testName");
                }
            }
            "version" => {
                if data.len() == 1{
                    println!("0.0.0");
                }
            }
            "known_command" => {
                
            }
            "list_commands" => {
                if data.len() == 1{
                    println!("protocol_version\nname\nversion\nknown_command\nlist_command\nquit\nboardsize\nclear_board\nkomi\nplay\ngenmove");
                }
            }
            "quit" => {
                break;
            }
            "boardsize" => {
                
            }
            "clear_board" => {
                
            }
            "komi" => {
                
            }
            "play" => {
                
            }
            "genmove" => {
                
            }
            _ => {
                println!("Command not found");
            }
        }
    }
}