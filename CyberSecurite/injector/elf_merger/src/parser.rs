use goblin::elf::{Elf, ProgramHeader, SectionHeader};
use std::{collections::HashMap, fs};

#[derive(Clone)]
pub struct ParsedBinary {
    pub raw: Vec<u8>,
    pub entry_point: u64,
    pub sections: HashMap<String, SectionInfo>,
    pub program_headers: Vec<ProgramHeader>,
    pub section_headers: Vec<SectionHeader>,
}
#[derive(Clone)]
pub struct SectionInfo {
    pub offset: usize,
    pub size: usize,
    pub vaddr: u64,
    pub flags: u64,
}

impl ParsedBinary {
    pub fn new(raw: Vec<u8>, entry_point: u64, sections: HashMap<String, SectionInfo>, program_headers: Vec<ProgramHeader>, section_headers: Vec<SectionHeader>) -> Self {
        Self { raw, entry_point, sections, program_headers, section_headers }
    }
}

impl SectionInfo {
    pub fn new(offset: usize, size: usize, vaddr: u64, flags: u64) -> Self {
        Self { offset, size, vaddr, flags }
    }
}

pub fn read_binary(path: &str) -> Vec<u8> {
    fs::read(path).expect("Failed to read file")
}

pub fn parse(buffer: &[u8]) -> Elf<'_> {
    Elf::parse(buffer).unwrap()
}

pub fn parse_binary(path: &str) -> ParsedBinary {
    let raw = read_binary(path);
    let elf = parse(&raw);
    let entry_point = elf.entry;
    let mut sections = HashMap::new();

    // Primary: populate from section headers (available in non-stripped binaries)
    for sh in &elf.section_headers {
        if let Some(name) = elf.shdr_strtab.get_at(sh.sh_name) {
            let info = SectionInfo::new(
                sh.sh_offset as usize,
                sh.sh_size as usize,
                sh.sh_addr,
                sh.sh_flags,
            );
            sections.insert(name.to_string(), info);
        }
    }

    // Fallback: derive .text and .data from PT_LOAD program headers for stripped
    // or previously-merged binaries (no section headers).
    // Flag rules:
    //   R-E              -> .text  (execute, no write)
    //   RW-  or  RWE     -> .data  (write bit set — RWE happens after the merger
    //                               makes the data segment executable)
    // We skip the R-- header-only segment (no execute, no write).
    if sections.is_empty() {
        for ph in &elf.program_headers {
            if ph.p_type != goblin::elf::program_header::PT_LOAD {
                continue;
            }
            let executable = ph.p_flags & goblin::elf::program_header::PF_X != 0;
            let writable   = ph.p_flags & goblin::elf::program_header::PF_W != 0;

            let name = if executable && !writable {
                ".text"
            } else if writable {
                // Covers RW- (fresh binary) and RWE (previously merged binary)
                ".data"
            } else {
                continue; // R-- : ELF header region, skip
            };

            let info = SectionInfo::new(
                ph.p_offset as usize,
                ph.p_filesz as usize,
                ph.p_vaddr,
                ph.p_flags as u64,
            );
            sections.insert(name.to_string(), info);
        }
    }

    let program_headers = elf.program_headers.clone();
    let section_headers = elf.section_headers.clone();

    ParsedBinary { raw, entry_point, sections, program_headers, section_headers }
}