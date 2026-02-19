mod loader;
use loader::{*};
use capstone::prelude::*;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <binary>", &args[1]);
        process::exit(1)
    }
    let fname = &args[1];
    let bin = match load_binary(&fname) {   
        Ok(binary) => binary, 
        Err(e) => {
            eprintln!("Error loading binary: {}", e);
            process::exit(1);
        }
    };
    if let Err(e) = disasm(&bin) {
    eprintln!("Disassembly error: {}", e);
    process::exit(1);
}
}



fn disasm(bin: &Binary) -> anyhow::Result<()> {
    // Get the .text section
    let text = bin.sections.iter()
        .find(|s| matches!(s.section_type, SectionType::Code))
        .ok_or_else(|| anyhow::anyhow!("Nothing to disassemble"))?;
    
    // Initialize Capstone for x86_64
    let cs = Capstone::new()
        .x86()
        .mode(arch::x86::ArchMode::Mode64)
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to open Capstone: {}", e))?;
    
    // Disassemble all bytes
    let insns = cs.disasm_all(&text.bytes, text.address)
        .map_err(|e| anyhow::anyhow!("Disassembly error: {}", e))?;
    
    // Print each instruction
    for insn in insns.iter() {
        print!("0x{:016x}: ", insn.address());
        
        // Print bytes (hex)
        let bytes = insn.bytes();
        for j in 0..16 {
            if j < bytes.len() {
                print!("{:02x} ", bytes[j]);
            } else {
                print!("   ");
            }
        }
        
        println!("{:<12} {}", 
            insn.mnemonic().unwrap_or(""),
            insn.op_str().unwrap_or("")
        );
    }
    
    Ok(())
}
