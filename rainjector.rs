use std::fs;
use std::env;
use std::convert::TryInto; 
use std::io::{Write, BufRead}; 


fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && args[1] == "--help" { 
        println!("injector \n\nUsage: injector [File] [Line Number] [Content] \n"); 
        return Ok(()) 
    } 
    else if args.len() < 4 { 
        println!("Invalid, Not Enough Arguments; Run With --help For More Info. \n"); 
        return Ok(()) 
    }
    // let args1: &str = &args[1];
    // fs::copy(&args1, "temp_".to_owned()+&args1)?; 
    let mut nfile = fs::OpenOptions::new().create(true).write(true).open("temp_".to_owned()+&args[1])?; 
    let mut ofile = fs::OpenOptions::new().read(true).open(&args[1])?; 
    let onfile = ofile.try_clone().unwrap(); 
    // let mut inc: u64 = 0; 
    for (inc, line) in std::io::BufReader::new(&mut ofile).lines().enumerate() { 
        // let mut nnfile = nfile.try_clone().unwrap(); 
        let mut nstr: String = String::new(); 
        if inc == &args[2].parse::<usize>().unwrap() - 1 { 
            // let mut nstr: String = String::new(); 
            let mut x: usize = 3; 
            while x < args.len().try_into().unwrap() { 
                nstr += args[x].as_str(); 
                x+=1; 
            } 
            writeln!(&mut nfile, "{}", &nstr)?; 
        } 
        else { 
            writeln!(&mut nfile, "{}", line?)?; 
        } 
        // let fuckfile = nfile; 
        if inc == (*&mut onfile.metadata()?.len() - 1).try_into().unwrap() && *&mut onfile.metadata()?.len() < 2 && args[2].parse::<usize>().unwrap() > 1 { 
            writeln!(&mut nfile, " \n{}", &nstr)?; 
        } 
    } 
    fs::remove_file(&args[1])?; 
    fs::rename("temp_".to_owned()+&args[1], &args[1])?; 
    /* fs::write("temp_".to_owned()+args1, fs::read(&args1)); 
    let bruhbind = fs::read_to_string(&args1)?; 
    let mut contents: Vec<&str> = bruhbind.lines().collect(); 
    // fs::write("temp_" + args[1], contents);
    let mut i: usize = 3; 
    let mut nstr: String = String::new(); 
    while i < args.len().try_into().unwrap() { 
        nstr += args[i].as_str(); 
        i+=1; 
    }
    contents[args[2].parse::<usize>().unwrap() - 1] = nstr.as_str();
    let mut nl: String = String::new(); 
    if contents[contents.len() - 1].contains("\n") { nl = "\n".to_string(); } 
    fs::write(&args1, contents.join("\n")+&nl)?; 
    /* let mut i: u64 = 0; 
    while i < contents.len() { 
        if i == args[2].parse()? { } 
    */ 
    */ 
    /* if contents.len() < 1 && args[2].parse::<usize>().unwrap() > 0 { // Sexy Short Circuiting 
        contents.push(" \n"); 
        contents.push(&nstr); 
        fs::write(&args1, contents.join("\n"))?; 
    } 
    */ 
    // fs::write("g.txt", "f ");
    //let text: String =fs::read_to_string(
    for j in args { println!("{} \n", j); }
    Ok(()) 
}  