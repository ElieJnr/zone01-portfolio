use std::fs;
use anyhow::Ok;
use goblin::elf::Elf;
use anyhow::Result;

// parsage des binaires
pub fn read_binary(bin1: &str) -> Vec<u8>{
    let data_bin1: Vec<u8> = fs::read(&bin1).expect("Failed to read file");
    // println!("{:?}", data_bin1);
    return data_bin1;
}

pub fn parse(buffer: &[u8]) -> Result<()> {
    let elf = Elf::parse(buffer)?;
    println!("Is 64-bit: {}", elf.is_64);
    Ok(())
}
//routes: /home/elie/zone01/injector/exec/bin
