use std::{
    env,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn run() -> Result<(), Box<dyn Error>>{
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        println!("Usage:");
        println!("cracker: <wordlist.txt> <sha1_hash>");
        return Ok(())
    }

    const SHA_LEN: usize = 40;

    let target = args[2].trim();
    if target.len() != SHA_LEN {
        return Err("invalid sha1 hash".into())
    }

    let wordlist_file = File::open(&args[1])?;
    let reader = BufReader::new(&wordlist_file);
    let mut shaman = sha1_smol::Sha1::new();

    for line in reader.lines() {
        let line = line?;
        let pwd = line.trim();
        shaman.update(pwd.as_bytes());
        let common = shaman.digest().to_string();

        if target == common  {
          println!("Password found {}", &pwd);
          return Ok(());
        }
    }

    println!("Password not found in wordlist :( ");
    return Ok(())
}

fn main() {
    let _ = run();
}
