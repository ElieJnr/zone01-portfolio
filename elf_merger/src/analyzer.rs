use crate::parser::ParsedBinary;
use iced_x86::{Decoder, DecoderOptions, Mnemonic, OpKind, Register};

pub fn find_exit_offset(bin: &ParsedBinary) -> Result<usize, &'static str> {
    let text_section = bin.sections.get(".text").ok_or("No .text section")?;
    let text_data = &bin.raw[text_section.offset..text_section.offset + text_section.size];

    let mut decoder = Decoder::new(64, text_data, DecoderOptions::NONE);

    let mut instructions = Vec::new();
    while decoder.can_decode() {
        // Record the offset within text_data *before* decoding the instruction
        let instr_offset = decoder.position();
        let instr = decoder.decode();
        instructions.push((instr, instr_offset));
    }

    // Look for mov eax, 60
    for (instr, rel_offset) in instructions {
        if instr.mnemonic() == Mnemonic::Mov
            && instr.op_count() == 2
            && instr.op0_kind() == OpKind::Register
            && instr.op0_register() == Register::EAX
            && instr.op1_kind() == OpKind::Immediate32
            && instr.immediate32() == 60
        {
            // Convert relative-to-text offset back to a file offset
            return Ok(text_section.offset + rel_offset);
        }
    }

    Err("Exit pattern not found")
}