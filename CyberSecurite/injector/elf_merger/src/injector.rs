use crate::analyzer::find_exit_offset;
use crate::merger::MergedBinary;
use crate::parser::ParsedBinary;

pub fn inject_text_section(merged: &mut MergedBinary, bin1: &ParsedBinary, bin2: &ParsedBinary) -> Result<(), &'static str> {
    let exit_offset = find_exit_offset(bin1)?;

    let text2 = bin2.sections.get(".text").ok_or("No .text in bin2")?;
    let mut text2_data = bin2.raw[text2.offset..text2.offset + text2.size].to_vec();

    // Relocate the movabs rsi instruction in bin2's text so it points to bin2's
    // data at its new location in the merged image.
    //
    // bin2's text encodes the message address as an absolute 64-bit immediate
    // (movabs rsi, <addr>). In the merged binary, bin2's .data is appended right
    // after bin1's .data, so every address in bin2's data shifts by:
    //   new_base = bin1_data_vaddr + bin1_data_size
    //   new_addr = new_base + (original_addr - bin2_data_vaddr)
    //
    // This correctly handles messages at any offset within bin2's .data, not
    // just those that happen to start at offset 0.
    let bin1_data = bin1.sections.get(".data").ok_or("No .data in bin1")?;
    let bin2_data = bin2.sections.get(".data").ok_or("No .data in bin2")?;
    let new_bin2_data_base = bin1_data.vaddr + bin1_data.size as u64;

    // Find the movabs rsi opcode (0x48 0xBE) in bin2's text and patch its immediate.
    if let Some(pos) = text2_data.windows(2).position(|w| w == [0x48, 0xBE]) {
        let imm_offset = pos + 2;
        if imm_offset + 8 <= text2_data.len() {
            // Read the original address the instruction was pointing to
            let orig_addr = u64::from_le_bytes(
                text2_data[imm_offset..imm_offset + 8].try_into().unwrap()
            );
            // Compute its offset within bin2's data section and rebase it
            let offset_within_data = orig_addr.saturating_sub(bin2_data.vaddr);
            let new_addr = new_bin2_data_base + offset_within_data;
            text2_data[imm_offset..imm_offset + 8].copy_from_slice(&new_addr.to_le_bytes());
        }
    }

    // Calculate target virtual address for the injected code.
    // jmp_target_file is the file offset where we are about to append text2 —
    // i.e. the current end of merged.data, which still lies within the data segment.
    let data_load_p_vaddr   = 0x402000u64;
    let data_load_p_offset  = 0x2000u64;
    let jmp_target_file     = merged.data.len();
    let target_vaddr        = data_load_p_vaddr + (jmp_target_file as u64 - data_load_p_offset);

    // Compute the JMP rel32: displacement is relative to the byte *after* the
    // 5-byte JMP instruction (i.e. jmp_vaddr + 5).
    let jmp_vaddr  = 0x401000u64 + (exit_offset - 0x1000) as u64;
    let rel_offset = target_vaddr as i64 - (jmp_vaddr as i64 + 5);

    // Patch bin1's exit sequence with JMP rel32
    let jmp_instr: [u8; 5] = [
        0xE9,
        (rel_offset & 0xFF) as u8,
        ((rel_offset >> 8)  & 0xFF) as u8,
        ((rel_offset >> 16) & 0xFF) as u8,
        ((rel_offset >> 24) & 0xFF) as u8,
    ];

    if exit_offset + 5 <= merged.data.len() {
        merged.data[exit_offset..exit_offset + 5].copy_from_slice(&jmp_instr);
    } else {
        return Err("Exit offset out of bounds");
    }

    // Append bin2's .text
    merged.data.extend_from_slice(&text2_data);

    // Append a clean exit sequence after bin2's code
    let exit_code: [u8; 12] = [
        0x48, 0xC7, 0xC0, 0x3C, 0x00, 0x00, 0x00,  // mov rax, 60
        0x48, 0x31, 0xFF,                            // xor rdi, rdi
        0x0F, 0x05,                                  // syscall
    ];
    merged.data.extend_from_slice(&exit_code);

    // Update the data LOAD segment header: extend filesz/memsz and set RWX flags
    let data_load_start = 0x40 + 2 * 56; // Third program header (index 2)
    let new_filesz: [u8; 8] = (merged.data.len() as u64 - data_load_p_offset).to_le_bytes();
    let flags:  [u8; 4] = 7u32.to_le_bytes(); // RWX
    let ptype:  [u8; 4] = 1u32.to_le_bytes(); // PT_LOAD
    let pvaddr: [u8; 8] = data_load_p_vaddr.to_le_bytes();
    let palign: [u8; 8] = 0x1000u64.to_le_bytes();

    merged.data[data_load_start      ..data_load_start +  4].copy_from_slice(&ptype);
    merged.data[data_load_start +  4 ..data_load_start +  8].copy_from_slice(&flags);
    merged.data[data_load_start + 24 ..data_load_start + 32].copy_from_slice(&pvaddr);
    merged.data[data_load_start + 32 ..data_load_start + 40].copy_from_slice(&new_filesz);
    merged.data[data_load_start + 40 ..data_load_start + 48].copy_from_slice(&new_filesz);
    merged.data[data_load_start + 48 ..data_load_start + 56].copy_from_slice(&palign);

    // Zero out section headers to avoid confusion from stale/invalid entries
    merged.data[0x28..0x30].copy_from_slice(&0u64.to_le_bytes()); // e_shoff = 0
    merged.data[0x3c..0x3e].copy_from_slice(&0u16.to_le_bytes()); // e_shnum = 0
    merged.data[0x3e..0x40].copy_from_slice(&0u16.to_le_bytes()); // e_shstrndx = 0

    Ok(())
}