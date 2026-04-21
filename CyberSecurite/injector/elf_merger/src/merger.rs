use crate::parser::{ParsedBinary, SectionInfo};
use goblin::elf::{ProgramHeader, SectionHeader};
use std::collections::HashMap;

#[derive(Clone)]
pub struct MergedBinary {
    pub data: Vec<u8>,
    pub sections: HashMap<String, SectionInfo>,
    pub entry_point: u64,
    pub program_headers: Vec<ProgramHeader>,
    pub section_headers: Vec<SectionHeader>,
}

pub fn merge_data_sections(bin1: &ParsedBinary, bin2: &ParsedBinary) -> MergedBinary {
    let mut merged_sections = bin1.sections.clone();
    let mut merged_section_headers = bin1.section_headers.clone();

    let data1 = bin1.sections.get(".data").expect("No .data in bin1");
    let data2 = bin2.sections.get(".data").expect("No .data in bin2");

    // Build the merged file as:
    //   [ bin1 up to end of .data section ] + [ bin2 .data bytes ]
    //
    // Crucially we truncate bin1.raw at data1.offset + data1.size, discarding
    // everything after it (symbol tables, string tables, section headers).
    // This ensures bin2's data is placed physically right after bin1's data,
    // so that injector's address arithmetic — which computes the new vaddr as
    // bin1_data_vaddr + bin1_data_size — correctly points at bin2's string.
    let bin1_data_end = data1.offset + data1.size;
    let mut merged_data = bin1.raw[..bin1_data_end].to_vec();

    let data2_slice = &bin2.raw[data2.offset..data2.offset + data2.size];
    merged_data.extend_from_slice(data2_slice);

    // Update merged .data section metadata to reflect the combined size
    let new_size = data1.size + data2.size;
    merged_sections.insert(
        ".data".to_string(),
        SectionInfo::new(data1.offset, new_size, data1.vaddr, data1.flags),
    );

    // Update the .data section header by matching on file offset (not hardcoded index)
    if let Some(sh) = merged_section_headers
        .iter_mut()
        .find(|sh| sh.sh_offset == data1.offset as u64)
    {
        sh.sh_size = new_size as u64;
    }

    MergedBinary {
        data: merged_data,
        sections: merged_sections,
        entry_point: bin1.entry_point,
        program_headers: bin1.program_headers.clone(),
        section_headers: merged_section_headers,
    }
}