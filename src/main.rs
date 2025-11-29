use std::{fs::File, io::{Read, Write}, net::{TcpListener, TcpStream}};
use inquire::{Text, validator::{Validation}};
use std::error::Error;

fn client(port: &u16) -> Result<(), Box<dyn Error>> {
    let input = Text::new("Content:").prompt()?;
    let mut stream = TcpStream::connect(format!("localhost:{}", port))?;

    stream.write_all(input.as_bytes())?;
    Ok(())
}
                                                       
fn server(port: &u16) -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind(format!("localhost:{}", port))?;
                                                       
    // accept connections and process them serially
    for stream in listener.incoming() {
        let mut buffer: Vec<u8> = Vec::new();
        
        // read the whole file
        stream?.read_to_end(&mut buffer)?;

        let mut file = File::create("foo.txt")?;
        file.write_all(buffer.as_slice())?
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mode = Text::new("(C)lient/(S)erver: ")
        .with_validator(|s: &str| {
            let c = s.trim().to_ascii_uppercase();
            match c.as_str() {
                "C" | "S" => Ok(Validation::Valid),
                _ => Ok(Validation::Invalid("Only accept \"C\" or \"S\".".into())),
            }
        })
        .prompt()?
        .to_ascii_uppercase();
    let port: u16 = Text::new("Port: ")
        .with_validator(|s: &str| {
            match s.parse::<u16>() {
                Err(_) => Ok(Validation::Invalid("Port must a natural number".into())),
                Ok(n) => if !(1024 <= n && n <= 32767) {
                    return Ok(Validation::Invalid("Port must an integer between 1024 and 32767".into()));
                } else {
                    Ok(Validation::Valid)
                }
            }
        })
        .prompt()?
        .parse()?;

    match mode.as_str() {
        "C" => client(&port)?,
        "S" => server(&port)?,
        _ => unreachable!(),
    }

    Ok(())
}
