use std::process::Command;
use std::env;

fn executecmd(cmd: &str) -> String {
    let temp = "/c ".to_owned();
    let fullcmd = temp + cmd;

    let cmds: Vec<&str> = fullcmd.split_whitespace().collect();
    let res = Command::new("cmd.exe").args(&cmds).output().unwrap();
    String::from_utf8_lossy(&res.stdout).to_string()
}


fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command>", args[0]);
        return;
    }

    let command = &args[1];
    let output = executecmd(command);
    println!("{}", output); 
}
