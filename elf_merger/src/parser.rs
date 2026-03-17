use goblin::elf::Elf;
use std::{collections::HashMap, fs};

pub struct ParsedBinary {
    pub raw: Vec<u8>,
    pub entry_point: u64,
    pub sections: HashMap<String, SectionInfo>,
}
pub struct SectionInfo {
    pub offset: usize,
    pub size: usize,
    pub vaddr: u64,
    pub flags: u64,
}

impl ParsedBinary {
    pub fn new(raw: Vec<u8>, entry_point: u64, sections: HashMap<String, SectionInfo>) -> Self {
        Self {
            raw,
            entry_point,
            sections,
        }
    }
}

impl SectionInfo {
    pub fn new(offset: usize, size: usize, vaddr: u64, flags: u64) -> Self {
        Self {
            offset,
            size,
            vaddr,
            flags,
        }
    }
}

// parsage des binaires
pub fn read_binary(bin1: &str) -> Vec<u8> {
    let data_bin1: Vec<u8> = fs::read(&bin1).expect("Failed to read file");
    // println!("{:?}", data_bin1);
    return data_bin1;
}

pub fn parse(buffer: &'_ [u8]) -> Elf<'_> {
    let elf = Elf::parse(buffer).unwrap();
    return elf;
}
//routes: /home/elie/zone01/injector/exec/bin
